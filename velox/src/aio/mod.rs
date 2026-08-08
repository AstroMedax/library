//! Async I/O core — fondasi engine bertekanan tinggi.
//!
//! Semua operasi di modul ini memakai `tokio::fs` (non-blocking terhadap
//! runtime) dan tidak pernah memblokir thread executor. Nama fungsi sengaja
//! `read`/`write`/dst — tidak bentrok dengan facade sync karena beda namespace.

pub mod file;
pub mod queue;

pub use file::AsyncFile;
pub use queue::IoQueue;
