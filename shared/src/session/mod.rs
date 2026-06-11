use std::path::PathBuf;
use std::sync::Arc;

use async_channel::Receiver;
use cloudsend_client::CloudsendClient;
use cloudsend_client::types::devices::DeviceResponse;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::runtime;
use crate::state::AppState;

mod download;
mod listen;
mod upload;

pub use download::DownloadProgress;
pub use listen::{ConnectionState, ListenEvent};
pub use upload::{UploadProgress, UploadReceiver};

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
    pub fn from_saved_state() -> AppResult<Self> {
        let state = AppState::load()?
            .ok_or_else(|| eyre::eyre!("application is not set up"))
            .map_err(AppError::AppDataError)?;
        let device_uuid = state.device_uuid;
        let base_url = state.base_url.clone();
        Ok(Self {
            client: Arc::new(CloudsendClient::new(state, &base_url)),
            device_uuid,
        })
    }

    /// Starts listening for incoming messages on the shared tokio runtime,
    /// returning a receiver the UI loop can poll. Each item is a [`ListenEvent`]:
    /// either an incoming [`SendMessage`](cloudsend_client::types::subscription::SendMessage)
    /// or a [`ConnectionState`] change.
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
            listen::reconnect_loop(&client, device_uuid, &tx).await;
        });
        rx
    }

    /// Lists the other devices registered on the account, driving the request
    /// on the shared runtime and awaiting the result from the caller's own
    /// executor. Each entry carries the device name and whether it is online.
    ///
    /// This device itself is filtered out, since you cannot send a file to it.
    pub async fn list_devices(&self) -> AppResult<Vec<DeviceResponse>> {
        let client = Arc::clone(&self.client);
        let device_uuid = self.device_uuid;
        let mut devices =
            crate::spawn_on_runtime(async move { client.list_devices().await }).await?;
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
    pub async fn reject_transfer(&self, transfer_uuid: Uuid) -> AppResult<()> {
        let client = Arc::clone(&self.client);
        Ok(
            crate::spawn_on_runtime(
                async move { client.reject_file_transfer(transfer_uuid).await },
            )
            .await?,
        )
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
    ) -> Receiver<AppResult<DownloadProgress>> {
        let (tx, rx) = async_channel::unbounded();
        let client = Arc::clone(&self.client);
        runtime().spawn(async move {
            if let Err(err) =
                download::download_to_file(&client, transfer_uuid, &filename, &tx).await
            {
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
                    upload::upload_file(&client, sender_uuid, target_uuid, &path, filename, file_size, &tx) =>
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
