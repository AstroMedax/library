//! # Kitmap
//!
//! Embedded document store untuk file `.kitmap` — database JSON single-file
//! dengan query gaya MongoDB (`json!{}`), B+Tree on-disk untuk primary key,
//! dan I/O: baca via velox (mmap) + tulis via pwrite in-place per page.
//!
//! ## Contoh
//! ```rust,no_run
//! use kitmap::prelude::*;
//! use serde_json::json;
//!
//! let db = Kitmap::open("data/users").unwrap(); // ekstensi .kitmap otomatis
//! db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
//!
//! let users = db.query()
//!     .which(json!({"age": {">": 25}})).unwrap()
//!     .sort("age").collect().unwrap();
//!
//! db.update()
//!     .which(json!({"id": 1})).unwrap()
//!     .set(json!({"age": 31})).run().unwrap();
//! db.delete()
//!     .which(json!({"age": {">": 50}})).unwrap()
//!     .run().unwrap();
//! ```
//!
//! ## Schema (opsional)
//! Lewatkan struct saat `open` dan **insert menerima struct `T` langsung** —
//! field salah/missing/hilang jadi **error saat compile-time**, bukan runtime.
//! File yang tidak sesuai skema otomatis diganti nama jadi `data.kitmap.old`
//! dan dibuatkan file baru kosong; file yang sesuai dibiarkan apa adanya.
//! ```rust,no_run
//! use kitmap::prelude::*;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize)]
//! struct User {
//!     id: u64,
//!     name: String,
//!     age: u8,
//! }
//!
//! let db = Kitmap::open_with_schema::<User>("data/users").unwrap();
//! db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
//! // db.insert(User { id: 2, name: "budi".into() }) // tidak bisa di-compile
//! ```
//!
//! Catatan: `update` menerima patch `Value` (parsial) dan tetap divalidasi
//! **runtime** terhadap skema — cocok untuk operasi update dinamis.
//!
//! # Ekstensi otomatis
//! `open` / `open_with_schema` **menambahkan `.kitmap`** bila path belum
//! berakhiran `.kitmap` — tulis `open("data/users")`, file yang dibuat adalah
//! `data/users.kitmap`. Path yang sudah memakai `.kitmap` dibiarkan apa adanya.
//!
//! # Buat file tanpa membuka
//! [`Kitmap::create`] / [`Kitmap::create_with_schema`] menulis file `.kitmap`
//! kosong yang valid ke disk lalu menutup handle (tidak menahan resource) —
//! cocok untuk menyiapkan file sebelum dipakai. Ekstensi `.kitmap` otomatis,
//! folder parent dibuat otomatis, dan file lama **ditimpa** bila sudah ada.
//! ```rust,no_run
//! use kitmap::prelude::*;
//! let path = Kitmap::create("data/backup").unwrap(); // → data/backup.kitmap
//! let db = Kitmap::open(path).unwrap();
//! ```
//!
//! ## Sharing
//! `Kitmap` bisa dibagikan ke fungsi/handler lain via [`Kitmap::clone_ref`] —
//! handle baru yang berbagi storage yang sama (tanpa menyalin data). Untuk
//! task/thread async, bungkus sekali dengan `std::sync::Arc` lalu
//! `Arc::clone` (atau `clone_ref`) di tiap handler.
//!
//! Thread-safe: semua mutasi diserialisasi (lifecycle write guard), semua
//! pembacaan bisa berjalan konkuren (read guard) — tanpa lock tambahan.
//!
//! # Modules
//! - [`api`] — API utama (`Kitmap`, `Document`, `QueryHandle`, `UpdateHandle`, `DeleteHandle`)
//! - [`query`] — query engine (`json!{}` → `Filter` AST + `QueryBuilder`)
//! - [`btree`] — B+Tree on-disk untuk primary key
//! - [`storage`] — storage layer (velox mmap read + pwrite in-place + page cache + allocator)
//! - [`format`] — binary format (header, doc record, footer)
//! - [`error`] — `KitmapError` + `KitmapResult`

#![allow(dead_code)]

pub mod api;
pub mod btree;
pub mod error;
pub mod format;
pub mod query;
mod sindex;
pub mod storage;

pub use api::{DeleteHandle, HeaderInfo, IndexInfo, Kitmap, KitmapOptions, StoreInfo, UpdateHandle};
pub use error::{KitmapError, KitmapResult};
pub use query::QueryBuilder;

pub mod prelude {
    pub use crate::{
        DeleteHandle, HeaderInfo, IndexInfo, Kitmap, KitmapError, KitmapOptions, KitmapResult,
        QueryBuilder, StoreInfo, UpdateHandle,
    };
}
