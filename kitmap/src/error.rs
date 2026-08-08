//! Error types untuk kitmap.

use std::fmt;

/// Error yang mungkin terjadi di kitmap.
#[derive(Debug)]
pub enum KitmapError {
    /// File tidak ditemukan.
    NotFound(String),
    /// Path tidak valid.
    InvalidPath(String),
    /// File bukan format kitmap yang valid.
    InvalidFormat(String),
    /// Document tidak ditemukan (id tidak ada).
    DocNotFound(u64),
    /// Query parsing gagal.
    QueryError(String),
    /// I/O error.
    Io(std::io::Error),
    /// Serialisasi/deserialisasi gagal.
    Serialize(String),
    /// Primary key tidak ada atau duplikat.
    KeyError(String),
    /// Document melanggar skema yang terdaftar via `open_with_schema`.
    Schema(String),
    /// Collection sudah dibuka di process lain (deadlock jika di-process yang sama).
    AlreadyLocked,
}

impl fmt::Display for KitmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(p) => write!(f, "not found: {p}"),
            Self::InvalidPath(p) => write!(f, "invalid path: {p}"),
            Self::InvalidFormat(m) => write!(f, "invalid format: {m}"),
            Self::DocNotFound(id) => write!(f, "document not found: id={id}"),
            Self::QueryError(m) => write!(f, "query error: {m}"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::Serialize(m) => write!(f, "serialize error: {m}"),
            Self::KeyError(m) => write!(f, "key error: {m}"),
            Self::Schema(m) => write!(f, "schema error: {m}"),
            Self::AlreadyLocked => write!(f, "collection already locked"),
        }
    }
}

impl std::error::Error for KitmapError {}

impl From<std::io::Error> for KitmapError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<velox::VeloxError> for KitmapError {
    fn from(e: velox::VeloxError) -> Self {
        Self::Io(std::io::Error::other(e.to_string()))
    }
}

impl From<serde_json::Error> for KitmapError {
    fn from(e: serde_json::Error) -> Self {
        Self::Serialize(e.to_string())
    }
}

pub type KitmapResult<T> = Result<T, KitmapError>;
