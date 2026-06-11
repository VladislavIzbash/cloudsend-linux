use std::fs;
use std::path::PathBuf;

use eyre::Context;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// User-tweakable preferences, persisted separately from the auth/session
/// [`AppState`](crate::state::AppState) so settings survive even if the session
/// is reset. Missing or malformed files fall back to [`Settings::default`].
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Directory incoming files are saved into. Defaults to the user's XDG
    /// downloads directory.
    pub download_dir: PathBuf,
    /// Accept incoming transfers without prompting.
    pub auto_accept: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: default_download_dir(),
            auto_accept: false,
        }
    }
}

impl Settings {
    /// Location of the settings file under the user's config directory,
    /// e.g. `~/.config/cloudsend/settings.json` on Linux.
    fn path() -> eyre::Result<PathBuf> {
        let dir = dirs::config_dir()
            .ok_or_else(|| eyre::eyre!("could not determine the user config directory"))?;
        Ok(dir.join("cloudsend").join("settings.json"))
    }

    /// Loads the saved settings, falling back to defaults if the file is absent
    /// or cannot be read/parsed. Never fails so call sites stay simple.
    pub fn load() -> Self {
        Self::try_load().unwrap_or_default()
    }

    fn try_load() -> eyre::Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = fs::read_to_string(&path)
            .wrap_err_with(|| format!("failed to read settings from {}", path.display()))?;
        serde_json::from_str(&contents).wrap_err("failed to parse settings file")
    }

    /// Writes the settings to disk, creating the config directory if needed.
    pub fn save(&self) -> AppResult<()> {
        let path = Self::path().map_err(AppError::AppDataError)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .wrap_err_with(|| format!("failed to create config dir {}", parent.display()))
                .map_err(AppError::AppDataError)?;
        }
        let contents = serde_json::to_string_pretty(self)
            .wrap_err("failed to serialize settings")
            .map_err(AppError::AppDataError)?;
        fs::write(&path, contents)
            .wrap_err_with(|| format!("failed to write settings to {}", path.display()))
            .map_err(AppError::AppDataError)?;
        Ok(())
    }
}

/// The XDG downloads directory, or the home directory as a last resort.
fn default_download_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
}
