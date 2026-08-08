# Kitmap — Panduan Lengkap

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 91 lulus (83 unit + 8 doctest) | **Dependencies:** velox, serde_json, bincode, parking_lot, uuid, crc32fast

**Kitmap** adalah *embedded document store* untuk Rust — database JSON single-file dengan ekstensi `.kitmap`. Anda menyimpan document `serde_json::Value` apa pun, mencarinya dengan query gaya MongoDB (`json!{}`), dan meng-index primary key (`id`) menggunakan **B+Tree on-disk**. Semua contoh di bawah diverifikasi dari kode asli (lihat test suite di `src/`).

---

## Daftar Isi

- [Untuk Pemula: Apa Itu Kitmap?](#untuk-pemula-apa-itu-kitmap)
- [Instalasi](#instalasi)
- [Cara Pakai Dasar](#cara-pakai-dasar)
- [API Lengkap (dengan Contoh)](#api-lengkap-dengan-contoh)
  - [1. Membuka Database — `Kitmap::open`](#1-membuka-database--kitmapopen)
  - [1.0 Membuat File tanpa Membuka — `Kitmap::create`](#10-membuat-file-tanpa-membuka--kitmapcreate)
  - [1.1 Membagikan DB — `clone_ref`](#11-membagikan-db--cloneref)
  - [1.2 Membuka dengan Schema — `open_with_schema`](#12-membuka-dengan-schema--open_with_schema)
  - [2. Insert — `insert`, `insert_fast`](#2-insert--insert-insert_fast)
  - [3. Read — `get_by_id`, `count`](#3-read--get_by_id-count)
  - [4. Update — `update_by_id`, `update_by_filter`, `update()`](#4-update--update_by_id-update_by_filter-update)
  - [5. Delete — `delete_by_id`, `delete_by_filter`, `delete()`](#5-delete--delete_by_id-delete_by_filter-delete)
  - [6. Query — `query()`, `which`, `sort`, `sort_desc`, `limit`, `collect`](#6-query--query-which-sort-sort_desc-limit-collect)
  - [7. Compact & Flush — `compact`, `flush`](#7-compact--flush--compact-flush)
- [Bahasa Query (.kitmap)](#bahasa-query-kitmap)
  - [A. Equality — `"field": value`](#a-equality--field-value)
  - [B. Operator Perbandingan — `">"`, `">="`, `"<"`, `"<="`, `"!="`](#b-operator-perbandingan--)
  - [C. Operator Himpunan — `"in"`, `"not_in"`](#c-operator-himpunan--in-not_in)
  - [D. Nested Field — `"address.city"`](#d-nested-field--addresscity)
  - [E. OR — `"$or"`](#e-or--or)
  - [F. AND Implisit](#f-and-implisit)
- [Format File .kitmap](#format-file-kitmap)
- [Arsitektur Internal](#arsitektur-internal)
  - [Storage Layer (velox + pwrite)](#storage-layer-velox--pwrite)
  - [B+Tree Index](#btree-index)
- [Error Handling](#error-handling)
- [Batasan & Catatan Desain](#batasan--catatan-desain)
- [Tips & Trik](#tips--trik)
- [Referensi Cepat](#referensi-cepat)

---

## Untuk Pemula: Apa Itu Kitmap?

Bayangkan Anda punya daftar pengguna dan ingin menyimpannya ke file tanpa database server:

```rust
use kitmap::prelude::*;
use serde_json::json;

let db = Kitmap::open("data/users").unwrap(); // → data/users.kitmap
db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();
db.insert(json!({"id": 3, "name": "citra", "age": 35})).unwrap();
```

Lalu tanya: **siapa yang berumur lebih dari 27 dan diurutkan dari yang termuda?**

```rust
let hasil = db.query()
    .which(json!({"age": {">": 27}})).unwrap()
    .sort("age")
    .collect().unwrap();
// [Document{ id: 1, data: {"age":30,"id":1,"name":"ali"} },
//  Document{ id: 3, data: {"age":35,"id":3,"name":"citra"} }]
```

Kitmap berbeda dari `HashMap` biasa karena:

| Fitur | `HashMap` | Kitmap |
|-------|-----------|--------|
| Persistensi | hilang saat program berhenti | tersimpan di file `.kitmap` |
| Query | tidak ada | `json!{}` filter + sort + limit |
| Index | tidak ada | B+Tree on-disk untuk `id` |
| Re-open | tidak bisa | `Kitmap::open` membaca lagi |
| Konkurensi | baca konkuren, tulis terserialisasi | `parking_lot::RwLock` (lifecycle gate: read=konkuren, write=serial) |

---

## Instalasi

Di `Cargo.toml`:

```toml
[dependencies]
kitmap = { path = "library/kitmap" }
serde_json = "1"
```

Kitmap memakai `velox` (dari workspace yang sama) untuk pembacaan (mmap) dan `std::fs` pwrite (`FileExt::write_at`) untuk tulis page secara in-place.

---

## Cara Pakai Dasar

### 1. Impor dan buka database

```rust
use kitmap::prelude::*;          // Kitmap, KitmapResult, KitmapError, QueryBuilder
use serde_json::json;

let db = Kitmap::open("app").unwrap(); // → app.kitmap (ekstensi otomatis)
```

- Kalau file belum ada → dibuat otomatis (header + root page).
- Kalau sudah ada → dibaca ulang (header, page cache, B+Tree dari `root_page_id`).

### 2. Tulis dan baca document

```rust
let id = db.insert(json!({"id": 7, "nama": "dewi", "umur": 28})).unwrap();

let doc = db.get_by_id(7).unwrap().unwrap();
assert_eq!(doc.data["nama"], "dewi");
```

### 3. Query dengan filter

```rust
let dewasa = db.query()
    .which(json!({"umur": {">=": 21}})).unwrap()
    .sort_desc("umur")
    .collect().unwrap();
```

> Perhatikan: `.which()` mengembalikan `KitmapResult` (karena klausa di-parse), jadi butuh `.unwrap()`. Method lain (`sort`, `sort_desc`, `limit`) mengembalikan `Self` langsung dan tidak butuh `.unwrap()`.

---

## API Lengkap (dengan Contoh)

### 1.0 Membuat File tanpa Membuka — `Kitmap::create`

```rust
pub fn create(path: impl AsRef<Path>) -> KitmapResult<PathBuf>
pub fn create_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<PathBuf>
where
    T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
```

Berbeda dari `open` yang membuka handle file dan menahan resource — `create` **hanya menulis file `.kitmap` kosong yang valid** (header + root page) ke disk lalu **menutup handle**. Cocok untuk menyiapkan file sebelum dipakai.

Perilaku:
- **Ekstensi `.kitmap` otomatis** — `create("data/users")` → `data/users.kitmap`.
- **Folder parent otomatis dibuat** bila belum ada.
- **Overwrite** — kalau file sudah ada, isinya diganti file kosong baru.
- Return `PathBuf` final — file bisa langsung dibuka via `open`.

```rust
use kitmap::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
}

// File kosong free-form (tanpa skema):
let path = Kitmap::create("data/users").unwrap();   // → data/users.kitmap
let db = Kitmap::open(&path).unwrap();              // langsung bisa dibuka
assert_eq!(db.count(), 0);

// File yang siap untuk skema — fingerprint langsung tersimpan,
// sehingga open_with_schema nanti masuk fast path (tanpa scan/migrasi):
let path2 = Kitmap::create_with_schema::<User>("data/admins").unwrap();
let db2 = Kitmap::open_with_schema::<User>(path2).unwrap();
db2.insert(User { id: 1, name: "root".into() }).unwrap();
```

### 1. Membuka Database — `Kitmap::open`

```rust
pub fn open(path: impl AsRef<Path>) -> KitmapResult<Self>
```

Membuka file `.kitmap`, membuatnya baru bila belum ada. Satu `Kitmap` memegang:
- `storage: Arc<Storage>` — I/O layer (mmap read, pwrite in-place write),
- `header: Arc<RwLock<Header>>` — metadata (`doc_count`, `root_page_id`, ...),
- `tree: Arc<RwLock<BTree>>` — indeks primary key.

**Ekstensi otomatis:** tulis path **tanpa** `.kitmap` — ekstensinya ditambahkan sendiri. Folder parent juga dibuat otomatis bila belum ada.

```rust
let db = Kitmap::open("data/orders").unwrap();       // → data/orders.kitmap (dibuat otomatis + folder data/)
let lagi = Kitmap::open("data/orders").unwrap();     // dibaca ulang
// Path yang sudah memakai .kitmap juga valid (tidak jadi ganda):
let jg = Kitmap::open("data/orders.kitmap").unwrap();
```

### 1.1 Membagikan DB — `clone_ref`

```rust
pub fn clone_ref(&self) -> Self
```

Membuat **handle baru yang berbagi state yang sama** — `storage`, `header`, dan `tree` di-share via `Arc` (lihat arsitektur internal). Tidak ada data yang disalin. Cocok untuk meneruskan DB ke fungsi/handler lain (misal dibuka di `routes.rs`, lalu diproses di handler):

```rust
let db = Kitmap::open("data/orders").unwrap();
let db2 = db.clone_ref();               // handle lain, state yang sama

db.insert(json!({"id": 1, "name": "ali"})).unwrap();
assert_eq!(db2.count(), 1);             // db2 melihat data db
db2.insert(json!({"id": 2})).unwrap();
assert_eq!(db.count(), 2);              // dan sebaliknya
```

Untuk dibagikan ke task/thread async, bungkus satu kali dengan `Arc` lalu `Arc::clone` (atau `clone_ref`) di tiap handler:

```rust
use std::sync::Arc;
let db = Arc::new(Kitmap::open("data/orders").unwrap());
let h1 = db.clone_ref();   // Arc<Kitmap> → Kitmap (deref), state sama
let h2 = Arc::clone(&db);  // atau tetap Arc<Kitmap>
```

### 1.2 Membuka dengan Schema — `open_with_schema`

```rust
pub fn open_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<Self>
where
    T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
```

**Opsional.** Lewatkan struct saat membuka database agar **`insert` menerima struct `T` langsung** — field salah/missing dievaluasi **saat compile-time** oleh Rust, bukan runtime:

```rust
use kitmap::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
    age: u8,
}

let db = Kitmap::open_with_schema::<User>("data/users").unwrap();

db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();  // OK
db.insert_fast(User { id: 2, name: "budi".into(), age: 25 }).unwrap(); // OK
// db.insert(User { id: 3, name: "citra".into() }); // TIDAK bisa di-compile (age hilang)
// db.insert(User { id: 4, name: "dewi".into(), age: "banyak" }); // TIDAK bisa di-compile
db.update_by_id(1, json!({"age": 31})).unwrap();                  // OK
// db.update_by_id(1, json!({"id": 99}));         // ERROR runtime: id tidak boleh diubah → KeyError
```

Aturan:

- **`insert` / `insert_fast`** mengambil `T` → field hilang, tipe salah, atau field ekstra (tergantung struct) jadi **error compile-time**. Tidak ada jalur untuk doc invalid masuk.
- **`update_by_id` / `update()` builder** menerima patch `Value` parsial → doc hasil merge tetap divalidasi **runtime** terhadap skema (`KitmapError::Schema`), karena patch dinamis tidak bisa di-type.
- **Field ekstra** (via update, atau saat mengadopsi file legacy) ditolak **hanya jika** struct memakai `#[serde(deny_unknown_fields)]`. Tanpa itu, field tambahan diizinkan.
- Field `id` otomatis di-inject ke setiap document (baik auto-id maupun id eksplisit).
- File tanpa skema dibuka dengan `open()` → `Kitmap<Value>` free-form, `insert(json!{...})` tetap tersedia.

**Perilaku terhadap file yang sudah ada:**

| Kondisi file | Perilaku `open_with_schema` |
|---|---|
| File baru | Dibuat dengan fingerprint struct ini |
| Fingerprint sama (dibuka tipe yang sama) | Fast path — dibuka langsung tanpa scan |
| File tanpa skema (legacy) / mismatch | Semua doc diskas; **semua sesuai** → fingerprint diadopsi, file dibiarkan; **ada yang gagal** → file diganti nama jadi `{path}.old`, file baru kosong dibuat |
| File korup / bukan kitmap / < 64 byte | Diganti nama jadi `{path}.old`, file baru kosong dibuat |

Membuka file berskema dengan `open()` polos (tanpa struct) tetap dibolehkan — kembali ke mode free-form.

> **Catatan penting:** fingerprint berbasis `type_name::<T>()`. Mengubah bentuk struct **tanpa mengganti nama tipe** tidak mengubah fingerprint → migrasi tidak terdeteksi. Untuk memaksa migrasi, **ganti nama tipe** (atau hapus file).

### 2. Insert — `insert`, `insert_fast`

```rust
pub fn insert(&self, doc: Value) -> KitmapResult<u64>       // durable (pwrite in-place + fsync)
pub fn insert_fast(&self, doc: Value) -> KitmapResult<u64>  // pwrite cepat, tanpa fsync
```

Keduanya mengembalikan `id` document.

**Sumber `id`:**
1. Jika document punya field `"id"` berupa angka positif → dipakai sebagai primary key.
2. Jika tidak ada `"id"` → auto-generate: `uuid::Uuid::v4`, 8 byte pertama di-hash jadi `u64`.

**Duplikat** ditolak (`KitmapError::KeyError`):

```rust
db.insert(json!({"id": 1, "name": "ali"})).unwrap();
db.insert(json!({"id": 1, "name": "budi"}));   // Err(KeyError "duplicate id: 1")
```

```rust
let auto = db.insert(json!({"name": "tanpa-id"})).unwrap(); // id > 0, unik
db.insert_fast(json!({"id": 100, "name": "budi"})).unwrap(); // id = 100
```

Perbedaan kecepatan: `insert` memakai **pwrite in-place + fsync** (durable — data selamat dari crash), `insert_fast` memakai pwrite **tanpa fsync** (paling cepat, tapi mati listrik bisa membuat file tertinggal di cache OS). Keduanya menulis hanya page/header yang berubah — biaya O(page), bukan O(seluruh file).

### 3. Read — `get_by_id`, `count`

```rust
pub fn get_by_id(&self, id: u64) -> KitmapResult<Option<Document>>
pub fn count(&self) -> u64
```

```rust
match db.get_by_id(7).unwrap() {
    Some(doc) => println!("{}", doc.data),
    None      => println!("tidak ada id 7"),
}

println!("total dokumen: {}", db.count()); // angka doc yang aktif (belum dihapus)
```

`Document` adalah struct sederhana:

```rust
pub struct Document {
    pub id: u64,       // primary key
    pub data: Value,   // serde_json::Value dari document
}
```

### 4. Update — `update_by_id`, `update_by_filter`, `update()`

```rust
pub fn update_by_id(&self, id: u64, patch: Value) -> KitmapResult<bool>
pub fn update_by_filter(&self, where_clause: Value, patch: Value) -> KitmapResult<usize>
pub fn update(&self) -> UpdateHandle<'_>
```

`update_by_id` melakukan **merge level-1**: field yang ada di `patch` mengganti field dengan nama sama, field lain dipertahankan. Implementasinya delete lama + insert baru.

```rust
db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
db.update_by_id(1, json!({"age": 31})).unwrap();

let doc = db.get_by_id(1).unwrap().unwrap();
// doc.data["age"]  = 31  (diganti)
// doc.data["name"] = "ali" (dipertahankan)
```

```rust
db.insert(json!({"id": 1, "city": "jakarta"})).unwrap();
db.insert(json!({"id": 2, "city": "jakarta"})).unwrap();
db.insert(json!({"id": 3, "city": "bandung"})).unwrap();

let updated = db.update_by_filter(json!({"city": "jakarta"}), json!({"zone": "west"})).unwrap();
assert_eq!(updated, 2); // id 1 dan 2
```

`update()` adalah **builder chaining** dengan `.which(...).set(...).run()` — gaya yang sama seperti `query()`:

```rust
let updated = db.update()
    .which(json!({"age": {">": 20}})).unwrap()   // filter (Result karena parse)
    .set(json!({"status": "dewasa"}))              // patch untuk di-merge
    .run().unwrap();                                // eksekusi → jumlah ter-update
```

| Method | Signature | Keterangan |
|--------|-----------|------------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Tambah filter dari `json!{}`. **Return `Result`** → butuh `unwrap`/`?` |
| `set` | `fn set(self, patch: Value) -> Self` | Patch yang di-merge ke semua document yang match |
| `run` | `fn run(self) -> KitmapResult<usize>` | Jalankan update → jumlah document ter-update |

> `update().run()` tanpa `.set()` → error `QueryError("update requires .set(patch)")`. Tanpa `.which()` → update berlaku untuk **semua** document.

### 5. Delete — `delete_by_id`, `delete_by_filter`, `delete()`

```rust
pub fn delete_by_id(&self, id: u64) -> KitmapResult<bool>
pub fn delete_by_filter(&self, where_clause: Value) -> KitmapResult<usize>
pub fn delete(&self) -> DeleteHandle<'_>
```

```rust
assert!(db.delete_by_id(1).unwrap());      // true — ketemu dan dihapus
assert!(!db.delete_by_id(999).unwrap());   // false — tidak ada

let deleted = db.delete_by_filter(json!({"age": {">": 50}})).unwrap();
assert_eq!(deleted, 5);
```

`delete()` adalah **builder chaining** dengan `.which(...).run()` — gaya yang sama seperti `query()`:

```rust
let deleted = db.delete()
    .which(json!({"age": {">": 50}})).unwrap()  // filter (Result karena parse)
    .run().unwrap();                               // eksekusi → jumlah terhapus
assert_eq!(deleted, 5);
```

| Method | Signature | Keterangan |
|--------|-----------|------------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Tambah filter dari `json!{}`. **Return `Result`** → butuh `unwrap`/`?` |
| `run` | `fn run(self) -> KitmapResult<usize>` | Jalankan delete → jumlah document terhapus |

> Delete menghapus key dari B+Tree. Ruang file tidak langsung di-reclaim — lakukan `compact()` untuk mengembalikan ruang. Tanpa `.which()` → delete berlaku untuk **semua** document.

### 6. Query — `query()`, `which`, `sort`, `sort_desc`, `limit`, `collect`

```rust
pub fn query(&self) -> QueryHandle<'_>
```

`QueryHandle` mendukung chaining:

| Method | Signature | Keterangan |
|--------|-----------|------------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Tambah filter dari `json!{}`. **Return `Result`** → butuh `unwrap`/`?` |
| `sort` | `fn sort(self, field: &str) -> Self` | Urutkan ascending (angka/string) |
| `sort_desc` | `fn sort_desc(self, field: &str) -> Self` | Urutkan descending |
| `limit` | `fn limit(self, n: usize) -> Self` | Batasi jumlah hasil |
| `collect` | `fn collect(self) -> KitmapResult<Vec<Document>>` | Jalankan query → hasil |
| `collect_ids` | `fn collect_ids(self) -> KitmapResult<Vec<u64>>` | Hasil hanya id |

```rust
// Semua user, urut umur naik, ambil 3 teratas
let top3 = db.query()
    .sort("age")
    .limit(3)
    .collect().unwrap();

// User dewasa, urut umur turun
let dewasa = db.query()
    .which(json!({"age": {">=": 21}})).unwrap()
    .sort_desc("age")
    .collect().unwrap();

// Hanya id yang cocok
let ids = db.query()
    .which(json!({"city": "jakarta"})).unwrap()
    .collect_ids().unwrap();
```

**Catatan sorting:** membandingkan nilai `Value` yang sama tipe (angka vs angka, string vs string). Field yang tidak ada di suatu document dianggap "tidak bisa dibandingkan" (`Ordering::Equal`).

### 7. Compact & Flush — `compact`, `flush`

```rust
pub fn compact(&self) -> KitmapResult<()>
pub fn flush(&self) -> KitmapResult<()>
```

```rust
// Setelah banyak delete, kembalikan ruang file
db.compact().unwrap();

// Paksa header + data ke disk sekarang
db.flush().unwrap();
```

**Cara kerja `compact`:**
1. Scan semua document yang masih aktif.
2. Tulis file sementara (`.compact.<pid>.kitmap`) berisi dokumen-dokumen itu saja.
3. `rename` file sementara menimpa file asli.
4. `Storage::reload()` — clear page cache + baca ulang header.
5. Rebuild `BTree` dari `root_page_id` baru.

> `flush` menulis header (64B) secara in-place lalu `fsync` ke disk. `insert` biasa sudah durable (fsync per page + header); `insert_fast` melewati fsync, jadi panggil `flush` setelah ledakan insert fast bila ingin datanya tersimpan.

### 8. Ekspor JSON — `export_raw`

```rust
pub fn export_raw(&self) -> KitmapResult<PathBuf>
```

Ekspor **isi file `.kitmap` secara lengkap** ke file JSON yang disimpan **sejajar** dengan file `.kitmap` (nama sama, ekstensi `.json`):

```rust
let out = db.export_raw().unwrap();
// "data/users.kitmap" → "data/users.json" (dump lengkap struktur file)
```

Hasilnya bukan array document saja, melainkan **dump penuh struktur file**:

```json
{
  "format": "kitmap",
  "magic": "KMAP",
  "version": 2,
  "page_size": 4096,
  "file": "data/users.kitmap",
  "header": {
    "doc_count": 2,
    "root_page_id": 0,
    "free_page_id": 18446744073709551615,
    "next_page_id": 2,
    "schema_fingerprint": 0
  },
  "btree": {
    "root_page_id": 0,
    "pages": [
      { "page_id": 0, "type": "leaf", "count": 2, "keys": [1, 2], "data_offsets": [16384, 16385], "next_leaf": null }
    ]
  },
  "data_pages": [
    { "page_id": 1, "slot": 0, "id": 1, "deleted": false, "doc": { "id": 1, "name": "ali", "age": 30 } },
    { "page_id": 1, "slot": 1, "id": 2, "deleted": false, "doc": { "id": 2, "name": "budi", "age": 25 } }
  ],
  "free_list": []
}
```

- `header` — metadata file: `doc_count`, `root_page_id`, `free_page_id` (kepala free-list; `u64::MAX` = kosong), `next_page_id`, `schema_fingerprint`.
- `btree.pages` — semua node B+Tree: internal (`keys` + `children`), leaf (`keys` + `data_offsets` + `next_leaf`). `data_offsets` = `(page_id << 14) | slot`.
- `data_pages` — record dokumen per **slot** dalam slot-page (`page_id`, `slot`, `id`, `deleted`, `doc`). Beberapa record berbagi satu page. Document yang sudah di-delete **tetap** diekspor dengan `deleted: true`.
- `free_list` — daftar page yang dibebaskan (bisa diklaim kembali oleh operasi insert).
- Ditulis **atomik** (`velox::write`) — file tidak akan korup bila crash di tengah.
- Mengembalikan `PathBuf` file JSON yang ditulis.

> Catatan: bila database kosong (0 dokumen), `data_pages` memang kosong `[]` — node B+Tree tetap ikut ter-export di `btree.pages`, jadi file JSON tidak pernah benar-benar kosong.

---

## Bahasa Query (.kitmap)

Klausa query ditulis sebagai `serde_json::Value` (biasanya `json!{...}`). Parser mengubahnya jadi AST `Filter` lalu dievaluasi per document.

### A. Equality — `"field": value`

```rust
.which(json!({"name": "ali"}))
```

Cocok bila `doc["name"] == "ali"` (perbandingan `serde_json::Value` lengkap).

### B. Operator Perbandingan — `">"`, `">="`, `"<"`, `"<="`, `"!="`

Tulis beberapa operator dalam satu object field — semuanya wajib benar (AND):

```rust
.which(json!({"age": {">": 25, "<=": 35}}))          // 25 < age <= 35
.which(json!({"age": {">": 50}}))
.which(json!({"name": {"!=": "ali"}}))
```

| Operator | Arti |
|----------|------|
| `>` | lebih besar (angka, atau string lexicographic) |
| `>=` | lebih besar atau sama |
| `<` | lebih kecil |
| `<=` | lebih kecil atau sama |
| `!=` | tidak sama |
| `=` | sama (eksplisit) |

### C. Operator Himpunan — `"in"`, `"not_in"`

```rust
.which(json!({"name": {"in": ["ali", "budi"]}}))
.which(json!({"name": {"not_in": ["ali", "budi"]}}))
```

- `in` — field ada di array (harus array, kalau bukan → `QueryError`).
- `not_in` — field tidak ada di array, atau field tidak ada di document.

### D. Nested Field — `"address.city"`

Path bertitik untuk field bertingkat:

```rust
.which(json!({"address.city": "jakarta"}))
```

Setiap segmen di-split dengan `.` lalu `doc.get(segment)` turun satu level.

### E. OR — `"$or"`

Array berisi beberapa klausa; **minimal satu** harus benar:

```rust
.which(json!({
    "$or": [
        {"name": "ali"},
        {"age": {">=": 35}}
    ]
}))
```

Cocok untuk ali (nama), citra (umur 35), dst. `$or` wajib berupa array of filter objects.

### F. AND Implisit

- Beberapa field dalam satu object → AND.
- Beberapa operator dalam satu field object → AND.
- Beberapa `.which(...)` berantai → AND (semua filter dievaluasi).

---

## Format File .kitmap

```
[Header 64B]   magic "KMAP", version(2), page_size, doc_count, root_page_id,
               free_page_id, next_page_id, schema_fingerprint, active_page
[Page 0]       root leaf page (B+Tree)
[Page 1..N]    data pages (slot-page berisi banyak doc record) + internal node pages (B+Tree)
[Free List]    page yang ditandai bebas (pointer 8 byte di dalam page)
[Footer 32B]   page_count + checksum
```

### Header (64 byte)

| Offset | Ukuran | Field |
|--------|--------|-------|
| 0 | 4 | magic `KMAP` |
| 4 | 4 | `version` (2) |
| 8 | 4 | `page_size` (4096) |
| 12 | 8 | `doc_count` |
| 20 | 8 | `root_page_id` |
| 28 | 8 | `free_page_id` (header free-list; `u64::MAX` = null) |
| 36 | 8 | `next_page_id` (mulai 1 karena page 0 = root) |
| 44 | 8 | `schema_fingerprint` (`0` = tanpa skema / legacy; hash `type_name::<T>()` saat `open_with_schema`) |
| 52 | 8 | `active_page` — page data aktif untuk append record (V2) |

`PageId::offset()` = `64 + page_id * 4096`.

### Document Record & Slot-Page (V2 — banyak record per page)

```
[low: u32][high: u32]  [slot_0..slot_n: u32]  [record_n...record_0 (dari bawah ke atas)]
```

- `low` = posisi slot table berikutnya (mulai 8, naik 4 per slot); `high` = awal region record (mulai 4096, turun saat append).
- Tiap slot menunjuk offset record `DocRecord`:
  ```
  [id: u64][flags: u8][json_len: u32][json_bytes][checksum: u32]
  ```
  `flags` bit 0 = deleted (tombstone, ditulis in-place — slot index tetap stabil).
- `checksum` = `crc32fast` dari `json_bytes` — divalidasi saat decode, mismatch → `Serialize` error.
- Satu record harus muat dalam satu page; record yang lebih besar ditolak dengan error.
- `data_offset` di B+Tree = `(page_id << 14) | slot` (maks 2^18 page ≈ 1 GB file, 16.384 slot/page).
- Update = tombstone record lama + append record baru di page yang sama (tanpa alokasi page baru).

### Footer (32 byte)

```
[page_count: u64][checksum: u32]
```

---

## Arsitektur Internal

### Storage Layer (velox + pwrite)

`Storage` (src/storage.rs) memegang **handle file persisten** dan menulis hanya byte yang berubah:

| Operasi | API | Perilaku |
|---------|-----|----------|
| Baca page | `velox::map` (mmap) | zero-copy, tanpa syscall per baca |
| Tulis page | `FileExt::write_at` (pwrite in-place) | menulis 4 KB pada offset page, extend file bila perlu |
| Header | `FileExt::write_at` di offset 0 | menulis header 64B in-place |
| fsync | `File::sync_data` | hanya mode durable (`insert`, bukan `insert_fast`) |

Fitur tambahan:
- **Page cache** (`page_cache: RwLock<Vec<Option<Vec<u8>>>>`) — page dibaca via mmap sekali, lalu di-cache di memori.
- **Allocator** — `allocate_page()` memakai `next_page_id` dari header.
- **Free-list** — `free_page()` menyimpan pointer `next_free` di 8 byte pertama page.
- **Reload** — `reload()` untuk compact: membuka ulang handle file (path sudah diganti oleh `rename`), clear cache, baca ulang header. Handle dibuka dengan share-mode `DELETE` (Windows) agar `rename` bisa mengganti file saat handle masih terbuka.

### B+Tree Index

`BTree` (src/btree.rs) meng-index `id → data_offset` (offset = `(page_id << 14) | slot`).

**Node on-disk (4096 byte):**

```
[type: u8][count: u32] [keys: u64 × count di offset 8] [children/offsets di offset 1600]
```

| Node | byte 0 | Keys (offset 8, 8B/key) | Children (offset 1600) |
|------|--------|------------------------|------------------------|
| Leaf | 0 | `id` | `data_offsets` u32 (4B) |
| Internal | 1 | separator `id` | `child_page_id` u64 (8B, count+1) |

**Parameter:**

| Konstanta | Nilai |
|-----------|-------|
| `MAX_KEYS` (internal) | 199 |
| `LEAF_MAX_KEYS` (leaf) | 180 |

**Perilaku penting:**
- **Separator key internal adalah kunci dokumen nyata** → `search` saat exact-match turun ke `children[idx+1]` (bukan berhenti).
- **Split leaf** membagi keys di tengah, node kiri menyimpan `next_leaf = Some(new_page)`, node baru membawa `next_leaf` lama — rantai leaf tetap utuh (dipakai `range_scan`).
- **Split internal** — middle key menjadi key pertama node baru (separator), diangkat ke parent.
- **Delete** — menghapus key + `data_offsets` dari leaf node. Tidak ada rebalance/underflow; ruang di-reclaim oleh `compact`.
- **Range scan** — turun ke leaf pertama yang relevan, lalu ikuti rantai `next_leaf`.

---

## Error Handling

Semua API publik mengembalikan `KitmapResult<T> = Result<T, KitmapError>`:

```rust
use kitmap::{Kitmap, KitmapError};

match db.get_by_id(999) {
    Ok(Some(doc)) => println!("ketemu: {doc:?}"),
    Ok(None)      => println!("tidak ada"),
    Err(e)        => println!("error: {e}"),
}
```

| Variant | Arti |
|---------|------|
| `NotFound(String)` | File tidak ditemukan |
| `InvalidPath(String)` | Path tidak valid |
| `InvalidFormat(String)` | File bukan `.kitmap` valid / magic salah / node aneh / page out of bounds |
| `DocNotFound(u64)` | Document id tidak ada (dipakai `update_by_id`) |
| `QueryError(String)` | Parsing query gagal (operator tak dikenal, `$or` bukan array, dst) |
| `Io(std::io::Error)` | Error I/O (juga dari `velox::VeloxError`) |
| `Serialize(String)` | Serialize/deserialize gagal, checksum mismatch |
| `KeyError(String)` | `id` bukan angka positif, atau `id` duplikat |
| `Schema(String)` | Doc hasil **update** melanggar skema dari `open_with_schema` (field hilang/tipe salah, atau field ekstra saat `deny_unknown_fields`) — `insert` typed tidak pernah menghasilkan ini (error compile-time) |
| `AlreadyLocked` | (cadangan) collection dikunci process lain |

Semua variant mengimplementasikan `Display` dan `std::error::Error`, plus `From<std::io::Error>` dan `From<velox::VeloxError>`.

---

## Batasan & Catatan Desain

1. **Satu record per page** — JSON document (setelah encoding) harus muat di page 4096 byte (~4083 byte data). Dokumen lebih besar belum didukung; record kecil dikemas **banyak record per page** (slot-page, V2).
2. **Delete tidak langsung reclaim** — `delete_*` menghapus key dari tree, menurunkan `doc_count`, dan **menandai record page sebagai deleted**; file fisik tetap besar sampai `compact()` dijalankan (compact membuang record deleted).
3. **Update & delete by filter full-scan** — `update_by_filter`/`delete_by_filter` memindai semua page (O(pages)). Belum ada secondary index.
4. **Query full-scan** — `QueryHandle::collect()` memindai semua page lalu memfilter di memori. Index B+Tree saat ini hanya untuk `get_by_id`/validasi duplikat.
5. **Single-process** — varian `AlreadyLocked` ada, tetapi lock lintas-process belum aktif. Jangan buka `.kitmap` yang sama dari dua proses sekaligus.
6. **Penulisan diserialisasi** — semua mutasi (`insert`/`insert_fast`/`update_*`/`delete_*`/`flush`/`compact`) mengambil **write guard eksklusif** pada `lifecycle` lock; pembacaan (`get_by_id`, `count`, `query().collect()`) mengambil read guard dan bisa berjalan **konkuren**. Alasannya B+Tree dan header adalah shared state — dua mutasi bersamaan akan merusak indeks dan header, dan dua penulis di page yang sama akan kehilangan update. Storage sekarang **pwrite in-place per page** (O(page), bukan O(seluruh file)), jadi serialisasi murah. Jadi: banyak pembaca ✓, satu penulis pada satu waktu.
7. **Cek duplikat id atomik** — `BTree::insert` menolak key yang sudah ada (dijalankan di bawah tree write lock), sehingga dua thread yang insert `id` sama tidak bisa lolos keduanya; tepat satu yang sukses.
8. **Auto-id tidak berurutan** — id otomatis berasal dari hash UUID, jadi tidak berurutan (bukan increment). Berikan `"id"` sendiri bila butuh urutan.
9. **Merge update level-1** — `update_by_id` merge hanya satu level (tidak rekursif ke object bersarang).
10. **`in`/`not_in` eksak** — perbandingan memakai `Value` penuh (angka vs string tidak dianggap sama, `1` vs `1.0` tidak sama).
11. **Operator yang belum ada** — `$and`, `$not`, `$exists`, `$regex`, `$gt` di tingkat `$or` bersarang di dalam field, dst. Hanya operator yang terdaftar di bagian Bahasa Query.
12. **Fingerprint schema = `type_name::<T>()`** — mengubah bentuk struct tanpa ganti nama tipe tidak mengubah fingerprint. **Ganti nama tipe** (atau hapus file) untuk memaksa migrasi file lama. Field ekstra ditolak hanya jika struct memakai `#[serde(deny_unknown_fields)]` — tanpa itu, doc dengan field tambahan tetap dianggap valid.
13. **`open_with_schema` scan saat mismatch** — hanya saat fingerprint berbeda atau file legacy (tanpa skema) database diskas untuk mengecek konformitas; bila semua doc sesuai, fingerprint diadopsi dan file dibiarkan (data aman).
14. **Auto-recreate saat file dihapus di runtime** — bila file `.kitmap` dihapus saat server berjalan, operasi berikutnya yang menyentuh disk (tulis/flush/baca page yang tidak ter-cache) otomatis membuat ulang file di **path yang sama** (nama & lokasi dari `open`) dengan mematerialisasi state RAM (header + page cache); data di RAM tidak di-reset dan operasi tidak gagal. Operasi read yang semuanya ter-cache tetap berhasil tanpa menulis file. **Batasan:** karena halaman dimuat lazy, recreate hanya menyimpan page yang pernah dimuat ke cache pada sesi ini; page dari sesi lama yang belum pernah dibaca akan ditulis sebagai page kosong — data tersebut bisa hilang. Agar aman, panggil `query().collect()` (atau `scan()`) sekali di awal sesi untuk mengisi cache penuh sebelum ada risiko file dihapus.

---

## Tips & Trik

1. **`.which()` butuh `.unwrap()`** — karena mengembalikan `Result` (parse bisa gagal), gunakan `?` bila di fungsi `KitmapResult`, atau `.unwrap()` di contoh cepat. Method lain di `QueryHandle` tidak perlu.
2. **Gunakan `"id"` sendiri bila butuh urutan** — biarkan otomatis hanya untuk data yang id-nya tidak penting; id otomatis = hash UUID 8 byte, bisa sangat besar.
3. **Jangan lupa `compact()` setelah banyak delete** — `count()` sudah benar setelah delete, tapi file fisik baru mengecil setelah compact.
4. **`insert_fast` untuk bulk, `insert` untuk data penting** — fast write melewati fsync dan lebih cepat; pakai `insert` (fsync per tulis) untuk data yang harus selamat dari crash. `flush()` melakukan fsync semuanya setelah ledakan insert.
5. **Sort hanya tipe sama** — kalau field dicampur angka/string/ada-tidak-ada, hasil sorting bisa tampak acak. Normalisasi schema dulu.
6. **Query tanpa filter = full scan** — `db.query().collect()` mengembalikan semua document; untuk data besar pertimbangkan filter yang mempersempit hasil.
7. **Nested field pakai titik** — `"address.city"` langsung didukung; tidak perlu bikin `Filter` manual.
8. **Gunakan `clone_ref()` untuk meneruskan DB** — handle hasil `clone_ref` berbagi storage yang sama; pas untuk dipakai di handler/router.
9. **Thread-safe untuk baca konkuren, tulis terserialisasi** — sharing lewat `Arc` + `clone_ref` aman antar thread; penulisan di-serialisasi otomatis oleh lock internal, jadi tidak perlu lock tambahan di aplikasi.
10. **Semua contoh diverifikasi** — contoh di README ini setara dengan test di `src/api/tests.rs` (lihat `insert_and_get`, `query_range`, `update_by_id`, dll).

---

## Referensi Cepat

### API Level-Top (Kitmap)

| Method | Signature | Keterangan |
|--------|-----------|------------|
| `create` | `fn create(path: impl AsRef<Path>) -> KitmapResult<PathBuf>` | Buat file `.kitmap` kosong valid **tanpa membuka** (handle ditutup); ekstensi `.kitmap` otomatis; **overwrite** bila sudah ada; return path final |
| `create_with_schema` | `fn create_with_schema<T>(path) -> KitmapResult<PathBuf>` | Sama seperti `create`, tapi `schema_fingerprint` dari `T` tersimpan → `open_with_schema` nanti fast path |
| `open` | `fn open(path: impl AsRef<Path>) -> KitmapResult<Self>` | Buka/buat file `.kitmap` (free-form); ekstensi `.kitmap` otomatis ditambahkan |
| `open_with_schema` | `fn open_with_schema<T>(path) -> KitmapResult<Self>` | Buka → `Kitmap<T>`; `insert(T)` typed (error compile-time); update patch `Value` divalidasi runtime; file tidak sesuai → `.old`; ekstensi `.kitmap` otomatis |
| `clone_ref` | `fn clone_ref(&self) -> Self` | Handle baru, berbagi state (via `Arc`) |
| `insert` | `fn insert(&self, doc: Value) -> KitmapResult<u64>` | Insert (durable: pwrite + fsync) → id |
| `insert_fast` | `fn insert_fast(&self, doc: Value) -> KitmapResult<u64>` | Insert (fast: pwrite, tanpa fsync) → id |
| `get_by_id` | `fn get_by_id(&self, id: u64) -> KitmapResult<Option<Document>>` | Baca satu document |
| `update_by_id` | `fn update_by_id(&self, id: u64, patch: Value) -> KitmapResult<bool>` | Merge patch + simpan |
| `update_by_filter` | `fn update_by_filter(&self, where: Value, patch: Value) -> KitmapResult<usize>` | Update semua match → jumlah |
| `update` | `fn update(&self) -> UpdateHandle<'_>` | Builder update: `.which().set().run()` |
| `delete_by_id` | `fn delete_by_id(&self, id: u64) -> KitmapResult<bool>` | Hapus satu document |
| `delete_by_filter` | `fn delete_by_filter(&self, where: Value) -> KitmapResult<usize>` | Hapus semua match → jumlah |
| `delete` | `fn delete(&self) -> DeleteHandle<'_>` | Builder delete: `.which().run()` |
| `query` | `fn query(&self) -> QueryHandle<'_>` | Mulai query chaining |
| `count` | `fn count(&self) -> u64` | Jumlah document aktif |
| `compact` | `fn compact(&self) -> KitmapResult<()>` | Reclaim ruang file |
| `flush` | `fn flush(&self) -> KitmapResult<()>` | Paksa header ke disk |
| `export_raw` | `fn export_raw(&self) -> KitmapResult<PathBuf>` | Dump lengkap struktur file (header, B+Tree, data pages, free list) ke JSON sejajar (`.json`), atomik |

### QueryHandle

| Method | Return | Keterangan |
|--------|--------|------------|
| `which` | `KitmapResult<Self>` | Tambah filter `json!{}` |
| `sort` | `Self` | Urut ascending |
| `sort_desc` | `Self` | Urut descending |
| `limit` | `Self` | Batas hasil |
| `collect` | `KitmapResult<Vec<Document>>` | Jalankan → document |
| `collect_ids` | `KitmapResult<Vec<u64>>` | Jalankan → id |

### UpdateHandle

| Method | Return | Keterangan |
|--------|--------|------------|
| `which` | `KitmapResult<Self>` | Tambah filter `json!{}` |
| `set` | `Self` | Patch untuk di-merge |
| `run` | `KitmapResult<usize>` | Jalankan → jumlah ter-update |

### DeleteHandle

| Method | Return | Keterangan |
|--------|--------|------------|
| `which` | `KitmapResult<Self>` | Tambah filter `json!{}` |
| `run` | `KitmapResult<usize>` | Jalankan → jumlah terhapus |

### Query Operators

| Bentuk | Contoh | Arti |
|--------|--------|------|
| Equality | `{"name": "ali"}` | field == nilai |
| Range | `{"age": {">": 25, "<=": 35}}` | gabungan perbandingan (AND) |
| NotEqual | `{"name": {"!=": "ali"}}` | field != nilai |
| In | `{"name": {"in": ["a","b"]}}` | field di dalam array |
| NotIn | `{"name": {"not_in": ["a","b"]}}` | field tidak di dalam array |
| Nested | `{"address.city": "jakarta"}` | field bertingkat |
| OR | `{"$or": [ {...}, {...} ]}` | minimal satu benar |

### Tipe & Konstanta

| Item | Nilai |
|------|-------|
| `KitmapError` | 9 variant (lihat tabel error) |
| `KitmapResult<T>` | `Result<T, KitmapError>` |
| `Document` | `{ id: u64, data: Value }` |
| `PAGE_SIZE` | 4096 |
| `HEADER_SIZE` | 64 |
| `FOOTER_SIZE` | 32 |
| `MAGIC` | `KMAP` |
| `VERSION` | 2 |
| `SLOT_SHIFT` / `SLOT_MASK` | 14 / 0x3FFF (data offset `(page << 14) \| slot`) |
| B+Tree `MAX_KEYS` / `LEAF_MAX_KEYS` | 199 / 180 |
