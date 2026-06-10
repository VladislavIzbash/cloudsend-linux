use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use cloudsend_client::CloudsendClient;
use cloudsend_client::types::devices::DeviceResponse;
use cloudsend_client::types::subscription::{SendMessage, SendRequest};
use eyre::Context as _;
use futures_util::StreamExt as _;
use tokio_util::io::InspectReader;
use uuid::Uuid;

use crate::history::{self, TransferStatus};
use crate::runtime;
use crate::speed::SpeedMeter;
use crate::state::AppState;

/// The smallest gap between reconnection attempts, also the gap used right
/// after an established connection drops.
const INITIAL_BACKOFF: Duration = Duration::from_secs(1);
/// The longest the backoff is ever allowed to grow to.
const MAX_BACKOFF: Duration = Duration::from_secs(30);

/// The lifecycle of the background listen socket, surfaced to the UI so it can
/// reflect connectivity (e.g. with a banner) without owning the reconnect loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    /// Opening the socket for the very first time.
    Connecting,
    /// The socket is open and receiving messages.
    Connected,
    /// A previous connection dropped; opening a fresh one.
    Reconnecting,
    /// Not connected, waiting out the backoff before the next attempt.
    Disconnected,
}

/// An item produced by the background listen loop: either a connection state
/// change or an incoming message.
pub enum ListenEvent {
    /// The connection state changed.
    State(ConnectionState),
    /// A message arrived from another device.
    Message(SendMessage),
}

/// An update emitted while a file transfer is being downloaded.
pub enum DownloadProgress {
    /// Total number of bytes written to disk so far.
    Advanced(u64),
    /// The whole file has been received and flushed to disk at this path.
    Finished(PathBuf),
}

/// The stream of progress updates returned by [`Session::send_file`]. Closing
/// (or dropping) it cancels the transfer.
pub type UploadReceiver = Receiver<eyre::Result<UploadProgress>>;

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

/// A shared handle to this device's cloudsend client.
///
/// Built once from the persisted state and cloned freely (internally it is just
/// an `Arc`), it is the single entry point for every network operation —
/// listening and rejecting today, sending and device management later — so all
/// screens reuse the same client, connection pool, and token store rather than
/// rebuilding one per action.
#[derive(Clone)]
pub struct Session {
    client: Arc<CloudsendClient>,
    device_uuid: Uuid,
}

impl Session {
    /// Builds a session from the persisted application state.
    pub fn from_saved_state() -> eyre::Result<Self> {
        let state = AppState::load()?.ok_or_else(|| eyre::eyre!("application is not set up"))?;
        let device_uuid = state.device_uuid;
        let base_url = state.base_url.clone();
        Ok(Self {
            client: Arc::new(CloudsendClient::new(state, &base_url)),
            device_uuid,
        })
    }

    /// Starts listening for incoming messages on the shared tokio runtime,
    /// returning a receiver the UI loop can poll. Each item is a [`ListenEvent`]:
    /// either an incoming [`SendMessage`] or a [`ConnectionState`] change.
    ///
    /// The loop is resilient: if the socket fails to open or drops, it keeps
    /// reconnecting in the background with exponential backoff (emitting the
    /// matching state changes), so the channel never ends on its own.
    ///
    /// When the UI drops the returned receiver (e.g. on quit), the loop stops
    /// and any open connection is closed gracefully with a websocket Close
    /// frame, so the server records a normal closure rather than an abnormal
    /// drop.
    pub fn listen(&self) -> Receiver<ListenEvent> {
        let (tx, rx) = async_channel::unbounded();
        let client = Arc::clone(&self.client);
        let device_uuid = self.device_uuid;
        runtime().spawn(async move {
            reconnect_loop(&client, device_uuid, &tx).await;
        });
        rx
    }

    /// Lists the other devices registered on the account, driving the request
    /// on the shared runtime and awaiting the result from the caller's own
    /// executor. Each entry carries the device name and whether it is online.
    ///
    /// This device itself is filtered out, since you cannot send a file to it.
    pub async fn list_devices(&self) -> eyre::Result<Vec<DeviceResponse>> {
        let client = Arc::clone(&self.client);
        let device_uuid = self.device_uuid;
        let mut devices = crate::spawn_on_runtime(async move { client.list_devices().await }).await?;
        devices.retain(|device| device.uuid != device_uuid);
        Ok(devices)
    }

    /// Resolves a device's display name from its uuid, falling back to the uuid
    /// (as a string) if the lookup fails or the device is no longer listed. Used
    /// to label an incoming transfer with a human name rather than a raw id.
    pub async fn device_name(&self, uuid: Uuid) -> String {
        match self.list_devices().await {
            Ok(devices) => devices
                .into_iter()
                .find(|device| device.uuid == uuid)
                .map(|device| device.name)
                .unwrap_or_else(|| uuid.to_string()),
            Err(err) => {
                eprintln!("failed to resolve device name: {err}");
                uuid.to_string()
            }
        }
    }

    /// Rejects an incoming file transfer, driving the request on the shared
    /// runtime and awaiting the result from the caller's own executor.
    pub async fn reject_transfer(&self, transfer_uuid: Uuid) -> eyre::Result<()> {
        let client = Arc::clone(&self.client);
        crate::spawn_on_runtime(async move { client.reject_file_transfer(transfer_uuid).await })
            .await
    }

    /// Starts downloading an accepted file transfer on the shared runtime,
    /// streaming it to `filename` in the user's downloads directory and
    /// returning a receiver of [`DownloadProgress`] updates the UI can poll.
    ///
    /// The download is cancelled by closing (or dropping) the returned receiver:
    /// the transfer stops and the partially written file is removed. A final
    /// `Err` is delivered if the download fails, after which the channel closes.
    pub fn download(
        &self,
        transfer_uuid: Uuid,
        filename: String,
    ) -> Receiver<eyre::Result<DownloadProgress>> {
        let (tx, rx) = async_channel::unbounded();
        let client = Arc::clone(&self.client);
        runtime().spawn(async move {
            if let Err(err) = download_to_file(&client, transfer_uuid, &filename, &tx).await {
                let _ = tx.send(Err(err)).await;
            }
        });
        rx
    }

    /// Sends the file at `path` to `target_uuid` on the shared runtime, returning
    /// a receiver of [`UploadProgress`] updates the UI can poll.
    ///
    /// Sending happens in two phases. First the transfer is registered with the
    /// server, which blocks until the recipient accepts — an [`UploadProgress::Accepted`]
    /// is emitted once they do. Then the file contents are streamed, emitting
    /// [`UploadProgress::Advanced`] as bytes go out and finally [`UploadProgress::Finished`].
    /// A final `Err` is delivered if any phase fails (including the recipient
    /// rejecting), after which the channel closes.
    pub fn send_file(
        &self,
        target_uuid: Uuid,
        path: PathBuf,
        filename: String,
        file_size: u64,
    ) -> UploadReceiver {
        let (tx, rx) = async_channel::unbounded();
        let client = Arc::clone(&self.client);
        let sender_uuid = self.device_uuid;
        runtime().spawn(async move {
            tokio::select! {
                result =
                    upload_file(&client, sender_uuid, target_uuid, &path, filename, file_size, &tx) =>
                {
                    if let Err(err) = result {
                        let _ = tx.send(Err(err)).await;
                    }
                }
                // The UI closed the receiver: dropping the upload future here
                // aborts the in-flight request.
                _ = tx.closed() => {}
            }
        });
        rx
    }
}

async fn upload_file(
    client: &CloudsendClient,
    sender_uuid: Uuid,
    target_uuid: Uuid,
    path: &Path,
    filename: String,
    file_size: u64,
    tx: &Sender<eyre::Result<UploadProgress>>,
) -> eyre::Result<()> {
    // Fail early with a clear error if the file can't be opened, rather than
    // panicking later inside `make_reader`.
    tokio::fs::File::open(path).await?;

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
            InspectReader::new(tokio::fs::File::from_std(file), move |chunk| {
                sent += chunk.len() as u64;
                let speed = meter.update(sent);
                let _ = chunk_tx.try_send(Ok(UploadProgress::Advanced { sent, speed }));
            })
        })
        .await?;

    let _ = tx.send(Ok(UploadProgress::Finished)).await;
    Ok(())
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

/// How a download ended, used to decide whether (and how) to record it.
enum Transferred {
    /// The whole file arrived and was flushed to disk.
    Completed,
    /// The UI cancelled by closing or dropping the receiver.
    Cancelled,
}

async fn download_to_file(
    client: &CloudsendClient,
    transfer_uuid: Uuid,
    filename: &str,
    tx: &Sender<eyre::Result<DownloadProgress>>,
) -> eyre::Result<()> {
    let path = download_path(filename)?;

    if tokio::fs::try_exists(&path).await? {
        return Err(eyre::eyre!("File at {} already exists", path.display()));
    }

    // Tracked across `stream_to_file` so we still know how much was written when
    // it returns early with an error.
    let mut done: u64 = 0;
    let result = stream_to_file(client, transfer_uuid, &path, tx, &mut done).await;

    match &result {
        Ok(Transferred::Completed) => {
            history::record_finished(filename, &path, TransferStatus::Success, done);
            let _ = tx.send(Ok(DownloadProgress::Finished(path))).await;
        }
        // An explicit cancellation leaves no trace in the history.
        Ok(Transferred::Cancelled) => {}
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
    tx: &Sender<eyre::Result<DownloadProgress>>,
    done: &mut u64,
) -> eyre::Result<Transferred> {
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
                return Ok(Transferred::Cancelled);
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
                    return Ok(Transferred::Cancelled);
                }
            }
        }
    }

    file.flush().await?;
    Ok(Transferred::Completed)
}

/// Closes and deletes a partially downloaded file after a cancellation.
async fn discard_partial(file: tokio::fs::File, path: &Path) {
    drop(file);
    let _ = tokio::fs::remove_file(path).await;
}

/// Why a single listen attempt ended, deciding what the reconnect loop does
/// next.
enum ListenResult {
    /// The UI dropped the receiver; stop reconnecting for good.
    ShutDown,
    /// The socket never opened, so the backoff keeps widening.
    FailedToConnect,
    /// An established connection dropped, so the backoff resets to retry
    /// promptly.
    Disconnected,
}

/// Drives the background listen socket, reconnecting with exponential backoff
/// whenever it fails to open or drops, and reporting every state change and
/// incoming message over `tx`.
///
/// Returns only once the UI drops the receiver (closing the socket gracefully
/// on the way out, inside [`run_listener`]).
async fn reconnect_loop(client: &CloudsendClient, device_uuid: Uuid, tx: &Sender<ListenEvent>) {
    let mut backoff = INITIAL_BACKOFF;
    let mut first = true;

    loop {
        let state = if first {
            ConnectionState::Connecting
        } else {
            ConnectionState::Reconnecting
        };
        if tx.send(ListenEvent::State(state)).await.is_err() {
            return; // the UI dropped the receiver
        }
        first = false;

        match run_listener(client, device_uuid, tx).await {
            ListenResult::ShutDown => return,
            // We were connected, so a drop is likely transient: retry promptly.
            ListenResult::Disconnected => backoff = INITIAL_BACKOFF,
            // Never reached the server; keep widening the gap between attempts.
            ListenResult::FailedToConnect => {}
        }

        if tx
            .send(ListenEvent::State(ConnectionState::Disconnected))
            .await
            .is_err()
        {
            return;
        }

        // Wait out the backoff, but bail immediately if the UI goes away.
        tokio::select! {
            _ = tokio::time::sleep(backoff) => {}
            _ = tx.closed() => return,
        }
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

/// Opens one listen connection and forwards its messages until it drops or the
/// UI goes away, reporting [`ConnectionState::Connected`] once it is open.
async fn run_listener(
    client: &CloudsendClient,
    device_uuid: Uuid,
    tx: &Sender<ListenEvent>,
) -> ListenResult {
    let mut listener = match client.listen(device_uuid).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("failed to open listen connection: {err}");
            return ListenResult::FailedToConnect;
        }
    };

    if tx
        .send(ListenEvent::State(ConnectionState::Connected))
        .await
        .is_err()
    {
        // Send a Close frame so the server records a normal closure.
        let _ = listener.close().await;
        return ListenResult::ShutDown;
    }

    loop {
        tokio::select! {
            message = listener.next() => match message {
                Some(Ok(message)) => {
                    if tx.send(ListenEvent::Message(message)).await.is_err() {
                        let _ = listener.close().await;
                        return ListenResult::ShutDown; // the UI dropped the receiver
                    }
                }
                Some(Err(err)) => {
                    eprintln!("listen connection error: {err}");
                    return ListenResult::Disconnected;
                }
                None => return ListenResult::Disconnected, // the server closed the connection
            },
            _ = tx.closed() => {
                // Send a Close frame so the server records a normal closure.
                let _ = listener.close().await;
                return ListenResult::ShutDown;
            }
        }
    }
}
