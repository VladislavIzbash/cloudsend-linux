use std::time::Duration;

use cloudsend_client::CloudsendClient;
use uuid::Uuid;

use crate::error::AppResult;
use crate::state::AppState;

/// User-provided credentials for servers that require authentication.
pub struct Credentials {
    pub username: String,
    pub password: String,
}

/// Everything the setup flow needs, gathered from the setup window.
pub struct SetupParams {
    pub base_url: String,
    pub device_name: String,
    /// `None` when the server does not require authentication.
    pub auth: Option<Credentials>,
}

/// Logs in (when required), registers this device, and persists the resulting
/// state to disk.
///
/// This contains no UI dependencies so it can be driven from any front-end via
/// [`crate::spawn_on_runtime`].
///
/// If any step fails, the partially written state file is removed before
/// returning the error, so a half-finished setup never leaves the app thinking
/// it is configured (which would skip setup on the next launch and load a
/// session whose device is unregistered or whose tokens are blank).
pub async fn run_setup(params: SetupParams) -> AppResult<()> {
    tokio::time::sleep(Duration::from_secs(5)).await;
    let result = try_setup(params).await;
    if result.is_err()
        && let Ok(path) = AppState::path()
    {
        let _ = std::fs::remove_file(path);
    }
    result
}

async fn try_setup(params: SetupParams) -> AppResult<()> {
    let device_uuid = Uuid::new_v4();
    let state = AppState::new(&params.base_url, device_uuid);

    // Persist base url + device id up front; the auth path re-saves with tokens
    // when the client calls `TokenStore::update` during login.
    state.save()?;

    let client = CloudsendClient::new(state, &params.base_url);

    if let Some(creds) = &params.auth {
        client.login(&creds.username, &creds.password).await?;
    }

    client
        .register_device(device_uuid, &params.device_name)
        .await?;

    Ok(())
}
