#![forbid(unsafe_code)]

pub mod bus;
pub mod envelope;
pub mod model;
pub mod skills;
pub mod store;

use std::path::PathBuf;
use thiserror::Error;

pub const MAX_IDENT_LEN: usize = 256;
pub const MAX_CONTENT_BYTES: usize = 512 * 1024;
pub const MAX_RECALL_LIMIT: usize = 2000;

#[derive(Debug, Error)]
pub enum SanctuaryError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("access denied: {0}")]
    AccessDenied(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type SanctuaryResult<T> = Result<T, SanctuaryError>;

/// Resolve default SQLite vault path (`%LOCALAPPDATA%/SanctuaryCraft/sanctuarycraft.db`).
pub fn default_db_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("SANCTUARYCRAFT_DB") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let mut p = PathBuf::from(local_app_data);
        p.push("SanctuaryCraft");
        p.push("sanctuarycraft.db");
        return p;
    }
    if let Ok(home) = std::env::var("HOME") {
        let mut p = PathBuf::from(home);
        p.push(".local");
        p.push("share");
        p.push("sanctuarycraft");
        p.push("sanctuarycraft.db");
        return p;
    }
    PathBuf::from("sanctuarycraft.db")
}
