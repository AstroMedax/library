# Velox — Complete Guide

> **Version:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 119 passed (118 unit + 1 doctest) | **Methods:** ~130+

**Velox** is a file I/O library for Rust that is **safe-by-default**: writes are atomic (temp + rename), paths are protected from traversal, file extensions are validated against real content, and every API returns an explicit `VeloxResult`. Velox covers the common needs — read, write, copy, move, type detection, binary/text, memory-mapping, and async I/O — with a single import. All examples and outputs below are verified from running the actual code (see `examples/api_output.txt`).

---

## Table of Contents

- [For Beginners: What is Velox?](#for-beginners-what-is-velox)
- [Installation](#installation)
- [Basic Usage](#basic-usage)
- [API Categories (Complete with Examples)](#api-categories-complete-with-examples)
  - [1. Reading Files](#1-reading-files)
  - [2. Writing Files](#2-writing-files)
  - [3. Safe Paths](#3-safe-paths)
  - [4. Copy & Move](#4-copy--move)
  - [5. File Information](#5-file-information)
  - [6. Lock-Free Handle (SharedFile)](#6-lock-free-handle-sharedfile)
  - [7. Memory-Mapped (MappedFile)](#7-memory-mapped-mappedfile)
  - [8. File Type Detection](#8-file-type-detection)
  - [9. Binary & Text](#9-binary--text)
  - [10. Error Handling](#10-error-handling)
  - [11. Async I/O (AsyncFile & IoQueue)](#11-async-io-asyncfile--ioqueue)
- [Feature Flags](#feature-flags)
- [Tips & Tricks](#tips--tricks)
- [Quick Reference](#quick-reference)

---

## For Beginners: What is Velox?

Imagine you want to **store data to a file safely**:

1. Write the data → if the process crashes halfway, the old file must not be corrupted.
2. When processing a user-supplied filename, make sure `../../etc/passwd` cannot "escape" outside the folder.
3. When accepting an upload, check: is this really a PNG, or just a fake extension?

**Without Velox** (lots of manual plumbing):

```rust
use std::fs;
use std::io::Write;

// Atomic write: create temp, write, rename.
let tmp = ".data.txt.velox-tmp";
let mut f = fs::File::create(tmp)?;
f.write_all(b"hello world")?;
f.sync_all()?;
fs::rename(tmp, "data.txt")?;
```

**With Velox** (one call, safe):

```rust
use velox::prelude::*;

velox::write("data.txt", b"hello world")?; // temp + rename + auto-create parent dir
```

Velox makes your file operations **shorter**, **safer**, and **not prone to path traversal**. Besides atomic writes, Velox provides chunked streaming, parallel copy, magic-byte type detection, binary helpers (hex/base64/endian), memory-mapping, and an async I/O queue.

---

## Installation

In `Cargo.toml`:

```toml
[dependencies]
velox = { path = "library/velox" }
```

Default features are `mmap` + `async`. If you only need the synchronous core:

```toml
velox = { path = "library/velox", default-features = false }
```

---

## Basic Usage

### 1. Import all common APIs

```rust
use velox::prelude::*;
```

The prelude covers read/write/copy/move functions, `detect`, `validate_extension`, binary helpers (`encode_hex`, `decode_base64`, etc.), `sanitize_name`, `ensure_within`, `join`, and the types `AtomicWriter`, `ChunkReader`, `ChunkWriter`, `BatchReport`, `DetectedType`, `FileValidationError`, `SharedFile`, `ShareMode`, `Durability`, and `VeloxError`/`VeloxResult`. The `binary` module (endian helpers) and `path` module are reached via full paths (`velox::binary::read_u32_le`, `velox::path::sanitize_name`).

### 2. Your first write & read roundtrip

```rust
use velox::prelude::*;

let path = "notes.txt";
velox::write(path, b"hello world")?;    // atomic + auto-create parent dir
let content = velox::read_string(path)?; // "hello world"
println!("{content}");                    // Output: hello world
```

### 3. Always handle errors

Every API returns `VeloxResult<T>` (`Result<T, VeloxError>`). Use `?` inside functions that return `Result`, or `match` when you need to distinguish variants (see [Error Handling](#10-error-handling)).

---

## API Categories (Complete with Examples)

### 1. Reading Files

**What is it for?** Reading whole files, chunked streaming with low memory, reading a specific byte range, skipping bytes, and copying the remaining content into any writer.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `read(path)` | Read the whole file into `Vec<u8>` | `read("hello.txt")` | `[104, 101, 108, 108, 111, ...]` |
| `read_string(path)` | Read the whole file as `String` (lossy) | `read_string("hello.txt")` | `"hello velox\n"` |
| `chunks(path, size)` | Stream the file in chunks of `size` bytes | `chunks("hello.txt", 4)` | iterates `Result<Vec<u8>>` |
| `chunks_range(path, off, len, size)` | Stream only the range `[off, off+len)` | `chunks_range(..., 0, 5, 2)` | `[[104, 101], [108, 108], [111]]` |
| `ChunkReader::new(path, size)` | Chunk reader constructor | `ChunkReader::new("x", 8)` | `ChunkReader` |
| `ChunkReader::range(...)` | Same as `chunks_range` | — | `ChunkReader<Take<...>>` |
| `chunk_size()` | Current chunk size | — | `4` |
| `skip_bytes(n)` | Skip `n` bytes from the read position | `cr.skip_bytes(6)` | `Ok(())` |
| `position()` | Current read position | — | `Ok(12)` |
| `copy_to(&mut w)` | Copy the remaining content into any `Write` | `cr.copy_to(&mut buf)` | `Ok(6)` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// ─── read — whole file as bytes ───
let bytes = velox::read("hello.txt")?;
println!("{:?}", bytes); // Output: [104, 101, 108, 108, 111, 32, 118, 101, 108, 111, 120, 10]

// ─── read_string — as String (lossy) ───
let s = velox::read_string("hello.txt")?;
println!("{:?}", s); // Output: "hello velox\n"

// ─── chunks — stream in 4-byte chunks ───
let mut total = 0usize;
for chunk in velox::chunks("hello.txt", 4)? {
    total += chunk?.len();
}
println!("{}", total); // Output: 12

// ─── chunks_range — only bytes 0..=4 ───
let range: Vec<Vec<u8>> = velox::chunks_range("hello.txt", 0, 5, 2)?
    .map(|c| c.unwrap())
    .collect();
println!("{:?}", range); // Output: [[104, 101], [108, 108], [111]]

// ─── skip_bytes + copy_to ───
let mut cr = velox::chunks("hello.txt", 2)?;
cr.skip_bytes(6)?;                 // skip "hello "
let mut rest = Vec::new();
cr.copy_to(&mut rest)?;
println!("{:?}", rest);            // Output: [118, 101, 108, 111, 120, 10]
println!("{:?}", cr.position());   // Output: Ok(12)
```

> Note: the file `hello.txt` contains `b"hello velox\n"` (12 bytes).

---

### 2. Writing Files

**What is it for?** Writing with three durability levels (`write` durable, `write_buffered` fast, `write_fast` fastest), `append` to extend, `ChunkWriter` for large writes with a fixed buffer, and `AtomicWriter` for all-or-nothing guarantees.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `write(path, data)` | Atomic write + fsync (safest) | `write("out", b"alpha")` | content `"alpha"` |
| `write_buffered(path, data)` | Atomic write without fsync (fast) | `write_buffered("out", b"beta")` | content `"beta"` |
| `write_fast(path, data)` | Direct write, no temp/fsync (fastest) | `write_fast("out", b"gamma")` | content `"gamma"` |
| `append(path, data)` | Append data to the end of the file | `append("out", b"+delta")` | content `"gamma+delta"` |
| `ChunkWriter::new(path, size)` | Chunked writer with an internal buffer | `ChunkWriter::new("c.bin", 4)` | `ChunkWriter` |
| `ChunkWriter::write(data)` | Write a piece of data | `w.write(b"012345")` | `Ok(())` |
| `ChunkWriter::flush()` | Flush the buffer to the temp file | `w.flush()` | `Ok(())` |
| `ChunkWriter::bytes_written()` | Total bytes written so far | — | `10` |
| `ChunkWriter::buffer_capacity()` | Buffer capacity per chunk | — | `4` |
| `ChunkWriter::finish()` | Flush + fsync + rename to target (durable) | `w.finish()` | `Ok(())` |
| `ChunkWriter::finish_buffered()` | Rename without fsync (fast) | `w.finish_buffered()` | `Ok(())` |
| `AtomicWriter::new(path)` | Atomic writer (temp + rename) | `AtomicWriter::new("a.bin")` | `AtomicWriter` |
| `AtomicWriter::new_buffered(path)` | Atomic writer without fsync | — | `AtomicWriter` |
| `AtomicWriter::with_durability(path, d)` | Choose `Durability::Durable`/`Buffered` | — | `AtomicWriter` |
| `AtomicWriter::write(data)` | Write a piece of data | `w.write(b"atomic")` | `Ok(())` |
| `AtomicWriter::commit()` | Rename temp → target | `w.commit()` | `Ok(())` |
| `AtomicWriter::abort()` | Delete temp without committing | `w.abort()` | `()` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// ─── write — atomic + fsync, parent dir auto-created ───
velox::write("sub/deep/out.txt", b"alpha")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "alpha"

// ─── write_buffered / write_fast — overwrite the content ───
velox::write_buffered("sub/deep/out.txt", b"beta")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "beta"
velox::write_fast("sub/deep/out.txt", b"gamma")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "gamma"

// ─── append — add to the end ───
velox::append("sub/deep/out.txt", b"+delta")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "gamma+delta"

// ─── ChunkWriter — write 10 bytes through a 4-byte buffer ───
let mut w = ChunkWriter::new("chunk.bin", 4)?;
w.write(b"012345")?;
w.write(b"6789")?;
println!("{}", w.bytes_written());   // Output: 10
println!("{}", w.buffer_capacity()); // Output: 4
w.flush()?;
w.finish()?;                         // durable: fsync + rename
println!("{:?}", velox::read_string("chunk.bin")?); // Output: "0123456789"

// ─── AtomicWriter — all-or-nothing guarantee ───
let mut a = AtomicWriter::new("atomic.bin")?;
a.write(b"atomic")?;
a.commit()?;                         // if you don't commit, Drop = cancel
println!("{:?}", velox::read_string("atomic.bin")?); // Output: "atomic"

// ─── AtomicWriter buffered — without fsync (faster) ───
let mut b = AtomicWriter::new_buffered("nobuff.bin")?;
b.write(b"fast")?;
b.commit()?;
println!("{:?}", velox::read_string("nobuff.bin")?); // Output: "fast"
```

> Note: `write`/`ChunkWriter::finish`/`AtomicWriter::commit` are **durable** — data is forced to disk with `sync_all` before the rename. If throughput matters more than power-loss durability, use the `*_buffered`/`write_buffered` variants.

---

### 3. Safe Paths

**What is it for?** Protecting the filesystem from dangerous filenames and path traversal — the first thing to guard against when processing user input.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `sanitize_name(name)` | Clean a name: replace `/\`→`_`, reject `..`, NUL, empty | `sanitize_name("a/b\\c")` | `"a_b_c"` |
| `is_traversal(path)` | Detect `..`, absolute paths, drive prefixes | `is_traversal("../x")` | `true` |
| `ensure_within(base, target)` | Ensure `target` is inside `base` (canonical) | — | `Ok(())` / `Err` |
| `join(base, name)` | Join `base` with a sanitized name | `join("data", "photo.jpg")` | `"data/photo.jpg"` |
| `pretty_path(path, style)` | Normalize path separators to one style | `pretty_path("a\\b/c", PathStyle::Unix)` | `"a/b/c"` |

**Complete code example (every method):**

```rust
use std::path::Path;
use velox::prelude::*;

// ─── sanitize_name — safe names stay intact ───
println!("{:?}", velox::sanitize_name("photo.jpg")?);          // Output: "photo.jpg"
println!("{:?}", velox::sanitize_name("a/b\\c")?);             // Output: "a_b_c"
println!("{:?}", velox::sanitize_name("  report 2026.txt ")?); // Output: "report 2026.txt"

// sanitize rejects traversal — returns Err
let e = velox::sanitize_name("../evil");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: file name '.._evil' escapes the directory")

// ─── is_traversal — detect dangerous paths ───
println!("{}", velox::is_traversal(Path::new("../x")));           // Output: true
println!("{}", velox::is_traversal(Path::new("folder/f.txt")));   // Output: false

// ─── join — base + safe name ───
println!("{:?}", velox::join("data", "photo.jpg")?); // Output: "data/photo.jpg"

let e = velox::join("data", "../../etc");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: file name '.._.._etc' escapes the directory")

// ─── ensure_within — target must really be inside base ───
std::fs::create_dir_all("in")?;
std::fs::write("in/f.txt", b"x")?;
std::fs::create_dir_all("out")?;
std::fs::write("out/f.txt", b"x")?;

println!("{:?}", velox::ensure_within("in", "in/f.txt").is_ok()); // Output: true
let e = velox::ensure_within("in", "out/f.txt");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: '...out/f.txt' is outside '...in'")
// (the absolute path in the message depends on the environment)

// ─── pretty_path — normalize path separators ───
println!("{:?}", velox::pretty_path("a\\b/c", PathStyle::Unix));            // Output: "a/b/c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::Windows));          // Output: "a\\b\\c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::UnixDouble));       // Output: "a//b//c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::JsonEscaped));      // Output: "a\\/b\\/c"
println!("{:?}", velox::pretty_path("a//b///c", PathStyle::Unix));          // Output: "a/b/c"
```

> On Windows, `join("data", "photo.jpg")` produces `"data\\photo.jpg"`.

---

### 4. Copy & Move

**What is it for?** Copying a single file, copying in parallel by splitting chunks across threads, copying hundreds of files at once with per-file error isolation, and moving files.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `copy(src, dst)` | Buffered 64KB streaming copy, auto-created parent dir | `copy("a", "b")` | `Ok(100000)` |
| `copy_parallel(src, dst)` | Parallel copy (auto thread count) | `copy_parallel("a", "b")` | `Ok(100000)` |
| `copy_parallel_with(src, dst, t)` | Parallel copy with explicit thread count | — | `Ok(n)` |
| `copy_batch(&[(src, dst)])` | Copy many files, errors collected instead of panicking | — | `BatchReport` |
| `copy_batch_with(&[(src, dst)], t)` | Batch copy with explicit thread count | — | `BatchReport` |
| `move_file(src, dst)` | Move a file (rename; copy+delete fallback) | `move_file("a", "b")` | `Ok(())` |
| `BatchReport::is_ok()` | `true` when no file failed | — | `false` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// ─── copy — copy one file ───
let n = velox::copy("src.bin", "dst.bin")?;
println!("{} bytes", n); // Output: 100000 bytes

// ─── copy_parallel — parallel copy (small files = serial path) ───
let n = velox::copy_parallel("src.bin", "dst2.bin")?;
println!("{} bytes", n); // Output: 100000 bytes

// ─── copy_batch — 2 succeeded, 1 failed (missing source) ───
velox::write("b1.txt", b"one")?;
velox::write("b2.txt", b"two")?;
let report = velox::copy_batch(&[
    ("b1.txt".into(), "b1_copy.txt".into()),
    ("b2.txt".into(), "b2_copy.txt".into()),
    ("missing.bin".into(), "nope.bin".into()),
])?;
println!("total={} ok={} failed={}", report.total, report.succeeded, report.failed.len());
// Output: total=3 ok=2 failed=1
println!("{}", report.is_ok()); // Output: false

// ─── move_file — move (rename) ───
velox::move_file("b1.txt", "b1_moved.txt")?;
println!("src_exists={} dst_exists={}", velox::exists("b1.txt"), velox::exists("b1_moved.txt"));
// Output: src_exists=false dst_exists=true
```

---

### 5. File Information

**What is it for?** Checking existence, kind, and size of files, and removing them.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `exists(path)` | Does the path exist (file/dir)? | `exists("hello.txt")` | `true` |
| `is_file(path)` | Is this a file (not a directory)? | `is_file("hello.txt")` | `true` |
| `is_dir(path)` | Is this a directory? | `is_dir("hello.txt")` | `false` |
| `size(path)` | File size in bytes | `size("hello.txt")` | `12` |
| `remove(path)` | Remove a file or directory recursively | `remove("x")` | `Ok(())` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// file "hello.txt" contains "hello velox\n" (12 bytes)
println!("{}", velox::exists("hello.txt")); // Output: true
println!("{}", velox::is_file("hello.txt")); // Output: true
println!("{}", velox::is_dir("hello.txt"));  // Output: false
println!("{}", velox::size("hello.txt")?);   // Output: 12

velox::remove("hello.txt")?;
println!("{}", velox::exists("hello.txt")); // Output: false
```

---

### 6. Lock-Free Handle (SharedFile)

**What is it for?** A file handle that can be opened independently without a global lock. Ideal for reading large files in parallel from many threads (each thread owns its own handle).

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `SharedFile::open(path, mode)` | Open a file with a share mode | `SharedFile::open("f", ShareMode::Read)` | `SharedFile` |
| `open(path, mode)` | Crate-level free alias | — | `SharedFile` |
| `ShareMode::Read` | Open read-only | — | — |
| `ShareMode::Write` | Open write-only | — | — |
| `ShareMode::ReadWrite` | Open read + write | — | — |
| `read_at(buf, offset)` | Read into `buf` from `offset` | — | `Ok(4)` |
| `read_to_end()` | Read the whole content | — | `Ok(bytes)` |
| `len()` | File size | — | `Ok(12)` |
| `is_empty()` | Is the file empty? | — | `Ok(false)` |
| `as_file()` | Access the underlying `&File` | — | `&File` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// file "hello.txt" contains "hello velox\n"
let mut sf = SharedFile::open("hello.txt", ShareMode::Read)?;

let mut buf = [0u8; 4];
let n = sf.read_at(&mut buf, 0)?;
println!("{:?} (n={})", &buf[..n], n); // Output: [104, 101, 108, 108] (n=4)

println!("{:?}", sf.read_to_end()?); // Output: [111, 32, 118, 101, 108, 111, 120, 10]
println!("{}", sf.len()?);           // Output: 12
```

---

### 7. Memory-Mapped (MappedFile)

**What is it for?** Mapping a file into memory so it can be accessed like `&[u8]` — no per-byte read syscalls, very fast for repeated reads of large files. (Feature `mmap`, enabled by default.)

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `map(path)` | Map a file into memory (read-only) | `map("hello.txt")` | `MappedFile` |
| `MappedFile::open(path)` | Map constructor | — | `MappedFile` |
| `as_bytes()` | Whole content as `&[u8]` | — | `&[u8]` |
| `len()` | File length in bytes | — | `12` |
| `is_empty()` | Is it empty? | — | `false` |
| `read_at(off, len)` | Slice `&[u8]` starting at `off` | — | `Some(&[..])` |
| `chunks(size)` | Iterator of `&[u8]` slices | — | iterator |

**Complete code example (every method):**

```rust
use velox::prelude::*;

let mapped = velox::map("hello.txt")?; // content: "hello velox\n"

println!("{}", mapped.len());                         // Output: 12
println!("{}", mapped.is_empty());                    // Output: false
println!("{:?}", mapped.as_bytes());                  // Output: [104, 101, 108, 108, 111, 32, 118, 101, 108, 111, 120, 10]
println!("{:?}", mapped.read_at(0, 5));               // Output: Some([104, 101, 108, 108, 111])

let mut total = 0usize;
for c in mapped.chunks(3) {
    total += c.len();
}
println!("{}", total); // Output: 12
```

---

### 8. File Type Detection

**What is it for?** Guessing the file type from magic bytes (not from the extension), with categories (`is_image`, `is_document`, etc.) and extension validation against the detected type.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `detect(&[u8])` | Detect from the first bytes | `detect(b"\x89PNG...")` | `DetectedType` |
| `detect_file(path)` | Detect from the file content on disk | `detect_file("photo.png")` | `DetectedType` |
| `validate_extension(name, &dt)` | Match the extension vs detected type | — | `Option<FileValidationError>` |
| `DetectedType.mime` | MIME type | — | `"image/png"` |
| `DetectedType.ext` | Detected extension | — | `"png"` |
| `DetectedType.description` | Type description | — | `"Microsoft Office Document"` |
| `is_image()` / `is_video()` / `is_audio()` / `is_document()` | Media categories | — | `bool` |
| `is_archive()` / `is_font()` / `is_database()` / `is_certificate()` | Other categories | — | `bool` |
| `is_dangerous()` | Active executables (exe/dll/sh, etc.) | — | `bool` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// ─── detect — from magic bytes ───
let png = detect(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");
println!("ext={} mime={} image={}", png.ext, png.mime, png.is_image());
// Output: ext=png mime=image/png image=true

let pdf = detect(b"%PDF-1.4\n...");
println!("ext={} doc={}", pdf.ext, pdf.is_document()); // Output: ext=pdf doc=true

let jpg = detect(b"\xFF\xD8\xFF\xE0\x00\x10JFIF");
println!("ext={} image={}", jpg.ext, jpg.is_image());  // Output: ext=jpg image=true

let gif = detect(b"GIF89a\x01\x00\x01\x00");
println!("ext={} image={}", gif.ext, gif.is_image());  // Output: ext=gif image=true

let zip = detect(b"PK\x03\x04\x00\x00\x00\x00\x00");
println!("ext={} archive={}", zip.ext, zip.is_archive()); // Output: ext=zip archive=true

let exe = detect(b"MZ\x90\x00\x03\x00\x00\x00");
println!("ext={} dangerous={}", exe.ext, exe.is_dangerous()); // Output: ext=exe dangerous=true

let wav = detect(b"RIFF\x24\x00\x00\x00WAVEfmt ");
println!("ext={} audio={}", wav.ext, wav.is_audio()); // Output: ext=wav audio=true

// ─── Office document detection (zip containing "word/") ───
let docx = detect(b"PK\x03\x04\x14\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00word/document.xml");
println!("ext={} desc={}", docx.ext, docx.description);
// Output: ext=docx desc=Microsoft Office Document

let empty = detect(b"");
println!("ext={:?} desc={}", empty.ext, empty.description); // Output: ext="" desc=Empty File

// ─── detect_file — from a file on disk ───
velox::write("photo.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR")?;
let dt = detect_file("photo.png")?;
println!("ext={} mime={}", dt.ext, dt.mime); // Output: ext=png mime=image/png

// ─── validate_extension — matching vs mismatching extension ───
println!("{:?}", validate_extension("photo.png", &dt).map(|e| e.message));
// Output: None
println!("{:?}", validate_extension("photo.jpg", &dt).map(|e| e.message));
// Output: Some("Extension 'jpg' does not match detected type 'png'")
```

---

### 9. Binary & Text

**What is it for?** Deciding whether data is text or binary, plus encoding helpers (hex, base64) and reading/writing endian primitives (LE/BE) directly from slices.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `is_text(&[u8])` | Are all bytes valid text? | `is_text(b"hello")` | `true` |
| `is_binary(&[u8])` | Are there non-text bytes? | `is_binary(&[0x00, 0xFF])` | `true` |
| `encode_hex(&[u8])` | Encode to lowercase hex | `encode_hex(b"\xde\xad")` | `"dead"` |
| `encode_hex_upper(&[u8])` | Encode to uppercase hex | `encode_hex_upper(...)` | `"DEAD"` |
| `decode_hex(&str)` | Decode hex to bytes | `decode_hex("DEADBEEF")` | `[222, 173, 190, 239]` |
| `encode_base64(&[u8])` | Encode to base64 | `encode_base64(b"hello")` | `"aGVsbG8="` |
| `decode_base64(&str)` | Decode base64 to bytes | `decode_base64("aGVsbG8=")` | `[104, 101, 108, 108, 111]` |

Endian helpers live in the `velox::binary` module (not in the prelude): `read_u16_le/u32_le/u64_le/i16_le/...`, `_be` variants, and `write_u16_le/...` which write into a buffer and return `Option<usize>`.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `read_u32_le(&[u8])` | Read `u32` little-endian | `read_u32_le(&[0x04,0x03,0x02,0x01])` | `Some(16909060)` |
| `read_u16_be(&[u8])` | Read `u16` big-endian | `read_u16_be(&[0x01,0x02])` | `Some(258)` |
| `write_u16_be(&mut [u8], v)` | Write `u16` big-endian | `write_u16_be(&mut buf, 0x0102)` | `Some(2)` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// ─── text vs binary ───
println!("{}", is_text(b"hello world")); // Output: true
println!("{}", is_text(b""));            // Output: false
println!("{}", is_binary(&[0x00, 0xFF, 0x01])); // Output: true

// ─── hex ───
println!("{}", encode_hex(b"\xde\xad\xbe\xef"));        // Output: deadbeef
println!("{}", encode_hex_upper(b"\xde\xad\xbe\xef"));  // Output: DEADBEEF
println!("{:?}", decode_hex("DEADBEEF")?);              // Output: [222, 173, 190, 239]

// ─── base64 ───
println!("{}", encode_base64(b"hello"));      // Output: aGVsbG8=
println!("{:?}", decode_base64("aGVsbG8=")?); // Output: [104, 101, 108, 108, 111]

// ─── endian (module velox::binary) ───
println!("{:?}", velox::binary::read_u32_le(&[0x04, 0x03, 0x02, 0x01])); // Output: Some(16909060)
println!("{:?}", velox::binary::read_u16_be(&[0x01, 0x02]));             // Output: Some(258)

let mut buf = [0u8; 2];
let n = velox::binary::write_u16_be(&mut buf, 0x0102);
println!("n={:?} buf={:?}", n, buf); // Output: n=Some(2) buf=[1, 2]
```

> `16909060` = `0x01020304`, `258` = `0x0102`.

---

### 10. Error Handling

**What is it for?** Every API returns `VeloxResult<T>` with an explicit `VeloxError` enum (11 variants, `#[non_exhaustive]`). Raw I/O errors are converted into meaningful variants.

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `VeloxResult<T>` | Alias `Result<T, VeloxError>` | — | — |
| `VeloxError::NotFound(path)` | File/directory not found | `read("missing.txt")` | `Err(NotFound)` |
| `VeloxError::InvalidPath(msg)` | Invalid path name | `sanitize_name("")` | `Err(InvalidPath)` |
| `VeloxError::Traversal(msg)` | Path escapes the base | `sanitize_name("../evil")` | `Err(Traversal)` |
| `VeloxError::Io(io::Error)` | Raw I/O error | — | — |
| `VeloxError::...` | Other variants (unsupported, decode, etc.) | — | — |
| `Display` | Human-readable error message | — | `"not found: missing.txt"` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

let err = velox::read("missing.txt").unwrap_err();

// NotFound variant → distinguishable from other errors
println!("{}", matches!(err, VeloxError::NotFound(_))); // Output: true

// Display shows the path context
println!("{}", err); // Output: not found: missing.txt
```

A full `match` pattern for handling errors:

```rust
use velox::prelude::*;

fn load(path: &str) -> Result<Vec<u8>, String> {
    match velox::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(VeloxError::NotFound(_)) => Err("file not found".into()),
        Err(VeloxError::Io(e)) => Err(format!("I/O error: {e}")),
        Err(e) => Err(format!("other error: {e}")),
    }
}
```

---

### 11. Async I/O (AsyncFile & IoQueue)

**What is it for?** Async file operations on top of `tokio::fs` for high-pressure applications. `AsyncFile` is a per-file handle with positional operations (`read_at`/`write_at`) that never block the runtime. `IoQueue` limits I/O concurrency via a semaphore — automatic backpressure so the system never overloads. (Feature `async`, enabled by default.)

| Method | Description | Example | Output |
|--------|-------------|---------|--------|
| `AsyncFile::create(path)` | Create/truncate file (auto parent dir) | `AsyncFile::create("f").await` | `AsyncFile` |
| `AsyncFile::open(path)` | Open existing file (read) | — | `AsyncFile` |
| `AsyncFile::open_rw(path)` | Open existing file (read+write) | — | `AsyncFile` |
| `write_all_at(buf, off)` | Write all of `buf` from `off` | `af.write_all_at(b"0123456789", 0)` | `Ok(())` |
| `write_at(buf, off)` | Write (possibly partial) from `off` | — | `Ok(n)` |
| `read_at(buf, off)` | Read into `buf` from `off` | — | `Ok(4)` |
| `read_to_end()` | Read everything (from 0) | — | `Ok(bytes)` |
| `len()` / `is_empty()` | Size / empty | — | `Ok(10)` / `Ok(false)` |
| `sync_all()` | Force durable to disk | — | `Ok(())` |
| `set_len(n)` | Resize the file | — | `Ok(())` |
| `IoQueue::new(max)` | Queue with a concurrency limit | `IoQueue::new(4)` | `IoQueue` |
| `q.write(path, data)` | New write + fsync (durable) | `q.write("f", b"hello").await` | `Ok(())` |
| `q.write_buffered(path, data)` | New write without fsync | — | `Ok(())` |
| `q.append(path, data)` | Append to the end (create if needed) | — | `Ok(())` |
| `q.write_at(path, off, data)` | Write at an offset (file must exist) | `q.write_at("f", 2, b"XY")` | `Ok(())` |
| `q.read_at(path, off, len)` | Read `len` bytes from `off` | — | `Ok(bytes)` |
| `q.read_to_end(path)` | Read everything | — | `Ok(bytes)` |
| `q.len(path)` | File size | — | `Ok(10)` |
| `q.remove(path)` | Remove file / directory recursively | — | `Ok(())` |

**Complete code example (every method):**

```rust
use velox::prelude::*;

// The function must run inside a tokio runtime (e.g. #[tokio::main]).
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ─── AsyncFile — create (write-only) then reopen for reading ───
    let ap = "async.txt";
    let mut af = AsyncFile::create(ap).await?;
    af.write_all_at(b"0123456789", 0).await?;
    drop(af); // a create handle is write-only

    let mut af = AsyncFile::open(ap).await?;
    let mut abuf = [0u8; 4];
    let n = af.read_at(&mut abuf, 5).await?;
    println!("{:?} (n={})", &abuf[..n], n); // Output: [53, 54, 55, 56] (n=4)
    println!("{:?}", af.read_to_end().await?); // Output: [48, 49, 50, 51, 52, 53, 54, 55, 56, 57]
    println!("{}", af.len().await?);           // Output: 10

    // ─── IoQueue — operations through a bounded-concurrency queue ───
    let qp = "queue.txt";
    let q = IoQueue::new(4);
    q.write(qp, b"hello").await?;
    println!("{:?}", q.read_to_end(qp).await?); // Output: [104, 101, 108, 108, 111]
    println!("{}", q.len(qp).await?);           // Output: 5

    q.write_at(qp, 2, b"XY").await?;           // "hello" → "heXYo"
    println!("{:?}", q.read_at(qp, 0, 5).await?); // Output: [104, 101, 88, 89, 111]

    Ok(())
}
```

> Note: an `AsyncFile` opened via `create`/`open` is read-only/write-only depending on its open mode. To write and then read the same file, close the write handle first (`drop`) then reopen with `open` — the same pattern used across the whole test suite.

---

## Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `mmap` | ✅ | Enables `MappedFile` + `map()`. The `memmap2` dependency is only pulled in here. |
| `async` | ✅ | Enables `AsyncFile`, `IoQueue`, and the `velox::aio` module. Pulls in `tokio` (fs/io-util/sync/macros). |

Disable everything:

```toml
velox = { path = "library/velox", default-features = false }
```

When `mmap`/`async` are off, the related types are not exported (cfg-gated). The `prelude` adapts too — it only exposes `map`/`MappedFile` when `mmap` is on, and `aio`/`AsyncFile`/`IoQueue` when `async` is on.

---

## Tips & Tricks

1. **Make atomic writes your default.** Use `velox::write` for important files — if the process crashes, the old file stays intact because the write goes to a temp file then renames.
2. **`write_fast` is only for expendable data.** If the app crashes before the file is flushed to disk, content can be lost; don't use it for transactional data.
3. **Never trust user-provided filenames.** Always run them through `velox::sanitize_name` (or `velox::join`, which sanitizes automatically) before storing uploads, so `../../etc` cannot write outside the folder.
4. **Check content, not extensions.** Use `detect_file` + `validate_extension` for file uploads — a user can name an executable `.png`.
5. **Big files: stream, don't `read`.** For files in the hundreds of MB, use `chunks`/`chunks_range` (low memory) or `copy_parallel` to leverage multiple cores.
6. **Repeated reads: memory-map.** If a file is used many times, `velox::map` gives `&[u8]` access with no read syscalls.
7. **High concurrency: `IoQueue`.** Bound async I/O with a semaphore so the worker queue never grows unbounded.
8. **Batch copy: error isolation.** `copy_batch` never panics even if some files fail — check `report.failed` afterwards.
9. **Real benchmarks** live in `examples/bench_chunks.rs` (sync streaming/writer) and `examples/bench_async.rs` (async queue).

---

## Quick Reference

### Read
`read` · `read_string` · `chunks` · `chunks_range` · `ChunkReader::{new, range, chunk_size, skip_bytes, position, copy_to}`

### Write
`write` · `write_buffered` · `write_fast` · `append` · `ChunkWriter::{new, write, flush, bytes_written, buffer_capacity, finish, finish_buffered}` · `AtomicWriter::{new, new_buffered, with_durability, write, commit, abort}` · `Durability::{Durable, Buffered}`

### Path
`sanitize_name` · `is_traversal` · `ensure_within` · `join` · `pretty_path` · `PathStyle::{Unix, Windows, UnixDouble, WindowsDouble, JsonEscaped, JsonWindows}`

### Copy & Move
`copy` · `copy_parallel` · `copy_parallel_with` · `copy_batch` · `copy_batch_with` · `move_file` · `BatchReport`

### Info
`exists` · `is_file` · `is_dir` · `size` · `remove`

### Lock-Free
`SharedFile::{open, read_at, read_to_end, len, is_empty, as_file}` · `ShareMode::{Read, Write, ReadWrite}`

### Memory-Mapped
`map` · `MappedFile::{open, as_bytes, len, is_empty, read_at, chunks}`

### Detection
`detect` · `detect_file` · `validate_extension` · `DetectedType` · `FileValidationError`

### Binary
`is_text` · `is_binary` · `encode_hex` · `encode_hex_upper` · `decode_hex` · `encode_base64` · `decode_base64` · `velox::binary::{read/write u16/u32/u64/i16/i32/i64/f32/f64 le/be}`

### Error
`VeloxResult` · `VeloxError::{NotFound, InvalidPath, Traversal, Io, ...}`

### Async
`AsyncFile::{create, open, open_rw, read_at, write_at, write_all_at, read_to_end, len, is_empty, sync_all, set_len}` · `IoQueue::{new, read_at, read_to_end, write, write_buffered, write_at, append, len, remove}`

---

All outputs in this document are verified from `examples/api_output.txt`, produced by `cargo run -p velox --example api_demo`.
