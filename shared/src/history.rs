use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use eyre::Context;
use rusqlite::Connection;

use crate::error::{AppError, AppResult};

/// How a non-cancelled transfer ended, as recorded in the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferStatus {
    /// The whole file was received and flushed to disk.
    Success,
    /// The transfer failed partway through.
    Error,
}

impl TransferStatus {
    fn as_str(self) -> &'static str {
        match self {
            TransferStatus::Success => "success",
            TransferStatus::Error => "error",
        }
    }

    fn from_db(value: &str) -> Self {
        match value {
            "error" => TransferStatus::Error,
            _ => TransferStatus::Success,
        }
    }
}

/// One finished file transfer, as stored in (and read back from) the history.
#[derive(Clone, Debug)]
pub struct TransferRecord {
    pub filename: String,
    pub path: PathBuf,
    pub status: TransferStatus,
    /// Bytes written to disk by the time the transfer ended.
    pub size: u64,
    /// When the transfer ended, in seconds since the Unix epoch.
    pub completed_at: u64,
}

impl TransferRecord {
    /// Builds a record for a transfer that has just ended, stamping it with the
    /// current time.
    pub fn now(
        filename: impl Into<String>,
        path: impl Into<PathBuf>,
        status: TransferStatus,
        size: u64,
    ) -> Self {
        let completed_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);
        Self {
            filename: filename.into(),
            path: path.into(),
            status,
            size,
            completed_at,
        }
    }
}

/// The on-disk history of completed file transfers, backed by a small SQLite
/// database under the user's data directory.
///
/// Each call opens its own short-lived connection: writes happen at most once
/// per transfer and reads only when the history screen loads, so there is no
/// need to keep a connection alive (and SQLite makes opening one cheap).
pub struct History;

impl History {
    /// Location of the history database, e.g.
    /// `~/.local/share/cloudsend/history.db` on Linux.
    fn path() -> AppResult<PathBuf> {
        let dir = dirs::data_dir()
            .ok_or_else(|| eyre::eyre!("could not determine the user data directory"))
            .map_err(AppError::AppDataError)?;
        Ok(dir.join("cloudsend").join("history.db"))
    }

    /// Opens the database, creating the data directory and schema on first use.
    fn open() -> AppResult<Connection> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .wrap_err_with(|| format!("failed to create data dir {}", parent.display()))
                .map_err(AppError::AppDataError)?;
        }

        let conn = Connection::open(&path)
            .wrap_err_with(|| format!("failed to open history db at {}", path.display()))
            .map_err(AppError::AppDataError)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS transfers (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                filename     TEXT    NOT NULL,
                path         TEXT    NOT NULL,
                status       TEXT    NOT NULL,
                size         INTEGER NOT NULL,
                completed_at INTEGER NOT NULL
            )",
            [],
        )?;
        Ok(conn)
    }

    /// Appends one finished transfer to the history.
    pub fn record(record: &TransferRecord) -> AppResult<()> {
        let conn = Self::open()?;
        conn.execute(
            "INSERT INTO transfers (filename, path, status, size, completed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                record.filename,
                record.path.to_string_lossy(),
                record.status.as_str(),
                record.size as i64,
                record.completed_at as i64,
            ],
        )?;
        Ok(())
    }

    /// Returns past transfers, most recent first.
    pub fn list() -> AppResult<Vec<TransferRecord>> {
        let conn = Self::open()?;
        let mut stmt = conn.prepare(
            "SELECT filename, path, status, size, completed_at
             FROM transfers
             ORDER BY completed_at DESC, id DESC",
        )?;
        let records = stmt
            .query_map([], |row| {
                let path: String = row.get(1)?;
                let status: String = row.get(2)?;
                let size: i64 = row.get(3)?;
                let completed_at: i64 = row.get(4)?;
                Ok(TransferRecord {
                    filename: row.get(0)?,
                    path: PathBuf::from(path),
                    status: TransferStatus::from_db(&status),
                    size: size as u64,
                    completed_at: completed_at as u64,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(records)
    }
}

/// Convenience used by the download path to avoid importing the `Path` shim at
/// every call site.
pub(crate) fn record_finished(filename: &str, path: &Path, status: TransferStatus, size: u64) {
    let record = TransferRecord::now(filename, path, status, size);
    if let Err(err) = History::record(&record) {
        eprintln!("failed to record transfer history: {err}");
    }
}
