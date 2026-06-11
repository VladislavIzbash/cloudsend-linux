use std::path::Path;

use async_channel::{Receiver, Sender};
use cloudsend_client::CloudsendClient;
use cloudsend_client::types::subscription::SendRequest;
use tokio::fs::File;
use tokio_util::io::InspectReader;
use uuid::Uuid;

use crate::error::AppResult;
use crate::speed::SpeedMeter;

/// The stream of progress updates returned by [`Session::send_file`](super::Session::send_file).
/// Closing (or dropping) it cancels the transfer.
pub type UploadReceiver = Receiver<AppResult<UploadProgress>>;

/// An update emitted while a file is being sent to another device.
pub enum UploadProgress {
    /// The recipient accepted the transfer; the file has begun uploading. Until
    /// this arrives the upload is still waiting on the recipient.
    Accepted,
    /// Progress streaming the file: total bytes sent so far and the current
    /// rate in bytes per second.
    Advanced { sent: u64, speed: u64 },
    /// The whole file has been uploaded.
    Finished,
}

pub(super) async fn upload_file(
    client: &CloudsendClient,
    sender_uuid: Uuid,
    target_uuid: Uuid,
    path: &Path,
    filename: String,
    file_size: u64,
    tx: &Sender<AppResult<UploadProgress>>,
) -> AppResult<()> {
    // Fail early with a clear error if the file can't be opened, rather than
    // panicking later inside `make_reader`.
    File::open(path).await?;

    // Phase 1: register the transfer. This resolves once the recipient accepts;
    // a rejection, timeout, or offline target comes back as an error.
    let request = SendRequest::File {
        filename,
        file_size,
    };
    let response = client.send(sender_uuid, target_uuid, request).await?;
    let transfer_uuid = response
        .transfer_uuid
        .ok_or_else(|| eyre::eyre!("server did not return a transfer id"))?;
    let _ = tx.send(Ok(UploadProgress::Accepted)).await;

    // Phase 2: stream the file, reporting bytes sent as they are read. The
    // reader is rebuilt from scratch on each call so that a mid-request token
    // refresh restarts cleanly from the beginning of the file.
    let path = path.to_owned();
    let upload_tx = tx.clone();
    client
        .upload(transfer_uuid, move || {
            let file = std::fs::File::open(&path)
                .expect("file was readable moments ago but vanished mid-transfer");
            let chunk_tx = upload_tx.clone();
            let _ = chunk_tx.try_send(Ok(UploadProgress::Advanced { sent: 0, speed: 0 }));
            let mut sent = 0u64;
            let mut meter = SpeedMeter::new();
            Ok(InspectReader::new(File::from_std(file), move |chunk| {
                sent += chunk.len() as u64;
                let speed = meter.update(sent);
                let _ = chunk_tx.try_send(Ok(UploadProgress::Advanced { sent, speed }));
            }))
        })
        .await?;

    let _ = tx.send(Ok(UploadProgress::Finished)).await;
    Ok(())
}
