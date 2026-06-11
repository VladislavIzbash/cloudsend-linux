use std::io;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Client(#[from] cloudsend_client::error::Error),
    #[error("file at {0} already exists")]
    FileAlreadyExists(PathBuf),
    #[error("app data error")]
    AppDataError(#[source] eyre::Error),
    #[error("sql error")]
    DbError(#[from] rusqlite::Error),
    #[error("request background failed")]
    BackgroundRequest(#[from] ashpd::Error),
    #[error("io error")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Other(#[from] eyre::Error),
}

pub type AppResult<T> = Result<T, AppError>;
