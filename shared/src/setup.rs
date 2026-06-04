use cloudsend_client::CloudsendClient;
use uuid::Uuid;

use crate::token_store::MemoryTokenStore;

pub struct Credentials {
    pub username: String,
    pub password: String,
}

pub struct SetupParams {
    pub base_url: String,
    pub device_name: String,
    /// `None` when the server does not require authentication.
    pub auth: Option<Credentials>,
}

pub struct SetupOutcome {
    pub device_uuid: Uuid,
}

/// Logs in (when required) and registers this device against the server.
///
/// This contains no UI dependencies so it can be driven from any front-end via
/// [`crate::spawn_on_runtime`].
pub async fn run_setup(params: SetupParams) -> eyre::Result<SetupOutcome> {
    let client = CloudsendClient::new(MemoryTokenStore::default(), &params.base_url);

    if let Some(creds) = &params.auth {
        client.login(&creds.username, &creds.password).await?;
    }

    let device_uuid = Uuid::new_v4();
    client
        .register_device(device_uuid, &params.device_name)
        .await?;

    Ok(SetupOutcome { device_uuid })
}
