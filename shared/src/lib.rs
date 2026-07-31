use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::Runtime;

pub mod background;
pub mod error;
pub mod history;
pub mod notify;
pub mod session;
pub mod settings;
pub mod setup;
mod speed;
mod state;
pub mod ffi;

pub use cloudsend_client as client;
pub use session::Session;
use tokio::task::JoinHandle;

/// Formats a byte count as a human-readable size like `1.5 MiB`, used both in
/// the UI and in the notification text.
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

/// Whether initial setup has already completed, i.e. persisted state exists on
/// disk. A failure to read the state is treated as "not set up".
pub fn is_set_up() -> bool {
    state::AppState::load().ok().flatten().is_some()
}

/// The shared multi-threaded tokio runtime that drives all async client work.
///
/// The GUI toolkits (gtk/glib, qt) run their own event loops, but the cloudsend
/// client is built on `reqwest`, which needs a tokio runtime context. We keep a
/// single process-wide runtime here and bridge results back to the UI loop with
/// [`spawn_on_runtime`].
fn runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| Runtime::new().expect("failed to build the tokio runtime"))
}

/// Drives `fut` to completion on the shared tokio runtime and awaits its result
/// from a non-tokio context (such as the glib/qt main loop) without blocking it.
///
/// The future runs on tokio worker threads, so client/`reqwest` calls work as
/// expected; the result is handed back over an async channel that the caller's
/// own executor can poll.
pub async fn spawn_on_runtime<F, T>(fut: F) -> T
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = async_channel::bounded(1);
    runtime().spawn(async move {
        let _ = tx.send(fut.await).await;
    });
    rx.recv()
        .await
        .expect("runtime task was dropped before producing a result")
}

pub fn spawn_on_runtime_cb<F, T, CB>(fut: F, callback: CB)
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
    CB: FnOnce(T) + Send + 'static,
{
    runtime().spawn(async move {
        let res = fut.await;
        callback(res)
    });
}

pub fn listen_channel<T, CB>(receiver: async_channel::Receiver<T>, mut callback: CB) -> JoinHandle<()>
where
    T: Send + 'static,
    CB: FnMut(T) + Send + 'static,
{
    runtime().spawn(async move {
        while let Ok(msg) = receiver.recv().await {
            callback(msg);
        }
    })
}