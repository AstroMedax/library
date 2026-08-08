//! Error types untuk Velox — semua operasi mengembalikan `VeloxResult<T>`.
//!
//! Tidak ada panic: kondisi berbahaya (path traversal, file terlalu besar,
//! tipe tidak dikenal) direpresentasikan sebagai error.

use std::fmt;
use std::path::PathBuf;

/// Hasil standar semua operasi Velox.
pub type VeloxResult<T> = Result<T, VeloxError>;

/// Kesalahan yang mungkin muncul selama operasi file.
#[derive(Debug)]
#[non_exhaustive]
pub enum VeloxError {
    /// Pembungkus I/O level rendah (`std::io::Error`).
    Io(std::io::Error),
    /// Path target tidak ditemukan.
    NotFound(PathBuf),
    /// Izin ditolak.
    Denied(String),
    /// Percobaan path traversal (`..`, absolut, atau keluar dari base).
    Traversal(String),
    /// Nama/path tidak valid.
    InvalidPath(String),
    /// Target sudah ada (untuk operasi yang menolak overwrite).
    AlreadyExists(PathBuf),
    /// Ukuran file melebihi batas yang diizinkan.
    TooLarge(String),
    /// Tipe file tidak dikenali.
    UnknownType(String),
    /// Fitur/operasi tidak didukung di platform ini.
    Unsupported(String),
    /// Deteksi magic bytes / tipe.
    Magic(String),
    /// Kesalahan lain yang belum terklasifikasi.
    Other(String),
}

impl fmt::Display for VeloxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VeloxError::Io(e) => write!(f, "io error: {e}"),
            VeloxError::NotFound(p) => write!(f, "not found: {}", p.display()),
            VeloxError::Denied(m) => write!(f, "permission denied: {m}"),
            VeloxError::Traversal(m) => write!(f, "path traversal detected: {m}"),
            VeloxError::InvalidPath(m) => write!(f, "invalid path: {m}"),
            VeloxError::AlreadyExists(p) => write!(f, "already exists: {}", p.display()),
            VeloxError::TooLarge(m) => write!(f, "file too large: {m}"),
            VeloxError::UnknownType(m) => write!(f, "unknown file type: {m}"),
            VeloxError::Unsupported(m) => write!(f, "unsupported: {m}"),
            VeloxError::Magic(m) => write!(f, "magic detection: {m}"),
            VeloxError::Other(m) => write!(f, "velox: {m}"),
        }
    }
}

impl std::error::Error for VeloxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            VeloxError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for VeloxError {
    fn from(e: std::io::Error) -> Self {
        VeloxError::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::io;

    #[test]
    fn display_messages() {
        assert!(VeloxError::Traversal("evil".into()).to_string().contains("traversal"));
        assert!(VeloxError::NotFound(PathBuf::from("x")).to_string().contains("not found"));
        assert!(VeloxError::Io(io::Error::other("boom")).to_string().contains("io error"));
    }

    #[test]
    fn io_auto_converts() {
        let e: VeloxError = io::Error::new(io::ErrorKind::NotFound, "nope").into();
        assert!(matches!(e, VeloxError::Io(_)));
        assert!(e.source().is_some());
    }

    #[test]
    fn error_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<VeloxError>();
    }
}
