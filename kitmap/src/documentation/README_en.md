# Kitmap — Complete Guide

> **Version:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 135 passed (134 unit + 11 doctest) | **Dependencies:** velox, serde_json, bincode, parking_lot, uuid, crc32fast, snap, zstd

**Kitmap** is an *embedded document store* for Rust — a single-file JSON database with the `.kitmap` extension. Store any `serde_json::Value` document, query it with MongoDB-style `json!{}` filters, and index the primary key (`id`) with an **on-disk B+Tree**. Other document fields can optionally be indexed (secondary index) to speed up equality/range queries. All examples below are verified against the actual test suite (see `src/`).

---

## Table of Contents

- [For Beginners: What is Kitmap?](#for-beginners-what-is-kitmap)
- [Installation](#installation)
- [Basic Usage](#basic-usage)
- [Complete API (with Examples)](#complete-api-with-examples)
  - [1. Opening a Database — `Kitmap::open`](#1-opening-a-database--kitmapopen)
  - [1.0 Creating a File without Opening — `Kitmap::create`](#10-creating-a-file-without-opening--kitmapcreate)
  - [1.1 Sharing the DB — `clone_ref`](#11-sharing-the-db--cloneref)
  - [1.2 Opening with a Schema — `open_with_schema`](#12-opening-with-a-schema--open_with_schema)
  - [2. Insert — `insert`, `insert_fast`](#2-insert--insert-insert_fast)
  - [3. Read — `get_by_id`, `count`](#3-read--get_by_id-count)
  - [4. Update — `update_by_id`, `update_by_filter`, `update()`](#4-update--update_by_id-update_by_filter-update)
  - [5. Delete — `delete_by_id`, `delete_by_filter`, `delete()`](#5-delete--delete_by_id-delete_by_filter-delete)
  - [6. Query — `query()`, `which`, `sort`, `sort_desc`, `limit`, `collect`](#6-query--query-which-sort-sort_desc-limit-collect)
  - [7. Compact & Flush — `compact`, `flush`](#7-compact--flush--compact-flush)
  - [7.1 Secondary Index — `create_index`, `drop_index`, `indexes`](#71-secondary-index--create_index-drop_index-indexes)
  - [7.2 Store Info — `info`](#72-store-info--info)
- [Query Language (.kitmap)](#query-language-kitmap)
  - [A. Equality — `"field": value`](#a-equality--field-value)
  - [B. Comparison Operators — `">"`, `">="`, `"<"`, `"<="`, `"!="`](#b-comparison-operators--)
  - [C. Set Operators — `"in"`, `"not_in"`](#c-set-operators--in-not_in)
  - [D. Nested Fields — `"address.city"`](#d-nested-fields--addresscity)
  - [E. OR — `"$or"`](#e-or--or)
  - [F. Implicit AND](#f-implicit-and)
- [The .kitmap File Format](#the-kitmap-file-format)
- [Internal Architecture](#internal-architecture)
  - [Storage Layer (V3 hybrid)](#storage-layer-v3-hybrid)
  - [B+Tree Index](#btree-index)
- [Error Handling](#error-handling)
- [Limitations & Design Notes](#limitations--design-notes)
- [Tips & Tricks](#tips--tricks)
- [Quick Reference](#quick-reference)

---

## For Beginners: What is Kitmap?

Imagine you have a list of users and want to persist them to a file without a database server:

```rust
use kitmap::prelude::*;
use serde_json::json;

let db = Kitmap::open("data/users").unwrap(); // → data/users.kitmap
db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();
db.insert(json!({"id": 3, "name": "citra", "age": 35})).unwrap();
```

Then ask: **who is older than 27, sorted youngest first?**

```rust
let results = db.query()
    .which(json!({"age": {">": 27}})).unwrap()
    .sort("age")
    .collect().unwrap();
// [Document{ id: 1, data: {"age":30,"id":1,"name":"ali"} },
//  Document{ id: 3, data: {"age":35,"id":3,"name":"citra"} }]
```

Kitmap differs from a plain `HashMap`:

| Feature | `HashMap` | Kitmap |
|---------|-----------|--------|
| Persistence | lost on exit | stored in a `.kitmap` file |
| Query | none | `json!{}` filter + sort + limit |
| Index | none | on-disk B+Tree on `id` |
| Re-open | impossible | `Kitmap::open` reads it again |
| Concurrency | concurrent reads, serialized writes | `parking_lot::RwLock` (lifecycle gate: read=concurrent, write=serialized) |

---

## Installation

In `Cargo.toml`:

```toml
[dependencies]
kitmap = { path = "library/kitmap" }
serde_json = "1"
```

Kitmap uses `velox` (from the same workspace) for reads (mmap) and `std::fs` pwrite (`FileExt::write_at`) for in-place page writes.

---

## Basic Usage

### 1. Import and open a database

```rust
use kitmap::prelude::*;          // Kitmap, KitmapResult, KitmapError, QueryBuilder
use serde_json::json;

let db = Kitmap::open("app").unwrap(); // → app.kitmap (extension auto-added)
```

- If the file does not exist → created automatically (header + root page).
- If it exists → read back (header, page cache, B+Tree from `root_page_id`).

### 2. Write and read a document

```rust
let id = db.insert(json!({"id": 7, "name": "dewi", "age": 28})).unwrap();

let doc = db.get_by_id(7).unwrap().unwrap();
assert_eq!(doc.data["name"], "dewi");
```

### 3. Query with a filter

```rust
let adults = db.query()
    .which(json!({"age": {">=": 21}})).unwrap()
    .sort_desc("age")
    .collect().unwrap();
```

> Note: `.which()` returns a `KitmapResult` (because the clause is parsed), so it needs `.unwrap()`. The other methods (`sort`, `sort_desc`, `limit`) return `Self` directly and need no `.unwrap()`.

---

## Complete API (with Examples)

### 1.0 Creating a File without Opening — `Kitmap::create`

```rust
pub fn create(path: impl AsRef<Path>) -> KitmapResult<PathBuf>
pub fn create_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<PathBuf>
pub fn create_opt(path: impl AsRef<Path>, options: KitmapOptions) -> KitmapResult<PathBuf>
pub fn create_with_schema_opt<T>(path: impl AsRef<Path>, options: KitmapOptions) -> KitmapResult<PathBuf>
where
    T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
```

Unlike `open`, which holds an open file handle and keeps resources alive, `create` **only writes a valid empty `.kitmap` file** (header + root page) to disk and then **closes the handle**. Useful for preparing a file before it is used.

Behavior:
- **`.kitmap` extension added automatically** — `create("data/users")` → `data/users.kitmap`.
- **Parent folders created automatically** if missing.
- **Overwrites** — if the file already exists, its contents are replaced with a fresh empty file.
- Returns the final `PathBuf` — the file can be opened right away via `open`.
- The `_opt` variants (`create_opt` / `create_with_schema_opt`) accept `KitmapOptions` — fields in `options.indexes` are **pre-registered** as empty secondary indexes in the catalog, so a later `open` (with any options, even defaults) picks them up immediately.

```rust
use kitmap::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
}

// Empty free-form file (no schema):
let path = Kitmap::create("data/users").unwrap();   // → data/users.kitmap
let db = Kitmap::open(&path).unwrap();              // can be opened immediately
assert_eq!(db.count(), 0);

// A file prepared for a schema — the fingerprint is stored up front,
// so open_with_schema later takes the fast path (no scan/migration):
let path2 = Kitmap::create_with_schema::<User>("data/admins").unwrap();
let db2 = Kitmap::open_with_schema::<User>(path2).unwrap();
db2.insert(User { id: 1, name: "root".into() }).unwrap();
```

### 1. Opening a Database — `Kitmap::open`

```rust
pub fn open(path: impl AsRef<Path>) -> KitmapResult<Self>
```

Opens a `.kitmap` file, creating it if it does not exist. One `Kitmap` holds:
- `storage: Arc<Storage>` — I/O layer (mmap read, pwrite in-place write),
- `header: Arc<RwLock<Header>>` — metadata (`doc_count`, `root_page_id`, ...),
- `tree: Arc<RwLock<BTree>>` — primary-key index.

**Auto extension:** pass the path **without** `.kitmap` — it is added for you. Parent folders are also created automatically when missing.

```rust
let db = Kitmap::open("data/orders").unwrap();       // → data/orders.kitmap (created automatically + data/ folder)
let again = Kitmap::open("data/orders").unwrap();    // read back
// A path that already ends in .kitmap is also valid (no doubling):
let too = Kitmap::open("data/orders.kitmap").unwrap();
```

### 1.1 Sharing the DB — `clone_ref`

```rust
pub fn clone_ref(&self) -> Self
```

Creates a **new handle that shares the same state** — `storage`, `header`, and `tree` are shared via `Arc` (see internal architecture). No data is copied. Ideal for forwarding the DB to another function/handler (e.g. opened in `routes.rs`, then processed in a handler):

```rust
let db = Kitmap::open("data/orders").unwrap();
let db2 = db.clone_ref();               // another handle, same state

db.insert(json!({"id": 1, "name": "ali"})).unwrap();
assert_eq!(db2.count(), 1);             // db2 sees db's data
db2.insert(json!({"id": 2})).unwrap();
assert_eq!(db.count(), 2);              // and vice versa
```

To share across async tasks/threads, wrap it in `Arc` once and `Arc::clone` (or `clone_ref`) per handler:

```rust
use std::sync::Arc;
let db = Arc::new(Kitmap::open("data/orders").unwrap());
let h1 = db.clone_ref();   // Arc<Kitmap> → Kitmap (deref), same state
let h2 = Arc::clone(&db);  // or keep it as Arc<Kitmap>
```

### 1.2 Opening with a Schema — `open_with_schema`

```rust
pub fn open_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<Self>
where
    T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
```

**Optional.** Pass a struct when opening so that **`insert` takes the struct `T` directly** — missing/wrong fields are caught **at compile time** by Rust, not at runtime:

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
// db.insert(User { id: 3, name: "citra".into() }); // won't compile (age missing)
// db.insert(User { id: 4, name: "dewi".into(), age: "many" }); // won't compile
db.update_by_id(1, json!({"age": 31})).unwrap();                  // OK
// db.update_by_id(1, json!({"id": 99}));         // runtime error: id cannot change → KeyError
```

Rules:

- **`insert` / `insert_fast`** take `T` → missing field, wrong type, or extra field (depending on the struct) is a **compile-time error**. There is no path for an invalid doc to be stored.
- **`update_by_id` / `update()` builder** take a partial `Value` patch → the merged doc is still **runtime-validated** against the schema (`KitmapError::Schema`), since dynamic patches can't be typed.
- **Extra fields** (via update, or when adopting a legacy file) are rejected **only if** the struct uses `#[serde(deny_unknown_fields)]`. Without it, extra fields are allowed.
- The `id` field is injected into every document automatically (auto-id or explicit id alike).
- Opening a schema-less file with `open()` yields a `Kitmap<Value>` free-form handle, and `insert(json!{...})` remains available.

**Behavior with an existing file:**

| File condition | `open_with_schema` behavior |
|---|---|
| New file | Created with this struct's fingerprint |
| Same fingerprint (reopened with same type) | Fast path — opened directly, no scan |
| Schema-less (legacy) / mismatch | All docs scanned; **all conform** → fingerprint adopted, file left as-is; **any fail** → file renamed to `{path}.old`, new empty file created |
| Corrupt / not a kitmap / < 64 bytes | Renamed to `{path}.old`, new empty file created |

Opening a schema'd file with plain `open()` (no struct) is still allowed — back to free-form mode.

> **Important note:** the fingerprint is based on `type_name::<T>()`. Changing the struct shape **without renaming the type** does not change the fingerprint → migration is not detected. To force a migration, **rename the type** (or delete the file).

### 2. Insert — `insert`, `insert_fast`

```rust
pub fn insert(&self, doc: Value) -> KitmapResult<u64>       // durable (pwrite in-place + fsync)
pub fn insert_fast(&self, doc: Value) -> KitmapResult<u64>  // fast pwrite, no fsync
```

Both return the document `id`.

**Where the `id` comes from:**
1. If the document has a numeric positive `"id"` field → used as the primary key.
2. Otherwise auto-generated: `uuid::Uuid::v4`, first 8 bytes hashed into a `u64`.

**Duplicates** are rejected (`KitmapError::KeyError`):

```rust
db.insert(json!({"id": 1, "name": "ali"})).unwrap();
db.insert(json!({"id": 1, "name": "budi"}));   // Err(KeyError "duplicate id: 1")
```

```rust
let auto = db.insert(json!({"name": "no-id"})).unwrap();  // id > 0, unique
db.insert_fast(json!({"id": 100, "name": "budi"})).unwrap(); // id = 100
```

Speed trade-off: `insert` uses **pwrite in-place + fsync** (durable — data survives a crash), `insert_fast` uses pwrite **without fsync** (fastest, but a power loss can leave the file behind OS cache). Both write only the changed page/header — cost is O(page), not O(whole file).

### 3. Read — `get_by_id`, `count`

```rust
pub fn get_by_id(&self, id: u64) -> KitmapResult<Option<Document>>
pub fn count(&self) -> u64
```

```rust
match db.get_by_id(7).unwrap() {
    Some(doc) => println!("{}", doc.data),
    None      => println!("no such id 7"),
}

println!("total documents: {}", db.count()); // active docs (not deleted)
```

`Document` is a simple struct:

```rust
pub struct Document {
    pub id: u64,       // primary key
    pub data: Value,   // serde_json::Value of the document
}
```

### 4. Update — `update_by_id`, `update_by_filter`, `update()`

```rust
pub fn update_by_id(&self, id: u64, patch: Value) -> KitmapResult<bool>
pub fn update_by_filter(&self, where_clause: Value, patch: Value) -> KitmapResult<usize>
pub fn update(&self) -> UpdateHandle<'_>
```

`update_by_id` performs a **level-1 merge**: fields present in `patch` replace same-named fields; other fields are preserved. Implementation is delete-old + insert-new.

```rust
db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
db.update_by_id(1, json!({"age": 31})).unwrap();

let doc = db.get_by_id(1).unwrap().unwrap();
// doc.data["age"]  = 31   (replaced)
// doc.data["name"] = "ali" (preserved)
```

```rust
db.insert(json!({"id": 1, "city": "jakarta"})).unwrap();
db.insert(json!({"id": 2, "city": "jakarta"})).unwrap();
db.insert(json!({"id": 3, "city": "bandung"})).unwrap();

let updated = db.update_by_filter(json!({"city": "jakarta"}), json!({"zone": "west"})).unwrap();
assert_eq!(updated, 2); // ids 1 and 2
```

`update()` is a **chaining builder** with `.which(...).set(...).run()` — the same style as `query()`:

```rust
let updated = db.update()
    .which(json!({"age": {">": 20}})).unwrap()   // filter (Result because parsed)
    .set(json!({"status": "adult"}))               // patch to merge
    .run().unwrap();                                // execute → count updated
```

| Method | Signature | Notes |
|--------|-----------|-------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Add a `json!{}` filter. **Returns `Result`** → needs `unwrap`/`?` |
| `set` | `fn set(self, patch: Value) -> Self` | Patch merged into every matching document |
| `run` | `fn run(self) -> KitmapResult<usize>` | Execute update → count of updated docs |

> `update().run()` without `.set()` → error `QueryError("update requires .set(patch)")`. Without `.which()` → the update applies to **all** documents.

### 5. Delete — `delete_by_id`, `delete_by_filter`, `delete()`

```rust
pub fn delete_by_id(&self, id: u64) -> KitmapResult<bool>
pub fn delete_by_filter(&self, where_clause: Value) -> KitmapResult<usize>
pub fn delete(&self) -> DeleteHandle<'_>
```

```rust
assert!(db.delete_by_id(1).unwrap());      // true — found and deleted
assert!(!db.delete_by_id(999).unwrap());   // false — not present

let deleted = db.delete_by_filter(json!({"age": {">": 50}})).unwrap();
assert_eq!(deleted, 5);
```

`delete()` is a **chaining builder** with `.which(...).run()` — the same style as `query()`:

```rust
let deleted = db.delete()
    .which(json!({"age": {">": 50}})).unwrap()  // filter (Result because parsed)
    .run().unwrap();                               // execute → count deleted
assert_eq!(deleted, 5);
```

| Method | Signature | Notes |
|--------|-----------|-------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Add a `json!{}` filter. **Returns `Result`** → needs `unwrap`/`?` |
| `run` | `fn run(self) -> KitmapResult<usize>` | Execute delete → count of deleted docs |

> Delete removes the key from the B+Tree. File space is not reclaimed immediately — run `compact()` to reclaim it. Without `.which()` → the delete applies to **all** documents.

### 6. Query — `query()`, `which`, `sort`, `sort_desc`, `limit`, `collect`

```rust
pub fn query(&self) -> QueryHandle<'_>
```

`QueryHandle` supports chaining:

| Method | Signature | Notes |
|--------|-----------|-------|
| `which` | `fn which(self, clause: Value) -> KitmapResult<Self>` | Add a `json!{}` filter. **Returns `Result`** → needs `unwrap`/`?` |
| `sort` | `fn sort(self, field: &str) -> Self` | Sort ascending (number/string) |
| `sort_desc` | `fn sort_desc(self, field: &str) -> Self` | Sort descending |
| `limit` | `fn limit(self, n: usize) -> Self` | Limit result count |
| `collect` | `fn collect(self) -> KitmapResult<Vec<Document>>` | Execute query → docs |
| `collect_ids` | `fn collect_ids(self) -> KitmapResult<Vec<u64>>` | Execute query → ids only |

```rust
// All users, age ascending, take top 3
let top3 = db.query()
    .sort("age")
    .limit(3)
    .collect().unwrap();

// Adult users, age descending
let adults = db.query()
    .which(json!({"age": {">=": 21}})).unwrap()
    .sort_desc("age")
    .collect().unwrap();

// Matching ids only
let ids = db.query()
    .which(json!({"city": "jakarta"})).unwrap()
    .collect_ids().unwrap();
```

**Sorting note:** values are compared only when the types match (number vs number, string vs string). A field missing from a document is treated as "incomparable" (`Ordering::Equal`).

### 7. Compact & Flush — `compact`, `flush`

```rust
pub fn compact(&self) -> KitmapResult<()>
pub fn flush(&self) -> KitmapResult<()>
```

```rust
// After many deletes, reclaim file space
db.compact().unwrap();

// Force header + data to disk now
db.flush().unwrap();
```

**How `compact` works (format V3):**
1. Take the exclusive `lifecycle` write guard.
2. Write a temporary file (`.compact.<pid>.kitmap`) containing the entire RAM state (header + index pages + all cold blocks + hot slot) via `velox::write` (atomic).
3. `rename` the temp file over the original.
4. `Storage::reload()` — reopen the file handle, clear caches, re-read the header.

Besides being called manually, `compact` also runs **automatically** from `insert_with_id`: when the B+Tree index approaches the cold region (`index_space_exhausted()`, threshold `INDEX_SPACE_THRESHOLD`), an insert triggers `compact_internal()` without having to call `compact()`.

> `flush` writes the header (128B) in-place and calls `fsync` to force it to disk. Plain `insert` is already durable (fsync per page + header); `insert_fast` skips fsync, so call `flush` after a burst of fast inserts if you want them persisted.

### 7.1 Secondary Index — `create_index`, `drop_index`, `indexes`

```rust
pub fn create_index(&self, field: &str) -> KitmapResult<()>
pub fn drop_index(&self, field: &str) -> KitmapResult<bool>
pub fn indexes(&self) -> Vec<String>
```

Besides the primary B+Tree (id), you can create a **secondary index** on any document field to speed up equality (`"field": value`), membership (`"in"`), and range (`">"`, `">="`, `"<"`, `"<="`) queries:

```rust
let db = Kitmap::open("users.kitmap").unwrap();

// Build an index on the "name" field (idempotent — skipped if it exists)
db.create_index("name").unwrap();

// Equality query now uses the index (no full scan)
let ids = db.query().which(json!({"name": "budi"})).unwrap()
    .collect_ids().unwrap();

// List active indexes (sorted)
println!("{:?}", db.indexes()); // ["name"]

// Drop the index (false if the field is not indexed)
let removed = db.drop_index("name").unwrap();
```

**Building indexes:** `create_index` builds the index from **all** existing documents in the file right away. You can also build indexes at `open` time via `KitmapOptions` (or the `with_index` builder):

```rust
let db = Kitmap::open_opt("users.kitmap", KitmapOptions {
    indexes: vec!["name".to_string(), "city".to_string()],
    ..Default::default()
}).unwrap();

// Equivalent with the builder (define options first, then use):
let opts = KitmapOptions::new().with_index("name").with_index("city");
let db = Kitmap::open_with_schema_opt::<User>("users", opts).unwrap();
```

**Indexes at `create` time:** the `create_opt` / `create_with_schema_opt` variants accept the same `KitmapOptions` — fields in `indexes` are **pre-registered** as empty indexes in the catalog when the file is created, so any later `open` (with any options) uses them right away:

```rust
// The file is born with the "name" index already registered.
let path = Kitmap::create_with_schema_opt::<User>("data/admins",
    KitmapOptions::new().with_index("name")).unwrap();
let db = Kitmap::open_with_schema::<User>(path).unwrap(); // "name" index active
```

**How the index works:**
- Each indexed field has its own **secondary B+Tree** with a **sortable** `Vec<u8>` key (null, bool, number, string — byte order follows value order), stored in a `catalog`-typed page referenced from the header (`secondary_root`). Indexes are **persistent** — reloaded automatically on `open`.
- **Automatic maintenance**: `insert` adds entries, `delete` removes them (the doc is read before the tombstone), `update` goes through the delete+insert path, and `compact` rebuilds all indexes in the new file.
- **Duplicate values are allowed** — the index is not a unique constraint; one value may point to many documents.

**Full-scan fallback:** the index is only an *optimization* — scan results are always re-evaluated against the filter, and queries that cannot use the index (e.g. `"!="`, `"not_in"`, `"$or"`, or non-encodable array/object values) automatically **fall back to a full scan** that stays correct. So `create_index` never changes query results, it only speeds some of them up.

### 7.2 Store Info — `info`

```rust
pub fn info(&self) -> KitmapResult<StoreInfo>
```

Fetch complete store info in one call — the **V3 header** contents, **file size**, active **secondary indexes**, and the **open options**. Useful for diagnostics/instrumentation. Returns the `StoreInfo` struct (`serde::Serialize` — ready to use in server responses):

```rust
let info = db.info().unwrap();
println!("path  : {}", info.path);              // "data/users.kitmap"
println!("bytes : {}", info.file_size);         // size on disk
println!("docs  : {}", info.header.doc_count);  // active document count
println!("index : {:?}", info.indexes.iter().map(|i| &i.field).collect::<Vec<_>>());
// → ["name"]
```

`StoreInfo` fields:

| Field | Type | Description |
|-------|------|-------------|
| `path` | `String` | `.kitmap` file path (with extension) |
| `file_size` | `u64` | Size of the file on disk (bytes) |
| `header` | `HeaderInfo` | All V3 header fields (see below) |
| `indexes` | `Vec<IndexInfo>` | Active indexes: `{ field, root_page_id }`, sorted by field |
| `cache_limit_bytes` | `Option<usize>` | RAM cache limit from open options (`None` = unbounded) |
| `lock` | `bool` | Whether the `.kitlock` sidecar was taken on open |

`HeaderInfo` holds the raw 128-byte header fields: `version`, `page_size`, `doc_count`, `root_page_id`, `free_page_id`, `next_page_id`, `schema_fingerprint`, `active_data_page`, `next_data_page_id`, `cold_start_offset`, `hot_slot_offset`, `secondary_root`. The `KitmapOptions` builder now also has `with_cache_limit_bytes(bytes)` and `with_lock(bool)` alongside `with_index(field)`.

### 8. JSON Export — `export_raw`

```rust
pub fn export_raw(&self) -> KitmapResult<PathBuf>
```

Exports the **full contents of the `.kitmap` file** to a JSON file stored **next to** the `.kitmap` file (same name, `.json` extension):

```rust
let out = db.export_raw().unwrap();
// "data/users.kitmap" → "data/users.json" (full structural dump)
```

The result is not just a document array — it's a **complete dump of the file structure**:

```json
{
  "format": "kitmap",
  "magic": "KMAP",
  "version": 3,
  "page_size": 4096,
  "file": "data/users.kitmap",
  "header": {
    "doc_count": 2,
    "root_page_id": 0,
    "free_page_id": 18446744073709551615,
    "next_page_id": 2,
    "next_data_page_id": 2,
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

- `header` — file metadata: `doc_count`, `root_page_id`, `free_page_id` (free-list head; `u64::MAX` = empty), `next_page_id`, `next_data_page_id`, `schema_fingerprint`.
- `btree.pages` — every B+Tree node: internal (`keys` + `children`), leaf (`keys` + `data_offsets` + `next_leaf`). `data_offsets` = `(page_id << 14) | slot`.
- `data_pages` — document records per **slot** inside a data page (`page_id`, `slot`, `id`, `deleted`, `doc`). Multiple records share one page. The active data page (hot slot) and already-sealed cold blocks are read via `read_data_page`; `page_id` here is the `data_id`. Deleted documents are **still exported** with `deleted: true`.
- `free_list` — reclaimed pages (can be claimed again by an insert).
- Written **atomically** (`velox::write`) — the file can't be corrupted by a crash mid-write.
- Returns the `PathBuf` of the written JSON file.

> Note: when the database is empty (0 documents), `data_pages` is indeed empty `[]` — the B+Tree nodes are still exported under `btree.pages`, so the JSON file is never truly empty.

---

## Query Language (.kitmap)

Query clauses are written as `serde_json::Value` (usually `json!{...}`). The parser turns them into a `Filter` AST evaluated per document.

### A. Equality — `"field": value`

```rust
.which(json!({"name": "ali"}))
```

Matches when `doc["name"] == "ali"` (full `serde_json::Value` comparison).

### B. Comparison Operators — `">"`, `">="`, `"<"`, `"<="`, `"!="`

Multiple operators in one field object — all must be true (AND):

```rust
.which(json!({"age": {">": 25, "<=": 35}}))          // 25 < age <= 35
.which(json!({"age": {">": 50}}))
.which(json!({"name": {"!=": "ali"}}))
```

| Operator | Meaning |
|----------|---------|
| `>` | greater than (numbers, or lexicographic strings) |
| `>=` | greater than or equal |
| `<` | less than |
| `<=` | less than or equal |
| `!=` | not equal |
| `=` | equal (explicit) |

### C. Set Operators — `"in"`, `"not_in"`

```rust
.which(json!({"name": {"in": ["ali", "budi"]}}))
.which(json!({"name": {"not_in": ["ali", "budi"]}}))
```

- `in` — field is in the array (must be an array, otherwise `QueryError`).
- `not_in` — field is not in the array, or the field is absent from the document.

### D. Nested Fields — `"address.city"`

Dot-separated paths for nested fields:

```rust
.which(json!({"address.city": "jakarta"}))
```

Each segment is split on `.` and `doc.get(segment)` descends one level.

### E. OR — `"$or"`

An array of clauses; **at least one** must be true:

```rust
.which(json!({
    "$or": [
        {"name": "ali"},
        {"age": {">=": 35}}
    ]
}))
```

Matches ali (name), citra (age 35), etc. `$or` must be an array of filter objects.

### F. Implicit AND

- Multiple fields in one object → AND.
- Multiple operators in one field object → AND.
- Multiple chained `.which(...)` → AND (all filters evaluated).

---

## The .kitmap File Format

```
[Header 128B]  magic "KMAP", version(3), page_size, doc_count, root_page_id,
               free_page_id, next_page_id, schema_fingerprint, active_data_page,
               next_data_page_id, cold_start_offset, hot_slot_offset
[Index Region] fixed 4KB B+Tree pages (root at page 0) — pwrite in-place
[Slack Reserve] ~3MB gap — index growth room before auto-compact
[Cold Region]  variable-length compressed data blocks:
               [magic "KMB1"][data_id][len][kind][crc32][zstd payload]
[Hot Slot]     one active data page (4KB, uncompressed) at the end of file
```

### Header (128 bytes)

| Offset | Size | Field |
|--------|------|-------|
| 0 | 4 | magic `KMAP` |
| 4 | 4 | `version` (3) |
| 8 | 4 | `page_size` (4096) |
| 12 | 8 | `doc_count` |
| 20 | 8 | `root_page_id` |
| 28 | 8 | `free_page_id` (free-list head; `u64::MAX` = null) |
| 36 | 8 | `next_page_id` (next index page; page 0 = root) |
| 44 | 8 | `schema_fingerprint` (`0` = schema-less / legacy; hash of `type_name::<T>()` when opened with `open_with_schema`) |
| 52 | 8 | `active_data_page` — active data page (hot slot); `0` = none yet |
| 60 | 8 | `next_data_page_id` — next data page (used as the cold block's `data_id`) |
| 68 | 8 | `cold_start_offset` — byte offset where the cold region starts (`HEADER_SIZE + SLACK_SIZE`) |
| 76 | 8 | `hot_slot_offset` — byte offset of the hot slot (right at the end of the cold region) |
| 84 | 44 | reserved |

`PageId::offset()` = `128 + page_id * 4096`.

### Cold Region — compressed data blocks (V3)

Data pages that are **full (sealed)** are **zstd-compressed (level 3)** and appended as variable-length blocks:

```
[magic "KMB1": 4][data_id: u64][len: u32][kind: u32][crc32: u32][zstd payload]
```

- `data_id` = `next_data_page_id` at write time — this becomes that data page's `page_id`.
- `kind` = the compression algorithm: `KIND_ZSTD` (1, default since T-033 — much better ratio for repetitive text, decompression stays very fast) or `KIND_SNAPPY` (0) for blocks from older V3 files.
- `crc32` = `crc32fast` of the compressed payload — validated on decode (mismatch → error).
- Blocks are appended at `cold_end` (end of the cold region). On `open`, the cold region is scanned via `velox::map` to build the `block_index` (RAM cache) → old blocks are read **without I/O**.
- The hot slot (active data page, uncompressed) always sits at the very end of the file (`hot_slot_offset`); when full it is `seal`ed and becomes a new cold block, and a fresh hot slot is allocated after it.

### Document Record & Slot-Page (many records per page)

The internal layout of **one data page** — used for the hot slot and the cold block payload alike:

```
[low: u32][high: u32]  [slot_0..slot_n: u32]  [record_n...record_0 (bottom-up)]
```

- `low` = next slot-table position (starts at 8, grows 4 per slot); `high` = record-region start (starts at 4096, shrinks on append).
- Each slot points to a `DocRecord`'s offset:
  ```
  [id: u64][flags: u8][json_len: u32][json_bytes][checksum: u32]
  ```
  `flags` bit 0 = deleted (tombstone, written in-place — slot index stays stable).
- `checksum` = `crc32fast` of `json_bytes` — validated on decode; mismatch → `Serialize` error.
- A single record must fit within one page; larger records are rejected with an error.
- `data_offset` in the B+Tree = `(page_id << 14) | slot` (max 2^18 pages ≈ 1 GB file, 16,384 slots/page).
- Update = tombstone old record + append new record on the same page (no new page allocation).

---

## Internal Architecture

### Storage Layer (V3 hybrid)

`Storage` (src/storage.rs) keeps a **persistent file handle** and writes only the bytes that changed:

| Operation | API | Behavior |
|-----------|-----|----------|
| Read index page | `velox::map` (mmap) | zero-copy, no syscall per read |
| Write index page | `FileExt::write_at` (pwrite in-place) | writes 4 KB at offset `128 + page_id*4096`, extends file if needed |
| Header | `FileExt::write_at` at offset 0 | writes 128 B header in-place |
| Write data | `append_hot` → `seal_hot` → `append_cold_block` | 4KB uncompressed hot slot in RAM + pwrite at EOF; when full → zstd-compress + append a cold block |
| Read data | `read_data_page` | hot from RAM; cold from the **raw-page cache** (zstd decompress + crc **once** on cache miss), then direct clone |
| fsync | `File::sync_data` | durable mode only (`insert`, not `insert_fast`) |

Additional features:
- **Block index** (`block_index: RwLock<Vec<Option<Vec<u8>>>>`) — directory of cold blocks (offset+len) in RAM; built at `open` by scanning the cold region (`load_state` via `velox::map`). The **cache** (`Cache`) stores **decoded raw pages**, not compressed blocks — repeated reads never re-decompress. Also used by auto-recreate when the file is missing (compressed blocks re-encoded from the cache).
- **Hot slot** (`hot_slot: RwLock<Vec<u8>>`) — active 4KB uncompressed data page; new records are appended here then pwritten at `hot_slot_offset`.
- **Slack Reserve** — `SLACK_SIZE` (3MB) gap between the index region and the cold region as index growth room; when the index approaches the cold region (`index_space_exhausted()`), an insert triggers **auto-compact** (`compact_internal`).
- **Allocator** — `allocate_page()` uses `next_page_id` from the header (index pages); data pages use `next_data_page_id`.
- **Free-list** — `free_page()` stores the `next_free` pointer in the page's first 8 bytes.
- **Reload** — `reload()` for compact: reopens the file handle (the path was replaced by `rename`), clears caches, re-reads the header. The handle is opened with share-mode `DELETE` (Windows) so `rename` can replace the file while it is open.

### B+Tree Index

`BTree` (src/btree.rs) indexes `id → data_offset` (offset = `(page_id << 14) | slot`).

**On-disk node (4096 bytes):**

```
[type: u8][count: u32] [keys: u64 × count at offset 8] [children/offsets at offset 1600]
```

| Node | byte 0 | Keys (offset 8, 8B/key) | Children (offset 1600) |
|------|--------|------------------------|------------------------|
| Leaf | 0 | `id` | `data_offsets` u32 (4B) |
| Internal | 1 | separator `id` | `child_page_id` u64 (8B, count+1) |

**Parameters:**

| Constant | Value |
|----------|-------|
| `MAX_KEYS` (internal) | 199 |
| `LEAF_MAX_KEYS` (leaf) | 180 |

**Important behaviors:**
- **Internal separator keys are real document keys** → `search` descends to `children[idx+1]` on an exact match (does not stop).
- **Leaf split** splits the keys in half, the left node stores `next_leaf = Some(new_page)`, and the new node carries the old `next_leaf` — the leaf chain stays intact (used by `range_scan`).
- **Internal split** — the middle key becomes the first key of the new node (separator) and is lifted to the parent.
- **Delete** — removes the key and its `data_offsets` entry from the leaf node. No rebalance/underflow; space is reclaimed by `compact`.
- **Range scan** — descends to the first relevant leaf, then follows the `next_leaf` chain.

**Secondary index (optional):** every indexed field (see §7.1) has its own **secondary B+Tree** in the `sindex.rs` module — internal node type 4 / leaf type 3, key is a **sortable** `Vec<u8>` (kind null/bool/number/string; `sortable_f64` xors the exponent bits so byte order matches value order), value is the `data_offset` u32 from the primary B+Tree. The root index is registered in a `catalog`-typed page and referenced from the header (reserved `secondary_root`). Parameters: `MAX_KEY_LEN=2000`, `SPLIT_BYTES=3800`, 60% splitter, duplicate keys allowed. The query planner only uses the index for `AND` conjunctions containing Eq/In/range on indexed fields; anything else falls back to a full scan.

---

## Error Handling

Every public API returns `KitmapResult<T> = Result<T, KitmapError>`:

```rust
use kitmap::{Kitmap, KitmapError};

match db.get_by_id(999) {
    Ok(Some(doc)) => println!("found: {doc:?}"),
    Ok(None)      => println!("not found"),
    Err(e)        => println!("error: {e}"),
}
```

| Variant | Meaning |
|---------|---------|
| `NotFound(String)` | File not found |
| `InvalidPath(String)` | Invalid path |
| `InvalidFormat(String)` | Not a valid `.kitmap` / bad magic / odd node / page out of bounds |
| `DocNotFound(u64)` | Document id missing (used by `update_by_id`) |
| `QueryError(String)` | Query parse failed (unknown operator, `$or` not an array, etc.) |
| `Io(std::io::Error)` | I/O error (also from `velox::VeloxError`) |
| `Serialize(String)` | Serialize/deserialize failure, checksum mismatch |
| `KeyError(String)` | `id` is not a positive number, or `id` is a duplicate |
| `Schema(String)` | A document produced by **update** violates the schema from `open_with_schema` (missing field / wrong type, or extra field with `deny_unknown_fields`) — typed `insert` never yields this (compile-time error) |
| `AlreadyLocked` | collection locked by another process — a second process opening the same path gets this (unless `lock: false`) |

All variants implement `Display` and `std::error::Error`, plus `From<std::io::Error>` and `From<velox::VeloxError>`.

---

## Limitations & Design Notes

1. **One record per page** — a JSON document (after encoding) must fit in a 4096-byte page (≈4083 bytes of data). Larger documents are not yet supported; small records are packed **many records per page** (slot-page).
2. **Delete does not reclaim immediately** — `delete_*` removes the key from the tree, decrements `doc_count`, and **marks the record page deleted**; the file stays large until `compact()` runs (compact drops deleted records).
3. **Update/delete by filter are full scans** — `update_by_filter`/`delete_by_filter` scan all pages (O(pages)). No secondary index yet.
4. **Query is a full scan** — `QueryHandle::collect()` scans all pages and filters in memory. The B+Tree index is currently used only for `get_by_id` and duplicate checks.
5. **Cross-process locking active (default)** — `open`/`open_with_schema`/`open_opt` create the `{path}.kitlock` sidecar and lock it exclusively; a second process opening the same path gets `AlreadyLocked` (the lock is released automatically when the handle is closed/on `Drop`). Use `KitmapOptions { lock: false }` only if your application manages cross-process concurrency itself.
6. **Writes are serialized** — every mutation (`insert`/`insert_fast`/`update_*`/`delete_*`/`flush`/`compact`) takes an **exclusive write guard** on a `lifecycle` lock; reads (`get_by_id`, `count`, `query().collect()`) take a read guard and run **concurrently**. Reason: the B+Tree and the header are shared state — two concurrent mutations would corrupt the index and the header, and two writers to the same page would lose updates. Storage is **pwrite in-place per page** (O(page), not O(whole file)), so serializing is cheap. So: many readers ✓, one writer at a time.
7. **Duplicate-id check is atomic** — `BTree::insert` rejects existing keys (it runs under the tree write lock), so two threads inserting the same `id` cannot both succeed; exactly one wins.
8. **Auto-ids are not sequential** — automatic ids come from a UUID hash, so they are unordered (not incremented). Provide your own `"id"` when ordering matters.
9. **Level-1 merge update** — `update_by_id` merges only one level (not recursive into nested objects).
10. **`in`/`not_in` are exact** — comparison uses the full `Value` (number vs string are not equal, `1` vs `1.0` are not equal).
11. **Operators not yet available** — `$and`, `$not`, `$exists`, `$regex`, nested `$or` inside a field, etc. Only the operators listed in the Query Language section.
12. **Schema fingerprint = `type_name::<T>()`** — changing the struct shape without renaming the type does not change the fingerprint. **Rename the type** (or delete the file) to force a migration of an old file. Extra fields are rejected only when the struct uses `#[serde(deny_unknown_fields)]` — without it, docs with extra fields are still valid.
13. **`open_with_schema` scans only on mismatch** — only when the fingerprint differs or the file is legacy (schema-less) are docs scanned for conformance; if all conform, the fingerprint is adopted and the file is left as-is (data is safe).
14. **Auto-recreate when the file is deleted at runtime** — if the `.kitmap` file is deleted while the server is running, the next operation that touches disk (write/flush/read of a non-cached page) automatically recreates the file at the **same path** (name & location from `open`) by materializing RAM state (header + page cache); in-RAM data is not reset and the operation does not fail. Reads that hit the cache only succeed without writing a file. **Limitation:** because pages are loaded lazily, the recreate only persists pages that were loaded into the cache during this session; pages from an older session that were never read are written as empty pages — that data may be lost. To stay safe, call `query().collect()` (or `scan()`) once at the start of the session to fully populate the cache before there is any risk of the file being deleted.
15. **Compressed cold blocks are cached in RAM** — `block_index` keeps the compressed payload of every cold block in memory (built at `open`), so old data reads need no I/O, but memory grows with the amount of data in the cold region. The default compression is **zstd level 3** (`KIND_ZSTD`); blocks from older V3 files with kind `KIND_SNAPPY` are still decoded automatically.
16. **V2 files are no longer supported** — `VERSION` is now 3. Opening a v1/v2 `.kitmap` file → `InvalidFormat` error; the file is renamed to `{path}.old` and a new empty file is created (old data is not migrated).

---

## Tips & Tricks

1. **`.which()` needs `.unwrap()`** — it returns a `Result` (parsing can fail); use `?` in a `KitmapResult` function, or `.unwrap()` in quick examples. The other `QueryHandle` methods don't need it.
2. **Provide your own `"id"` when ordering matters** — leave it automatic only for data whose id is unimportant; automatic ids are 8-byte UUID hashes and can be very large.
3. **Don't forget `compact()` after many deletes** — `count()` is correct right after delete, but the physical file only shrinks after compact.
4. **Use `insert_fast` for bulk, `insert` for important data** — fast writes skip fsync and are quicker; use `insert` (fsync per write) for data that must survive a crash. `flush()` fsyncs everything after a burst.
5. **Sort only same-typed fields** — if a field mixes numbers/strings/presence, sorting can look random. Normalize your schema first.
6. **Query without a filter = full scan** — `db.query().collect()` returns every document; for large data consider filters that narrow the result.
7. **Nested fields use dots** — `"address.city"` works directly; no need to build a manual `Filter`.
8. **Use `clone_ref()` to forward the DB** — the handle from `clone_ref` shares the same storage; handy for handlers/routers.
9. **Thread-safe for concurrent reads, serialized writes** — sharing via `Arc` + `clone_ref` is safe across threads; writes are serialized automatically by the internal lock, so no extra application-level locking is needed.
10. **All examples are verified** — the examples in this README mirror the tests in `src/api/tests.rs` (see `insert_and_get`, `query_range`, `update_by_id`, etc.).

---

## Quick Reference

### Top-Level API (Kitmap)

| Method | Signature | Notes |
|--------|-----------|-------|
| `create` | `fn create(path: impl AsRef<Path>) -> KitmapResult<PathBuf>` | Create a valid empty `.kitmap` file **without opening it** (handle closed); `.kitmap` extension auto-added; **overwrites** existing files; returns the final path |
| `create_with_schema` | `fn create_with_schema<T>(path) -> KitmapResult<PathBuf>` | Same as `create`, but stores `T`'s schema fingerprint → later `open_with_schema` takes the fast path |
| `create_opt` / `create_with_schema_opt` | `fn create_opt(path, options: KitmapOptions) -> KitmapResult<PathBuf>` | Create variants with options — fields in `options.indexes` are pre-registered as empty indexes in the catalog at file creation |
| `open` | `fn open(path: impl AsRef<Path>) -> KitmapResult<Self>` | Open/create a `.kitmap` file (free-form); `.kitmap` extension auto-added |
| `open_with_schema` | `fn open_with_schema<T>(path) -> KitmapResult<Self>` | Open → `Kitmap<T>`; `insert(T)` is typed (compile-time errors); `Value` update patches validated at runtime; non-conforming file → `.old`; `.kitmap` extension auto-added |
| `open_opt` | `fn open_opt(path, options: KitmapOptions) -> KitmapResult<Self>` | Open with options: `cache_limit_bytes` (bounded RAM cache), `lock` (cross-process `.kitlock`), `indexes` (build secondary indexes at open) |
| `clone_ref` | `fn clone_ref(&self) -> Self` | New handle, shared state (via `Arc`) |
| `insert` | `fn insert(&self, doc: Value) -> KitmapResult<u64>` | Insert (durable: pwrite + fsync) → id |
| `insert_fast` | `fn insert_fast(&self, doc: Value) -> KitmapResult<u64>` | Insert (fast: pwrite, no fsync) → id |
| `get_by_id` | `fn get_by_id(&self, id: u64) -> KitmapResult<Option<Document>>` | Read one document |
| `update_by_id` | `fn update_by_id(&self, id: u64, patch: Value) -> KitmapResult<bool>` | Merge patch + save |
| `update_by_filter` | `fn update_by_filter(&self, where: Value, patch: Value) -> KitmapResult<usize>` | Update all matches → count |
| `update` | `fn update(&self) -> UpdateHandle<'_>` | Update builder: `.which().set().run()` |
| `delete_by_id` | `fn delete_by_id(&self, id: u64) -> KitmapResult<bool>` | Delete one document |
| `delete_by_filter` | `fn delete_by_filter(&self, where: Value) -> KitmapResult<usize>` | Delete all matches → count |
| `delete` | `fn delete(&self) -> DeleteHandle<'_>` | Delete builder: `.which().run()` |
| `query` | `fn query(&self) -> QueryHandle<'_>` | Start query chaining |
| `count` | `fn count(&self) -> u64` | Active document count |
| `info` | `fn info(&self) -> KitmapResult<StoreInfo>` | Full info: V3 header, file size, active indexes, open options |
| `compact` | `fn compact(&self) -> KitmapResult<()>` | Reclaim file space |
| `flush` | `fn flush(&self) -> KitmapResult<()>` | Force header to disk |
| `export_raw` | `fn export_raw(&self) -> KitmapResult<PathBuf>` | Full structural dump (header, B+Tree, data pages, free list) to JSON next to the `.kitmap` (`.json`), atomic |
| `create_index` | `fn create_index(&self, field: &str) -> KitmapResult<()>` | Build a secondary index on a field (idempotent) — speeds up Eq/In/range queries |
| `drop_index` | `fn drop_index(&self, field: &str) -> KitmapResult<bool>` | Drop a secondary index → false if the field is not indexed |
| `indexes` | `fn indexes(&self) -> Vec<String>` | List indexed fields (sorted) |

### QueryHandle

| Method | Return | Notes |
|--------|--------|-------|
| `which` | `KitmapResult<Self>` | Add a `json!{}` filter |
| `sort` | `Self` | Sort ascending |
| `sort_desc` | `Self` | Sort descending |
| `limit` | `Self` | Limit results |
| `collect` | `KitmapResult<Vec<Document>>` | Execute → documents |
| `collect_ids` | `KitmapResult<Vec<u64>>` | Execute → ids |

### UpdateHandle

| Method | Return | Notes |
|--------|--------|-------|
| `which` | `KitmapResult<Self>` | Add a `json!{}` filter |
| `set` | `Self` | Patch to merge |
| `run` | `KitmapResult<usize>` | Execute → count updated |

### DeleteHandle

| Method | Return | Notes |
|--------|--------|-------|
| `which` | `KitmapResult<Self>` | Add a `json!{}` filter |
| `run` | `KitmapResult<usize>` | Execute → count deleted |

### Query Operators

| Form | Example | Meaning |
|------|---------|---------|
| Equality | `{"name": "ali"}` | field == value |
| Range | `{"age": {">": 25, "<=": 35}}` | combined comparisons (AND) |
| NotEqual | `{"name": {"!=": "ali"}}` | field != value |
| In | `{"name": {"in": ["a","b"]}}` | field is in array |
| NotIn | `{"name": {"not_in": ["a","b"]}}` | field is not in array |
| Nested | `{"address.city": "jakarta"}` | nested field |
| OR | `{"$or": [ {...}, {...} ]}` | at least one is true |

### Types & Constants

| Item | Value |
|------|-------|
| `KitmapError` | 10 variants (see error table) |
| `KitmapResult<T>` | `Result<T, KitmapError>` |
| `Document` | `{ id: u64, data: Value }` |
| `KitmapOptions` | `{ cache_limit_bytes, lock, indexes }` + builder `with_index(field)` / `with_cache_limit_bytes(bytes)` / `with_lock(bool)` |
| `PAGE_SIZE` | 4096 |
| `HEADER_SIZE` | 128 |
| `FOOTER_SIZE` | 32 |
| `MAGIC` | `KMAP` |
| `VERSION` | 3 |
| `SLACK_SIZE` | 3 MB (index → cold region gap) |
| `INDEX_SPACE_THRESHOLD` | `256 * PAGE_SIZE` (auto-compact trigger) |
| `COLD_MAGIC` | `KMB1` (cold block start) |
| `BLOCK_HEADER_SIZE` | 24 |
| `KIND_SNAPPY` / `KIND_ZSTD` | 0 (older V3 files) / 1 (default) |
| `DEFAULT_ZSTD_LEVEL` | 3 |
| `SLOT_SHIFT` / `SLOT_MASK` | 14 / 0x3FFF (data offset `(page << 14) \| slot`) |
| B+Tree `MAX_KEYS` / `LEAF_MAX_KEYS` | 199 / 180 |
