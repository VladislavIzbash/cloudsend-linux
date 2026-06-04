use std::sync::Arc;

use async_channel::{Receiver, Sender};
use cloudsend_client::CloudsendClient;
use cloudsend_client::types::subscription::SendMessage;
use futures_util::StreamExt as _;
use uuid::Uuid;

use crate::runtime;
use crate::state::AppState;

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
    /// returning a receiver the UI loop can poll. Each item is an incoming
    /// [`SendMessage`]; a final `Err` is delivered if the connection fails to
    /// open or terminates, after which the channel closes.
    ///
    /// When the UI drops the returned receiver (e.g. the window closes), the
    /// connection is closed gracefully with a websocket Close frame, so the
    /// server records a normal closure rather than an abnormal drop.
    pub fn listen(&self) -> Receiver<eyre::Result<SendMessage>> {
        let (tx, rx) = async_channel::unbounded();
        let client = Arc::clone(&self.client);
        let device_uuid = self.device_uuid;
        runtime().spawn(async move {
            if let Err(err) = forward_messages(&client, device_uuid, &tx).await {
                let _ = tx.send(Err(err)).await;
            }
        });
        rx
    }

    /// Rejects an incoming file transfer, driving the request on the shared
    /// runtime and awaiting the result from the caller's own executor.
    pub async fn reject_transfer(&self, transfer_uuid: Uuid) -> eyre::Result<()> {
        let client = Arc::clone(&self.client);
        crate::spawn_on_runtime(async move { client.reject_file_transfer(transfer_uuid).await })
            .await
    }
}

async fn forward_messages(
    client: &CloudsendClient,
    device_uuid: Uuid,
    tx: &Sender<eyre::Result<SendMessage>>,
) -> eyre::Result<()> {
    let mut listener = client.listen(device_uuid).await?;
    loop {
        tokio::select! {
            message = listener.next() => match message {
                Some(message) => {
                    if tx.send(message).await.is_err() {
                        break; // the UI dropped the receiver
                    }
                }
                None => break, // the server closed the connection
            },
            _ = tx.closed() => break,
        }
    }
    // Send a Close frame so the server records a normal closure.
    listener.close().await
}
