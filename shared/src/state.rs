use std::fs;
use std::path::PathBuf;

use cloudsend_client::auth::{TokenStore, Tokens};
use cloudsend_client::error::Error;
use eyre::Context as _;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

/// Persisted application state, written to disk once initial setup succeeds.
///
/// It doubles as the client's [`TokenStore`], so token refreshes during normal
/// operation are automatically persisted.
#[derive(Clone, Serialize, Deserialize)]
pub struct AppState {
    pub base_url: String,
    pub device_uuid: Uuid,
    /// Empty (blank access/refresh) when the server requires no authentication.
    pub tokens: Tokens,
}

impl AppState {
    pub fn new(base_url: impl Into<String>, device_uuid: Uuid) -> Self {
        Self {
            base_url: base_url.into(),
            device_uuid,
            tokens: Tokens {
                access: String::new(),
                refresh: String::new(),
            },
        }
    }

    /// Location of the state file under the user's config directory,
    /// e.g. `~/.config/cloudsend/state.json` on Linux.
    pub(crate) fn path() -> AppResult<PathBuf> {
        let dir = dirs::config_dir()
            .ok_or_else(|| eyre::eyre!("could not determine the user config directory"))
            .map_err(AppError::AppDataError)?;
        Ok(dir.join("cloudsend").join("state.json"))
    }

    /// Loads the persisted state, returning `None` when setup has not run yet.
    pub fn load() -> AppResult<Option<Self>> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(None);
        }

        let contents = fs::read_to_string(&path)
            .wrap_err_with(|| format!("failed to read state from {}", path.display()))
            .map_err(AppError::AppDataError)?;
        let state = serde_json::from_str(&contents)
            .wrap_err("failed to parse state file")
            .map_err(AppError::AppDataError)?;
        Ok(Some(state))
    }

    /// Writes the state to disk, creating the config directory if needed.
    pub fn save(&self) -> AppResult<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .wrap_err_with(|| format!("failed to create config dir {}", parent.display()))
                .map_err(AppError::AppDataError)?;
        }

        let contents = serde_json::to_string_pretty(self)
            .wrap_err("failed to serialize state")
            .map_err(AppError::AppDataError)?;
        fs::write(&path, contents)
            .wrap_err_with(|| format!("failed to write state to {}", path.display()))
            .map_err(AppError::AppDataError)?;
        Ok(())
    }
}

impl TokenStore for AppState {
    fn get_tokens(&self) -> &Tokens {
        &self.tokens
    }

    fn update(&mut self, new_tokens: &Tokens) -> Result<(), Error> {
        self.tokens = new_tokens.clone();
        self.save().map_err(|_| Error::TokenStoreError)
    }
}
