#![allow(dead_code)]

//! # Velox — fast, safe, lock-free file I/O
//!
//! Pengganti `std::fs` yang **aman by default** dan **efisien by design**:
//! tulis atomik, mmap untuk file besar, copy paralel, dan batch ratusan file
//! dengan isolasi error — semuanya tanpa global lock.
//!
//! ## Pemakaian (1 import saja)
//! ```ignore
//! use velox::prelude::*;
//!
//! let path = velox::join("octopus/upload", "photo.jpg")?;   // anti-traversal
//! velox::write(&path, bytes)?;                              // atomik + cepat
//! ```

pub mod error;
pub mod path;
pub mod read;
pub mod write;
pub mod atomic;
pub mod copy;
pub mod meta;
pub mod shared;
pub mod detect;
pub mod binary;

#[cfg(feature = "mmap")]
pub mod mmap;

#[cfg(feature = "async")]
pub mod aio;

// ─── Re-export tipe inti ─────────────────────────────────────────────────────
pub use atomic::{AtomicWriter, Durability};
pub use binary::{
    decode_base64, decode_hex, encode_base64, encode_hex, encode_hex_upper, is_binary, is_text,
};
pub use copy::BatchReport;
pub use detect::{detect, detect_file, validate_extension, DetectedType, FileValidationError};
pub use error::{VeloxError, VeloxResult};
pub use read::ChunkReader;
pub use shared::{SharedFile, ShareMode};

#[cfg(feature = "mmap")]
pub use mmap::MappedFile;

#[cfg(feature = "async")]
pub use aio::{AsyncFile, IoQueue};

// ─── Facade: fungsi top-level sesimpel mungkin ───────────────────────────────

pub use meta::{create_dir_all, exists, is_dir, is_file, remove, size};
pub use path::{ensure_within, is_traversal, pretty_path, safe_join as join, sanitize_name, PathStyle};
pub use read::{chunks, chunks_range, read, read_string};
pub use write::{append, write, write_buffered, write_fast, ChunkWriter};
pub use copy::{copy, copy_batch, copy_parallel, move_file};
pub use shared::open;

#[cfg(feature = "mmap")]
pub use mmap::map;

/// Semua API umum dalam satu import.
pub mod prelude {
    pub use crate::{
        append, chunks, chunks_range, copy, copy_batch, copy_parallel, create_dir_all,
        decode_base64, decode_hex, detect, detect_file, encode_base64, encode_hex,
        encode_hex_upper, ensure_within, exists, is_binary, is_dir, is_file, is_text, join,
        move_file, open, pretty_path, read, read_string, remove, sanitize_name, size,
        validate_extension, write, write_buffered, write_fast, AtomicWriter, BatchReport,
        ChunkReader, ChunkWriter, DetectedType, Durability, FileValidationError, PathStyle,
        SharedFile, ShareMode, VeloxError, VeloxResult,
    };

    #[cfg(feature = "mmap")]
    pub use crate::{map, MappedFile};

    #[cfg(feature = "async")]
    pub use crate::{aio, AsyncFile, IoQueue};
}
