# Velox — Panduan Lengkap

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 119 lulus (118 unit + 1 doctest) | **Methods:** ~130+

**Velox** adalah pustaka file I/O untuk Rust yang **aman-by-default**: operasi tulis bersifat atomik (temp + rename), path dicegat dari traversal, ekstensi file divalidasi terhadap isi sebenarnya, dan semua API dikembalikan dalam bentuk `VeloxResult` yang eksplisit. Velox menangani kebutuhan umum — baca, tulis, copy, move, deteksi tipe, binary/teks, memory-map, hingga I/O async — dengan satu import. Semua contoh dan output di bawah ini diverifikasi dari menjalankan kode asli (lihat `examples/api_output.txt`).

---

## Daftar Isi

- [Untuk Pemula: Apa Itu Velox?](#untuk-pemula-apa-itu-velox)
- [Instalasi](#instalasi)
- [Cara Pakai Dasar](#cara-pakai-dasar)
- [Kategori API (Lengkap dengan Contoh)](#kategori-api-lengkap-dengan-contoh)
  - [1. Membaca File](#1-membaca-file)
  - [2. Menulis File](#2-menulis-file)
  - [3. Path Aman](#3-path-aman)
  - [4. Copy & Move](#4-copy--move)
  - [5. Informasi File](#5-informasi-file)
  - [6. Lock-Free Handle (SharedFile)](#6-lock-free-handle-sharedfile)
  - [7. Memory-Mapped (MappedFile)](#7-memory-mapped-mappedfile)
  - [8. Deteksi Tipe File](#8-deteksi-tipe-file)
  - [9. Binary & Teks](#9-binary--teks)
  - [10. Error Handling](#10-error-handling)
  - [11. Async I/O (AsyncFile & IoQueue)](#11-async-io-asyncfile--ioqueue)
- [Feature Flags](#feature-flags)
- [Tips & Trik](#tips--trik)
- [Referensi Cepat](#referensi-cepat)

---

## Untuk Pemula: Apa Itu Velox?

Bayangkan Anda ingin **menyimpan data ke file** dengan aman:

1. Tulis data → kalau tiba-tiba crash di tengah jalan, file lama jangan sampai rusak.
2. Saat memproses nama file dari user, jangan sampai `../../etc/passwd` bisa "kabur" keluar folder.
3. Saat menerima upload, cek dulu: benarkah ini file PNG, bukan ekstensi yang dipalsukan?

**Tanpa Velox** (harus urus banyak hal manual):

```rust
use std::fs;
use std::io::Write;

// Tulis atomik: buat temp, tulis, rename.
let tmp = ".data.txt.velox-tmp";
let mut f = fs::File::create(tmp)?;
f.write_all(b"halo dunia")?;
f.sync_all()?;
fs::rename(tmp, "data.txt")?;
```

**Dengan Velox** (satu panggilan, aman):

```rust
use velox::prelude::*;

velox::write("data.txt", b"halo dunia")?; // temp + rename + auto-create folder
```

Velox membuat operasi file Anda **lebih pendek**, **lebih aman**, dan **tidak rentan terhadap path traversal**. Selain tulis atomik, Velox juga menyediakan streaming chunk, copy paralel, deteksi tipe dari magic bytes, helper binary (hex/base64/endian), memory-map, hingga antrian I/O async.

---

## Instalasi

Di `Cargo.toml`:

```toml
[dependencies]
velox = { path = "library/velox" }
```

Fitur default adalah `mmap` + `async`. Kalau hanya butuh inti sinkron:

```toml
velox = { path = "library/velox", default-features = false }
```

---

## Cara Pakai Dasar

### 1. Import semua API umum

```rust
use velox::prelude::*;
```

Prelude mencakup fungsi baca/tulis/copy/move, `detect`, `validate_extension`, helper binary (`encode_hex`, `decode_base64`, dst.), `sanitize_name`, `ensure_within`, `join`, tipe `AtomicWriter`, `ChunkReader`, `ChunkWriter`, `BatchReport`, `DetectedType`, `FileValidationError`, `SharedFile`, `ShareMode`, `Durability`, dan `VeloxError`/`VeloxResult`. Modul `binary` (helper endian) dan `path` dipanggil lewat path penuh (`velox::binary::read_u32_le`, `velox::path::sanitize_name`).

### 2. Tulis & baca roundtrip pertama

```rust
use velox::prelude::*;

let path = "catatan.txt";
velox::write(path, b"halo dunia")?;          // atomik + auto-create folder
let isi = velox::read_string(path)?;         // "halo dunia"
println!("{isi}");                           // Output: halo dunia
```

### 3. Selalu tangani error

Semua API mengembalikan `VeloxResult<T>` (`Result<T, VeloxError>`). Gunakan `?` di fungsi yang mengembalikan `Result`, atau `match` kalau perlu membedakan varian (lihat [Error Handling](#10-error-handling)).

---

## Kategori API (Lengkap dengan Contoh)

### 1. Membaca File

**Apa gunanya?** Membaca seluruh isi, streaming per-chunk dengan memori rendah, membaca rentang byte tertentu, melompati byte, hingga menyalin isi ke writer apa pun.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `read(path)` | Baca seluruh isi file menjadi `Vec<u8>` | `read("hello.txt")` | `[104, 101, 108, 108, 111, ...]` |
| `read_string(path)` | Baca seluruh isi sebagai `String` (lossy) | `read_string("hello.txt")` | `"hello velox\n"` |
| `chunks(path, size)` | Streaming file per-chunk ukuran `size` byte | `chunks("hello.txt", 4)` | iterasi `Result<Vec<u8>>` |
| `chunks_range(path, off, len, size)` | Streaming hanya rentang `[off, off+len)` | `chunks_range(..., 0, 5, 2)` | `[[104, 101], [108, 108], [111]]` |
| `ChunkReader::new(path, size)` | Constructor reader chunk | `ChunkReader::new("x", 8)` | `ChunkReader` |
| `ChunkReader::range(...)` | Sama seperti `chunks_range` | — | `ChunkReader<Take<...>>` |
| `chunk_size()` | Ukuran chunk saat ini | — | `4` |
| `skip_bytes(n)` | Lompati `n` byte dari posisi baca | `cr.skip_bytes(6)` | `Ok(())` |
| `position()` | Posisi baca saat ini | — | `Ok(12)` |
| `copy_to(&mut w)` | Salin sisa isi ke `Write` apa pun | `cr.copy_to(&mut buf)` | `Ok(6)` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// ─── read — baca seluruh isi sebagai bytes ───
let bytes = velox::read("hello.txt")?;
println!("{:?}", bytes); // Output: [104, 101, 108, 108, 111, 32, 118, 101, 108, 111, 120, 10]

// ─── read_string — baca sebagai String (lossy) ───
let s = velox::read_string("hello.txt")?;
println!("{:?}", s); // Output: "hello velox\n"

// ─── chunks — streaming per-chunk 4 byte ───
let mut total = 0usize;
for chunk in velox::chunks("hello.txt", 4)? {
    total += chunk?.len();
}
println!("{}", total); // Output: 12

// ─── chunks_range — hanya byte 0..=4 ───
let range: Vec<Vec<u8>> = velox::chunks_range("hello.txt", 0, 5, 2)?
    .map(|c| c.unwrap())
    .collect();
println!("{:?}", range); // Output: [[104, 101], [108, 108], [111]]

// ─── skip_bytes + copy_to ───
let mut cr = velox::chunks("hello.txt", 2)?;
cr.skip_bytes(6)?;                 // lewati "hello "
let mut sisa = Vec::new();
cr.copy_to(&mut sisa)?;
println!("{:?}", sisa);            // Output: [118, 101, 108, 111, 120, 10]
println!("{:?}", cr.position());   // Output: Ok(12)
```

> Catatan: file `hello.txt` berisi `b"hello velox\n"` (12 byte).

---

### 2. Menulis File

**Apa gunanya?** Menulis dengan tiga tingkat ketahanan (`write` durable, `write_buffered` cepat, `write_fast` paling cepat), `append` untuk menambah, `ChunkWriter` untuk menulis berpotongan besar dengan buffer tetap, dan `AtomicWriter` untuk jaminan "all-or-nothing".

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `write(path, data)` | Tulis atomik + fsync (paling aman) | `write("out", b"alpha")` | isi `"alpha"` |
| `write_buffered(path, data)` | Tulis atomik tanpa fsync (cepat) | `write_buffered("out", b"beta")` | isi `"beta"` |
| `write_fast(path, data)` | Tulis langsung tanpa temp/fsync (paling cepat) | `write_fast("out", b"gamma")` | isi `"gamma"` |
| `append(path, data)` | Tambahkan data ke akhir file | `append("out", b"+delta")` | isi `"gamma+delta"` |
| `ChunkWriter::new(path, size)` | Writer ber-chunk dengan buffer internal | `ChunkWriter::new("c.bin", 4)` | `ChunkWriter` |
| `ChunkWriter::write(data)` | Tulis potongan data | `w.write(b"012345")` | `Ok(())` |
| `ChunkWriter::flush()` | Flush buffer ke file temp | `w.flush()` | `Ok(())` |
| `ChunkWriter::bytes_written()` | Total byte yang ditulis | — | `10` |
| `ChunkWriter::buffer_capacity()` | Kapasitas buffer per chunk | — | `4` |
| `ChunkWriter::finish()` | Flush + fsync + rename ke target (durable) | `w.finish()` | `Ok(())` |
| `ChunkWriter::finish_buffered()` | Rename tanpa fsync (cepat) | `w.finish_buffered()` | `Ok(())` |
| `AtomicWriter::new(path)` | Writer atomik (temp + rename) | `AtomicWriter::new("a.bin")` | `AtomicWriter` |
| `AtomicWriter::new_buffered(path)` | Writer atomik tanpa fsync | — | `AtomicWriter` |
| `AtomicWriter::with_durability(path, d)` | Pilih `Durability::Durable`/`Buffered` | — | `AtomicWriter` |
| `AtomicWriter::write(data)` | Tulis potongan data | `w.write(b"atomic")` | `Ok(())` |
| `AtomicWriter::commit()` | Rename temp → target | `w.commit()` | `Ok(())` |
| `AtomicWriter::abort()` | Hapus temp tanpa commit | `w.abort()` | `()` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// ─── write — atomik + fsync, folder otomatis dibuat ───
velox::write("sub/deep/out.txt", b"alpha")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "alpha"

// ─── write_buffered / write_fast — menimpa isi ───
velox::write_buffered("sub/deep/out.txt", b"beta")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "beta"
velox::write_fast("sub/deep/out.txt", b"gamma")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "gamma"

// ─── append — tambah ke akhir ───
velox::append("sub/deep/out.txt", b"+delta")?;
println!("{:?}", velox::read_string("sub/deep/out.txt")?); // Output: "gamma+delta"

// ─── ChunkWriter — tulis 10 byte lewat buffer 4 byte ───
let mut w = ChunkWriter::new("chunk.bin", 4)?;
w.write(b"012345")?;
w.write(b"6789")?;
println!("{}", w.bytes_written());   // Output: 10
println!("{}", w.buffer_capacity()); // Output: 4
w.flush()?;
w.finish()?;                         // durable: fsync + rename
println!("{:?}", velox::read_string("chunk.bin")?); // Output: "0123456789"

// ─── AtomicWriter — jaminan all-or-nothing ───
let mut a = AtomicWriter::new("atomic.bin")?;
a.write(b"atomic")?;
a.commit()?;                         // kalau tidak commit, Drop = batalkan
println!("{:?}", velox::read_string("atomic.bin")?); // Output: "atomic"

// ─── AtomicWriter buffered — tanpa fsync (lebih cepat) ───
let mut b = AtomicWriter::new_buffered("nobuff.bin")?;
b.write(b"fast")?;
b.commit()?;
println!("{:?}", velox::read_string("nobuff.bin")?); // Output: "fast"
```

> Catatan: `write`/`ChunkWriter::finish`/`AtomicWriter::commit` bersifat **durable** — data dipaksa `sync_all` ke disk sebelum rename. Kalau performa lebih penting daripada ketahanan terhadap mati listrik, gunakan varian `*_buffered`/`write_buffered`.

---

### 3. Path Aman

**Apa gunanya?** Melindungi sistem file dari nama file berbahaya dan path traversal — hal pertama yang harus dicegah saat memproses input dari user.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `sanitize_name(name)` | Bersihkan nama: ganti `/\`→`_`, tolak `..`, NUL, kosong | `sanitize_name("a/b\\c")` | `"a_b_c"` |
| `is_traversal(path)` | Deteksi `..`, absolut, drive prefix | `is_traversal("../x")` | `true` |
| `ensure_within(base, target)` | Pastikan `target` di dalam `base` (canonical) | — | `Ok(())` / `Err` |
| `join(base, name)` | Gabung `base` + nama yang sudah di-sanitasi | `join("data", "photo.jpg")` | `"data/photo.jpg"` |
| `pretty_path(path, style)` | Seragamkan separator path sesuai gaya | `pretty_path("a\\b/c", PathStyle::Unix)` | `"a/b/c"` |

**Contoh kode lengkap (setiap method):**

```rust
use std::path::Path;
use velox::prelude::*;

// ─── sanitize_name — nama aman tetap utuh ───
println!("{:?}", velox::sanitize_name("photo.jpg")?);          // Output: "photo.jpg"
println!("{:?}", velox::sanitize_name("a/b\\c")?);             // Output: "a_b_c"
println!("{:?}", velox::sanitize_name("  report 2026.txt ")?); // Output: "report 2026.txt"

// sanitize menolak traversal — kembalikan Err
let e = velox::sanitize_name("../evil");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: file name '.._evil' escapes the directory")

// ─── is_traversal — deteksi path berbahaya ───
println!("{}", velox::is_traversal(Path::new("../x")));           // Output: true
println!("{}", velox::is_traversal(Path::new("folder/f.txt")));   // Output: false

// ─── join — gabung base + nama aman ───
println!("{:?}", velox::join("data", "photo.jpg")?); // Output: "data/photo.jpg"

let e = velox::join("data", "../../etc");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: file name '.._.._etc' escapes the directory")

// ─── ensure_within — target harus benar-benar di dalam base ───
std::fs::create_dir_all("in")?;
std::fs::write("in/f.txt", b"x")?;
std::fs::create_dir_all("out")?;
std::fs::write("out/f.txt", b"x")?;

println!("{:?}", velox::ensure_within("in", "in/f.txt").is_ok()); // Output: true
let e = velox::ensure_within("in", "out/f.txt");
println!("{:?}", e.map_err(|e| e.to_string()));
// Output: Err("path traversal detected: '...out/f.txt' is outside '...in'")
// (path absolut pada pesan bergantung pada environment)

// ─── pretty_path — seragamkan separator path ───
println!("{:?}", velox::pretty_path("a\\b/c", PathStyle::Unix));            // Output: "a/b/c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::Windows));          // Output: "a\\b\\c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::UnixDouble));       // Output: "a//b//c"
println!("{:?}", velox::pretty_path("a/b/c", PathStyle::JsonEscaped));      // Output: "a\\/b\\/c"
println!("{:?}", velox::pretty_path("a//b///c", PathStyle::Unix));          // Output: "a/b/c"
```

> Pada Windows, `join("data", "photo.jpg")` menghasilkan `"data\\photo.jpg"`.

---

### 4. Copy & Move

**Apa gunanya?** Menyalin satu file, menyalin paralel dengan pembagian chunk ke banyak thread, menyalin ratusan file sekaligus dengan isolasi error per-file, dan memindahkan file.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `copy(src, dst)` | Copy buffered stream 64KB, folder dibuat otomatis | `copy("a", "b")` | `Ok(100000)` |
| `copy_parallel(src, dst)` | Copy paralel (auto-thread sesuai core) | `copy_parallel("a", "b")` | `Ok(100000)` |
| `copy_parallel_with(src, dst, t)` | Copy paralel dengan jumlah thread eksplisit | — | `Ok(n)` |
| `copy_batch(&[(src, dst)])` | Copy banyak file, error dikumpulkan bukan panic | — | `BatchReport` |
| `copy_batch_with(&[(src, dst)], t)` | Copy batch dengan jumlah thread eksplisit | — | `BatchReport` |
| `move_file(src, dst)` | Pindahkan file (rename; fallback copy+delete) | `move_file("a", "b")` | `Ok(())` |
| `BatchReport::is_ok()` | `true` bila tidak ada file yang gagal | — | `false` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// ─── copy — salin satu file ───
let n = velox::copy("src.bin", "dst.bin")?;
println!("{} bytes", n); // Output: 100000 bytes

// ─── copy_parallel — salin paralel (file kecil = jalur serial) ───
let n = velox::copy_parallel("src.bin", "dst2.bin")?;
println!("{} bytes", n); // Output: 100000 bytes

// ─── copy_batch — 2 sukses, 1 gagal (sumber tidak ada) ───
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

// ─── move_file — pindahkan (rename) ───
velox::move_file("b1.txt", "b1_moved.txt")?;
println!("src_exists={} dst_exists={}", velox::exists("b1.txt"), velox::exists("b1_moved.txt"));
// Output: src_exists=false dst_exists=true
```

---

### 5. Informasi File

**Apa gunanya?** Mengecek keberadaan, jenis, dan ukuran file, serta menghapusnya.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `exists(path)` | Apakah path ada (file/folder)? | `exists("hello.txt")` | `true` |
| `is_file(path)` | Apakah ini file (bukan folder)? | `is_file("hello.txt")` | `true` |
| `is_dir(path)` | Apakah ini folder? | `is_dir("hello.txt")` | `false` |
| `size(path)` | Ukuran file dalam byte | `size("hello.txt")` | `12` |
| `remove(path)` | Hapus file atau folder rekursif | `remove("x")` | `Ok(())` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// file "hello.txt" berisi "hello velox\n" (12 byte)
println!("{}", velox::exists("hello.txt")); // Output: true
println!("{}", velox::is_file("hello.txt")); // Output: true
println!("{}", velox::is_dir("hello.txt"));  // Output: false
println!("{}", velox::size("hello.txt")?);   // Output: 12

velox::remove("hello.txt")?;
println!("{}", velox::exists("hello.txt")); // Output: false
```

---

### 6. Lock-Free Handle (SharedFile)

**Apa gunanya?** Handle file yang bisa dibuka bersama-sama tanpa lock global. Cocok untuk membaca file besar secara paralel dari banyak thread (tiap thread punya handle sendiri).

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `SharedFile::open(path, mode)` | Buka file dengan mode berbagi | `SharedFile::open("f", ShareMode::Read)` | `SharedFile` |
| `open(path, mode)` | Alias bebas di level crate | — | `SharedFile` |
| `ShareMode::Read` | Buka read-only | — | — |
| `ShareMode::Write` | Buka write-only | — | — |
| `ShareMode::ReadWrite` | Buka read + write | — | — |
| `read_at(buf, offset)` | Baca ke `buf` dari `offset` | — | `Ok(4)` |
| `read_to_end()` | Baca seluruh isi | — | `Ok(bytes)` |
| `len()` | Ukuran file | — | `Ok(12)` |
| `is_empty()` | Apakah file kosong? | — | `Ok(false)` |
| `as_file()` | Ambil `&File` untuk operasi lanjutan | — | `&File` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// file "hello.txt" berisi "hello velox\n"
let mut sf = SharedFile::open("hello.txt", ShareMode::Read)?;

let mut buf = [0u8; 4];
let n = sf.read_at(&mut buf, 0)?;
println!("{:?} (n={})", &buf[..n], n); // Output: [104, 101, 108, 108] (n=4)

println!("{:?}", sf.read_to_end()?); // Output: [111, 32, 118, 101, 108, 111, 120, 10]
println!("{}", sf.len()?);           // Output: 12
```

---

### 7. Memory-Mapped (MappedFile)

**Apa gunanya?** Memetakan file ke memori agar diakses seperti `&[u8]` — tidak ada syscall read per byte, sangat cepat untuk membaca file besar berulang kali. (Fitur `mmap`, aktif secara default.)

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `map(path)` | Map file ke memori (read-only) | `map("hello.txt")` | `MappedFile` |
| `MappedFile::open(path)` | Constructor map | — | `MappedFile` |
| `as_bytes()` | Seluruh isi sebagai `&[u8]` | — | `&[u8]` |
| `len()` | Panjang file dalam byte | — | `12` |
| `is_empty()` | Apakah kosong? | — | `false` |
| `read_at(off, len)` | Potongan `&[u8]` dari `off` | — | `Some(&[..])` |
| `chunks(size)` | Iterator potongan `&[u8]` | — | iterator |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

let mapped = velox::map("hello.txt")?; // isi: "hello velox\n"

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

### 8. Deteksi Tipe File

**Apa gunanya?** Menebak tipe file dari magic bytes (bukan dari ekstensi), lengkap dengan kategori (`is_image`, `is_document`, dst.) dan validasi ekstensi terhadap tipe hasil deteksi.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `detect(&[u8])` | Deteksi dari byte pertama file | `detect(b"\x89PNG...")` | `DetectedType` |
| `detect_file(path)` | Deteksi dari isi file di disk | `detect_file("photo.png")` | `DetectedType` |
| `validate_extension(name, &dt)` | Cocokkan ekstensi vs tipe terdeteksi | — | `Option<FileValidationError>` |
| `DetectedType.mime` | MIME type | — | `"image/png"` |
| `DetectedType.ext` | Ekstensi terdeteksi | — | `"png"` |
| `DetectedType.description` | Deskripsi tipe | — | `"Microsoft Office Document"` |
| `is_image()` / `is_video()` / `is_audio()` / `is_document()` | Kategori media | — | `bool` |
| `is_archive()` / `is_font()` / `is_database()` / `is_certificate()` | Kategori lain | — | `bool` |
| `is_dangerous()` | Eksekusi aktif (exe/dll/sh/dll, dst.) | — | `bool` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// ─── detect — dari magic bytes ───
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

// ─── deteksi file Office (zip berisi "word/") ───
let docx = detect(b"PK\x03\x04\x14\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00word/document.xml");
println!("ext={} desc={}", docx.ext, docx.description);
// Output: ext=docx desc=Microsoft Office Document

let empty = detect(b"");
println!("ext={:?} desc={}", empty.ext, empty.description); // Output: ext="" desc=Empty File

// ─── detect_file — dari file di disk ───
velox::write("photo.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR")?;
let dt = detect_file("photo.png")?;
println!("ext={} mime={}", dt.ext, dt.mime); // Output: ext=png mime=image/png

// ─── validate_extension — ekstensi cocok vs tidak ───
println!("{:?}", validate_extension("photo.png", &dt).map(|e| e.message));
// Output: None
println!("{:?}", validate_extension("photo.jpg", &dt).map(|e| e.message));
// Output: Some("Extension 'jpg' does not match detected type 'png'")
```

---

### 9. Binary & Teks

**Apa gunanya?** Memutuskan apakah data teks atau binary, plus helper encoding (hex, base64) dan baca/tulis primitive endian (LE/BE) langsung dari slice.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `is_text(&[u8])` | Apakah semua byte teks yang valid? | `is_text(b"hello")` | `true` |
| `is_binary(&[u8])` | Apakah ada byte non-teks? | `is_binary(&[0x00, 0xFF])` | `true` |
| `encode_hex(&[u8])` | Encode ke hex huruf kecil | `encode_hex(b"\xde\xad")` | `"dead"` |
| `encode_hex_upper(&[u8])` | Encode ke hex huruf besar | `encode_hex_upper(...)` | `"DEAD"` |
| `decode_hex(&str)` | Decode hex ke bytes | `decode_hex("DEADBEEF")` | `[222, 173, 190, 239]` |
| `encode_base64(&[u8])` | Encode ke base64 | `encode_base64(b"hello")` | `"aGVsbG8="` |
| `decode_base64(&str)` | Decode base64 ke bytes | `decode_base64("aGVsbG8=")` | `[104, 101, 108, 108, 111]` |

Helper endian berada di modul `velox::binary` (bukan prelude): `read_u16_le/u32_le/u64_le/i16_le/...`, varian `_be`, serta `write_u16_le/...` yang menulis ke buffer dan mengembalikan `Option<usize>`.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `read_u32_le(&[u8])` | Baca `u32` little-endian | `read_u32_le(&[0x04,0x03,0x02,0x01])` | `Some(16909060)` |
| `read_u16_be(&[u8])` | Baca `u16` big-endian | `read_u16_be(&[0x01,0x02])` | `Some(258)` |
| `write_u16_be(&mut [u8], v)` | Tulis `u16` big-endian | `write_u16_be(&mut buf, 0x0102)` | `Some(2)` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// ─── teks vs binary ───
println!("{}", is_text(b"hello world")); // Output: true
println!("{}", is_text(b""));            // Output: false
println!("{}", is_binary(&[0x00, 0xFF, 0x01])); // Output: true

// ─── hex ───
println!("{}", encode_hex(b"\xde\xad\xbe\xef"));        // Output: deadbeef
println!("{}", encode_hex_upper(b"\xde\xad\xbe\xef"));  // Output: DEADBEEF
println!("{:?}", decode_hex("DEADBEEF")?);              // Output: [222, 173, 190, 239]

// ─── base64 ───
println!("{}", encode_base64(b"hello"));     // Output: aGVsbG8=
println!("{:?}", decode_base64("aGVsbG8=")?); // Output: [104, 101, 108, 108, 111]

// ─── endian (modul velox::binary) ───
println!("{:?}", velox::binary::read_u32_le(&[0x04, 0x03, 0x02, 0x01])); // Output: Some(16909060)
println!("{:?}", velox::binary::read_u16_be(&[0x01, 0x02]));             // Output: Some(258)

let mut buf = [0u8; 2];
let n = velox::binary::write_u16_be(&mut buf, 0x0102);
println!("n={:?} buf={:?}", n, buf); // Output: n=Some(2) buf=[1, 2]
```

> `16909060` = `0x01020304`, `258` = `0x0102`.

---

### 10. Error Handling

**Apa gunanya?** Semua API mengembalikan `VeloxResult<T>` dengan enum `VeloxError` yang eksplisit (11 varian, `#[non_exhaustive]`). Error I/O mentah dikonversi menjadi varian yang bermakna.

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `VeloxResult<T>` | Alias `Result<T, VeloxError>` | — | — |
| `VeloxError::NotFound(path)` | File/folder tidak ditemukan | `read("tidak-ada.txt")` | `Err(NotFound)` |
| `VeloxError::InvalidPath(msg)` | Nama path tidak valid | `sanitize_name("")` | `Err(InvalidPath)` |
| `VeloxError::Traversal(msg)` | Path kabur keluar base | `sanitize_name("../evil")` | `Err(Traversal)` |
| `VeloxError::Io(io::Error)` | Error I/O mentah | — | — |
| `VeloxError::...` | Varian lain (unsupported, decode, dll.) | — | — |
| `Display` | Pesan error yang mudah dibaca | — | `"not found: tidak-ada.txt"` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

let err = velox::read("tidak-ada.txt").unwrap_err();

// Varian NotFound → bisa dibedakan dari error lain
println!("{}", matches!(err, VeloxError::NotFound(_))); // Output: true

// Display menampilkan konteks path
println!("{}", err); // Output: not found: tidak-ada.txt
```

Pola `match` untuk menangani error secara lengkap:

```rust
use velox::prelude::*;

fn load(path: &str) -> Result<Vec<u8>, String> {
    match velox::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(VeloxError::NotFound(_)) => Err("file tidak ada".into()),
        Err(VeloxError::Io(e)) => Err(format!("error I/O: {e}")),
        Err(e) => Err(format!("error lain: {e}")),
    }
}
```

---

### 11. Async I/O (AsyncFile & IoQueue)

**Apa gunanya?** Operasi file async di atas `tokio::fs` untuk aplikasi bertekanan tinggi. `AsyncFile` adalah handle per-file dengan operasi positional (`read_at`/`write_at`) yang tidak memblokir runtime. `IoQueue` membatasi konkurensi I/O lewat semaphore — backpressure otomatis agar sistem tidak overload. (Fitur `async`, aktif secara default.)

| Method | Deskripsi | Contoh | Output |
|--------|-----------|--------|--------|
| `AsyncFile::create(path)` | Buat/truncate file (folder auto) | `AsyncFile::create("f").await` | `AsyncFile` |
| `AsyncFile::open(path)` | Buka file yang ada (read) | — | `AsyncFile` |
| `AsyncFile::open_rw(path)` | Buka file yang ada (read+write) | — | `AsyncFile` |
| `write_all_at(buf, off)` | Tulis semua `buf` dari `off` | `af.write_all_at(b"0123456789", 0)` | `Ok(())` |
| `write_at(buf, off)` | Tulis (bisa sebagian) dari `off` | — | `Ok(n)` |
| `read_at(buf, off)` | Baca ke `buf` dari `off` | — | `Ok(4)` |
| `read_to_end()` | Baca seluruh isi (dari 0) | — | `Ok(bytes)` |
| `len()` / `is_empty()` | Ukuran / kosong | — | `Ok(10)` / `Ok(false)` |
| `sync_all()` | Paksa durable ke disk | — | `Ok(())` |
| `set_len(n)` | Ubah ukuran file | — | `Ok(())` |
| `IoQueue::new(max)` | Antrian dengan batas konkurensi | `IoQueue::new(4)` | `IoQueue` |
| `q.write(path, data)` | Tulis baru + fsync (durable) | `q.write("f", b"hello").await` | `Ok(())` |
| `q.write_buffered(path, data)` | Tulis baru tanpa fsync | — | `Ok(())` |
| `q.append(path, data)` | Tambah ke akhir (buat baru bila perlu) | — | `Ok(())` |
| `q.write_at(path, off, data)` | Tulis di offset (file harus ada) | `q.write_at("f", 2, b"XY")` | `Ok(())` |
| `q.read_at(path, off, len)` | Baca `len` byte dari `off` | — | `Ok(bytes)` |
| `q.read_to_end(path)` | Baca seluruh isi | — | `Ok(bytes)` |
| `q.len(path)` | Ukuran file | — | `Ok(10)` |
| `q.remove(path)` | Hapus file / folder rekursif | — | `Ok(())` |

**Contoh kode lengkap (setiap method):**

```rust
use velox::prelude::*;

// Fungsi harus berjalan di dalam runtime tokio (mis. #[tokio::main]).
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ─── AsyncFile — create (write-only) lalu reopen untuk baca ───
    let ap = "async.txt";
    let mut af = AsyncFile::create(ap).await?;
    af.write_all_at(b"0123456789", 0).await?;
    drop(af); // handle create bersifat write-only

    let mut af = AsyncFile::open(ap).await?;
    let mut abuf = [0u8; 4];
    let n = af.read_at(&mut abuf, 5).await?;
    println!("{:?} (n={})", &abuf[..n], n); // Output: [53, 54, 55, 56] (n=4)
    println!("{:?}", af.read_to_end().await?); // Output: [48, 49, 50, 51, 52, 53, 54, 55, 56, 57]
    println!("{}", af.len().await?);           // Output: 10

    // ─── IoQueue — operasi lewat antrian dengan batas konkurensi ───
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

> Catatan: `AsyncFile` yang dibuat lewat `create`/`open` bersifat read-only/write-only mengikuti mode bukanya. Untuk menulis lalu membaca file yang sama, tutup handle tulis dulu (`drop`) lalu buka ulang dengan `open` — pola yang sama dipakai di seluruh test suite.

---

## Feature Flags

| Feature | Default | Deskripsi |
|---------|---------|-----------|
| `mmap` | ✅ | Mengaktifkan `MappedFile` + `map()`. Dependensi `memmap2` hanya diaktifkan di sini. |
| `async` | ✅ | Mengaktifkan `AsyncFile`, `IoQueue`, dan modul `velox::aio`. Dependensi `tokio` (fs/io-util/sync/macros). |

Menonaktifkan semua:

```toml
velox = { path = "library/velox", default-features = false }
```

Bila fitur `mmap`/`async` dimatikan, tipe terkait tidak ter-ekspor (di `cfg`-guard). `prelude` juga ikut menyesuaikan — hanya mengekspos `map`/`MappedFile` saat `mmap` aktif, dan `aio`/`AsyncFile`/`IoQueue` saat `async` aktif.

---

## Tips & Trik

1. **Tulis atomik sebagai default.** Gunakan `velox::write` untuk file penting — kalau proses crash, file lama tetap utuh karena tulis terjadi ke temp lalu direname.
2. **`write_fast` hanya untuk data yang boleh hilang.** Kalau aplikasi crash sebelum file tersinkron ke disk, isi bisa hilang; jangan dipakai untuk data transaksi.
3. **Jangan pernah percaya nama file dari user.** Selalu lewati `velox::sanitize_name` (atau `velox::join` yang otomatis sanitize) sebelum menyimpan upload, agar `../../etc` tidak bisa menulis di luar folder.
4. **Cek konten, bukan ekstensi.** Gunakan `detect_file` + `validate_extension` untuk upload file — user bisa memberi nama `.png` pada file executable.
5. **File besar: streaming, bukan `read`.** Untuk file ratusan MB, pakai `chunks`/`chunks_range` (memori rendah) atau `copy_parallel` untuk memanfaatkan banyak core.
6. **Baca berulang: memory-map.** Kalau file dipakai berkali-kali, `velox::map` memberi akses `&[u8]` tanpa syscall read.
7. **Konkurensi tinggi: `IoQueue`.** Batasi I/O async dengan semaphore agar antrian pekerja tidak menumpuk tak terkendali.
8. **Batch copy: isolasi error.** `copy_batch` tidak panic walau ada file gagal — cek `report.failed` setelahnya.
9. **Benchmark nyata** ada di `examples/bench_chunks.rs` (streaming/writer sinkron) dan `examples/bench_async.rs` (antrian async).

---

## Referensi Cepat

### Baca
`read` · `read_string` · `chunks` · `chunks_range` · `ChunkReader::{new, range, chunk_size, skip_bytes, position, copy_to}`

### Tulis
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

### Deteksi
`detect` · `detect_file` · `validate_extension` · `DetectedType` · `FileValidationError`

### Binary
`is_text` · `is_binary` · `encode_hex` · `encode_hex_upper` · `decode_hex` · `encode_base64` · `decode_base64` · `velox::binary::{read/write u16/u32/u64/i16/i32/i64/f32/f64 le/be}`

### Error
`VeloxResult` · `VeloxError::{NotFound, InvalidPath, Traversal, Io, ...}`

### Async
`AsyncFile::{create, open, open_rw, read_at, write_at, write_all_at, read_to_end, len, is_empty, sync_all, set_len}` · `IoQueue::{new, read_at, read_to_end, write, write_buffered, write_at, append, len, remove}`

---

Semua output pada dokumen ini diverifikasi dari `examples/api_output.txt` yang dihasilkan oleh `cargo run -p velox --example api_demo`.
