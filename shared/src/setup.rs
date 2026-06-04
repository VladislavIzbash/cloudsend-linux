use cloudsend_client::CloudsendClient;
use uuid::Uuid;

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
pub async fn run_setup(params: SetupParams) -> eyre::Result<()> {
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
