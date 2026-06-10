use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::Runtime;

pub mod background;
pub mod history;
pub mod session;
pub mod setup;
mod speed;
mod state;

pub use cloudsend_client as client;
pub use session::Session;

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
