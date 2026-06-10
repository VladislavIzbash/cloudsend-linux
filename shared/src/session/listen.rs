use std::time::Duration;

use async_channel::Sender;
use cloudsend_client::CloudsendClient;
use cloudsend_client::types::subscription::SendMessage;
use futures_util::StreamExt as _;
use uuid::Uuid;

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
pub(super) async fn reconnect_loop(
    client: &CloudsendClient,
    device_uuid: Uuid,
    tx: &Sender<ListenEvent>,
) {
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
