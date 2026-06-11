use std::path::{Path, PathBuf};

use async_channel::Sender;
use cloudsend_client::CloudsendClient;
use eyre::Context as _;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::history::{self, TransferStatus};

/// An update emitted while a file transfer is being downloaded.
pub enum DownloadProgress {
    /// Total number of bytes written to disk so far.
    Advanced(u64),
    /// The whole file has been received and flushed to disk at this path.
    Finished(PathBuf),
}

/// How a download ended, used to decide whether (and how) to record it.
enum TransferResult {
    /// The whole file arrived and was flushed to disk.
    Completed,
    /// The UI cancelled by closing or dropping the receiver.
    Cancelled,
}

/// Resolves the on-disk destination for `filename` inside the user's downloads
/// directory, using only its file-name component so a malicious sender cannot
/// escape the directory with a relative or absolute path.
fn download_path(filename: &str) -> eyre::Result<PathBuf> {
    let dir = crate::settings::Settings::load().download_dir;
    // The directory may have been typed by hand in preferences, so make sure it
    // exists before we try to stream a file into it.
    std::fs::create_dir_all(&dir)
        .wrap_err_with(|| format!("failed to create downloads directory {}", dir.display()))?;
    let name = Path::new(filename)
        .file_name()
        .ok_or_else(|| eyre::eyre!("invalid file name: {filename}"))?;
    Ok(dir.join(name))
}

pub(super) async fn download_to_file(
    client: &CloudsendClient,
    transfer_uuid: Uuid,
    filename: &str,
    tx: &Sender<AppResult<DownloadProgress>>,
) -> AppResult<()> {
    let path = download_path(filename).map_err(AppError::AppDataError)?;

    if tokio::fs::try_exists(&path).await? {
        return Err(AppError::FileAlreadyExists(path));
    }

    // Tracked across `stream_to_file` so we still know how much was written when
    // it returns early with an error.
    let mut done: u64 = 0;
    let result = stream_to_file(client, transfer_uuid, &path, tx, &mut done).await;

    match &result {
        Ok(TransferResult::Completed) => {
            history::record_finished(filename, &path, TransferStatus::Success, done);
            let _ = tx.send(Ok(DownloadProgress::Finished(path))).await;
        }
        // An explicit cancellation leaves no trace in the history.
        Ok(TransferResult::Cancelled) => {}
        Err(_) => {
            // The file (if any) is already closed; drop the partial download so
            // a failed transfer leaves nothing behind on disk.
            let _ = tokio::fs::remove_file(&path).await;
            history::record_finished(filename, &path, TransferStatus::Error, done);
        }
    }

    result.map(|_| ())
}

/// Streams the transfer to `path`, reporting progress over `tx` and counting
/// bytes into `done`. Returns whether the file completed or the UI cancelled;
/// any I/O or network failure is returned as an error.
async fn stream_to_file(
    client: &CloudsendClient,
    transfer_uuid: Uuid,
    path: &Path,
    tx: &Sender<AppResult<DownloadProgress>>,
    done: &mut u64,
) -> AppResult<TransferResult> {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    let reader = client.download(transfer_uuid).await?;
    tokio::pin!(reader);

    let mut file = tokio::fs::File::create(path).await?;
    let mut buf = vec![0u8; 64 * 1024];

    loop {
        tokio::select! {
            // Stop promptly when the UI cancels by closing the receiver.
            _ = tx.closed() => {
                discard_partial(file, path).await;
                return Ok(TransferResult::Cancelled);
            }
            read = reader.read(&mut buf) => {
                let n = read?;
                if n == 0 {
                    break;
                }
                file.write_all(&buf[..n]).await?;
                *done += n as u64;
                if tx.send(Ok(DownloadProgress::Advanced(*done))).await.is_err() {
                    discard_partial(file, path).await;
                    return Ok(TransferResult::Cancelled);
                }
            }
        }
    }

    file.flush().await?;
    Ok(TransferResult::Completed)
}

/// Closes and deletes a partially downloaded file after a cancellation.
async fn discard_partial(file: tokio::fs::File, path: &Path) {
    drop(file);
    let _ = tokio::fs::remove_file(path).await;
}
