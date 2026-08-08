# Shift — Panduan Lengkap

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 436 lulus | **Methods:** ~430+

**Shift** adalah pustaka utility untuk Rust dengan dua namespace: `Shift::string(...)` untuk manipulasi string (builder pattern) dan `Shift::array(...)` untuk manipulasi array. Dibuat agar operasi string terasa **mudah, terbaca, dan bisa dirantai**. Seluruh contoh dan output di bawah diverifikasi dari hasil menjalankan kode asli (lihat `examples/api_output.txt`).

---

## Daftar Isi

- [Untuk Pemula: Apa Itu Shift?](#untuk-pemula-apa-itu-shift)
- [Instalasi](#instalasi)
- [Cara Pakai Dasar](#cara-pakai-dasar)
- [Method Categories (Lengkap dengan Contoh)](#method-categories-lengkap-dengan-contoh)
  - [1. Case Conversion — Ubah Huruf Besar/Kecil](#1-case-conversion--ubah-huruf-besarkecil)
  - [2. Replace — Ganti Bagian String](#2-replace--ganti-bagian-string)
  - [3. Trim — Bersihkan Spasi/Karakter](#3-trim--bersihkan-spasikarakter)
  - [4. Padding — Tambah Karakter di Kiri/Kanan](#4-padding--tambah-karakter-di-kirikanan)
  - [5. Split — Potong String Jadi Bagian-bagian](#5-split--potong-string-jadi-bagian-bagian)
  - [6. Index & Position — Cari Posisi](#6-index--position--cari-posisi)
  - [7. Find & Search — Cari dengan Detail](#7-find--search--cari-dengan-detail)
  - [8. Matching — Cocokkan String](#8-matching--cocokkan-string)
  - [9. Count — Hitung Sesuatu](#9-count--hitung-sesuatu)
  - [10. Transform — Ubah Bentuk String](#10-transform--ubah-bentuk-string)
  - [11. Extract — Ambil Bagian Tertentu](#11-extract--ambil-bagian-tertentu)
  - [12. Validate — Periksa Sifat String](#12-validate--periksa-sifat-string)
  - [13. Escape — Aman untuk URL/HTML](#13-escape--aman-untuk-urlhtml)
  - [14. Mask — Sembunyikan Data Sensitif](#14-mask--sembunyikan-data-sensitif)
  - [15. Similarity — Seberapa Mirip Dua String?](#15-similarity--seberapa-mirip-dua-string)
  - [16. Wrap — Atur Tata Letak Teks](#16-wrap--atur-tata-letak-teks)
  - [17. Path — Urusan Path File](#17-path--urusan-path-file)
  - [18. Random — Generate String Acak](#18-random--generate-string-acak)
  - [19. Encode — Encode/Decode String](#19-encode--encodedecode-string)
  - [20. Format — Format String](#20-format--format-string)
  - [21. Surround — Bungkus/Lepas String](#21-surround--bungkuslepas-string)
- [Shift::array — Manipulasi Array](#shiftarray--manipulasi-array)
  - [A. Construct & Generate](#a-construct--generate)
  - [B. Statistics](#b-statistics)
  - [C. Frequency & Rank](#c-frequency--rank)
  - [D. Set Operations](#d-set-operations)
  - [E. Search & Sort](#e-search--sort)
  - [F. Position & Index](#f-position--index)
  - [G. Random Sampling](#g-random-sampling)
  - [H. String List](#h-string-list)
- [Feature Flags](#feature-flags)
- [Tips & Trik](#tips--trik)
- [Referensi Cepat](#referensi-cepat)

---

## Untuk Pemula: Apa Itu Shift?

Bayangkan kamu punya teks `"  halo DUNIA  "` dan kamu mau:
1. Hapus spasi di kiri/kanan → `"halo DUNIA"`
2. Ubah jadi huruf kecil semua → `"halo dunia"`
3. Ganti kata "dunia" → `"halo semesta"`

**Tanpa Shift** (ribet dan bersarang):

```rust
let s = "  halo DUNIA  ";
let s = s.trim();                       // "halo DUNIA"
let s = &s.to_lowercase();              // "halo dunia"
let s = &s.replace("dunia", "semesta"); // "halo semesta"
```

**Dengan Shift** (rapi dan mengalir):

```rust
use shift::Shift;

let s = Shift::string("  halo DUNIA  ")
    .trim()
    .to_lowercase()
    .replace("dunia", "semesta")
    .build();
// "halo semesta"
```

Shift membuat kode kamu **lebih pendek**, **lebih mudah dibaca**, dan **tidak perlu bikin variable sementara**. Selain string, Shift juga menyediakan `Shift::array(...)` yang membungkus `Vec<T>` dengan puluhan method statistik, himpunan, pencarian, hingga format daftar.

---

## Instalasi

Di `Cargo.toml`:

```toml
[dependencies]
shift = { path = "library/shift" }
```

Kalau butuh regex:

```toml
shift = { path = "library/shift", features = ["regex"] }
```

---

## Cara Pakai Dasar

### 1. Mulai dengan `Shift::string()`

```rust
use shift::Shift;

let s = Shift::string("hello"); // buat ShiftString dari &str
```

Bisa juga pakai constructor langsung:

```rust
use shift::ShiftString;

let s = ShiftString::new("test"); // "test"
```

### 2. Rantai method

```rust
let s = Shift::string(" hello ")
    .trim()
    .to_uppercase()
    .repeat(2)
    .build();
// "HELLOHELLO"
```

### 3. Akhiri dengan `.build()`

```rust
use std::borrow::Cow;
use shift::Shift;

let hasil: Cow<str> = Shift::string("test").build();
// Kalau perlu String:
let hasil: String = Shift::string("test").build().into_owned();
```

Method builder mengembalikan `ShiftString`; `.build()` mengubahnya menjadi `Cow<str>`. Kalau kamu hanya butuh nilai baca, gunakan `.as_str()`:

```rust
let s = Shift::string("hello").as_str(); // "hello"
```

### 4. Method terminal (tidak perlu `.build()`)

Beberapa method tidak mengubah string, hanya membaca:

```rust
Shift::string("hello world").contains("world"); // true
Shift::string("a b a").count("a");              // 2
Shift::string("radar").is_palindrome();         // true
```

Method ini langsung mengembalikan nilai (`bool`, `usize`, `Option`, `Vec`, `f64`, dll).

---

## Method Categories (Lengkap dengan Contoh)

### API Inti — ShiftString & ShiftArray

**Untuk apa?** Dua tipe utama Shift. `Shift::string(&str)` membuat `ShiftString` (builder string), `Shift::array(Vec<T>)` membuat `ShiftArray<T>` (wrapper array). Constructor `ShiftString::new` dan `ShiftString::build` dipakai kalau kamu tidak ingin memakai `Shift::string(...)`.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `Shift::string(s)` | Buat `ShiftString` dari `&str` sebagai titik awal chain | `Shift::string("hello")` | `"hello"` |
| `Shift::array(v)` | Buat `ShiftArray<T>` dari `Vec<T>` sebagai titik awal chain array | `Shift::array(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftString::new(s)` | Constructor langsung `ShiftString` dari `&str` | `ShiftString::new("test")` | `"test"` |
| `ShiftString::build(s)` | Constructor `ShiftString` lalu langsung `.build()` jadi `Cow<str>` | `build("hello")` | `"hello"` |
| `ShiftString::as_str(s)` | Ambil `&str` dari `ShiftString` tanpa mengubah data | `as_str("hello")` | `"hello"` |
| `ShiftArray::into_vec()` | `ShiftArray<T>` dikonversi kembali menjadi `Vec<T>` | `into_vec(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftArray::as_slice()` | Ambil `&[T]` dari `ShiftArray<T>` (tanpa menyalin) | `as_slice(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftArray::len()` | Jumlah elemen dalam array | `array_len(vec![1, 2, 3])` | `3` |
| `ShiftArray::is_empty()` | Cek apakah array kosong | `array_is_empty(vec![1, 2, 3])` | `false` |
| `ShiftArray::iter()` | Iterator elemen array (bisa `.collect()` lagi) | `iter(vec![1, 2, 3])` | `[1, 2, 3]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::{Shift, ShiftArray, ShiftString};

// ─── Shift::string — buat ShiftString dari &str ───
println!("{:?}", Shift::string("hello").as_str()); // Output: "hello"

// ─── Shift::array — buat ShiftArray dari Vec ───
println!("{:?}", Shift::array(vec![1, 2, 3]).as_slice()); // Output: [1, 2, 3]

// ─── ShiftString::new — constructor langsung ───
println!("{:?}", ShiftString::new("test").as_str()); // Output: "test"

// ─── ShiftString::build — buat lalu langsung build ───
println!("{:?}", Shift::string("hello").build()); // Output: "hello"

// ─── ShiftString::as_str — ambil &str tanpa build ───
println!("{:?}", Shift::string("hello").as_str()); // Output: "hello"

// ─── into_vec — ShiftArray ke Vec ───
println!("{:?}", Shift::array(vec![1, 2, 3]).into_vec()); // Output: [1, 2, 3]

// ─── as_slice — ShiftArray ke &[T] ───
println!("{:?}", Shift::array(vec![1, 2, 3]).as_slice()); // Output: [1, 2, 3]

// ─── len — jumlah elemen array ───
println!("{:?}", Shift::array(vec![1, 2, 3]).len()); // Output: 3

// ─── is_empty — cek array kosong ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_empty()); // Output: false

// ─── iter — iterator elemen array ───
println!("{:?}", Shift::array(vec![1, 2, 3]).iter().collect::<Vec<_>>()); // Output: [1, 2, 3]
```

---

### 1. Case Conversion — Ubah Huruf Besar/Kecil

**Untuk apa?** Menyeragamkan format teks — misalnya nama, judul, slug URL, konstanta, atau variable. Ada 16 method: dari yang mengubah besar/kecil huruf, hingga mengonversi antar gaya penulisan (`camelCase`, `snake_case`, `kebab-case`, `PascalCase`, `CONSTANT_CASE`, `dot.case`, dan `path/case`).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `to_uppercase()` | Ubah semua huruf jadi kapital | `to_uppercase("hello")` | `"HELLO"` |
| `to_lowercase()` | Ubah semua huruf jadi kecil | `to_lowercase("HELLO")` | `"hello"` |
| `capitalize()` | Huruf pertama kapital, sisanya tetap | `capitalize("hello world")` | `"Hello world"` |
| `decapitalize()` | Huruf pertama jadi kecil | `decapitalize("Hello")` | `"hello"` |
| `to_title_case()` | Setiap kata diawali kapital | `to_title_case("hello world")` | `"Hello World"` |
| `to_sentence_case()` | Hanya huruf awal kalimat yang kapital | `to_sentence_case("hello WORLD")` | `"Hello world"` |
| `to_alternating_case()` | Selang-seling besar/kecil mulai huruf besar | `to_alternating_case("hello")` | `"HeLlO"` |
| `to_inverse_case()` | Balikkan besar↔kecil per karakter | `to_inverse_case("Hello World")` | `"hELLO wORLD"` |
| `to_camel_case()` | Gabung kata dengan huruf besar di awal kata berikutnya | `to_camel_case("hello world")` | `"helloWorld"` |
| `to_snake_case()` | Kata dipisah underscore, semua kecil | `to_snake_case("hello world")` | `"hello_world"` |
| `to_kebab_case()` | Kata dipisah tanda hubung, semua kecil | `to_kebab_case("helloWorld")` | `"hello-world"` |
| `to_train_case()` | Kebab case tapi tiap kata diawali kapital | `to_train_case("helloWorld")` | `"Hello-World"` |
| `to_constant_case()` | Snake case semua kapital | `to_constant_case("helloWorld")` | `"HELLO_WORLD"` |
| `to_pascal_case()` | Setiap kata kapital, tanpa pemisah | `to_pascal_case("hello world")` | `"HelloWorld"` |
| `to_dot_case()` | Kata dipisah titik, semua kecil | `to_dot_case("helloWorld")` | `"hello.world"` |
| `to_path_case()` | Kata dipisah slash, semua kecil | `to_path_case("HelloWorld")` | `"hello/world"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── to_uppercase — semua kapital ───
println!("{:?}", Shift::string("hello").to_uppercase().build()); // Output: "HELLO"

// ─── to_lowercase — semua kecil ───
println!("{:?}", Shift::string("HELLO").to_lowercase().build()); // Output: "hello"

// ─── capitalize — huruf awal kapital ───
println!("{:?}", Shift::string("hello world").capitalize().build()); // Output: "Hello world"

// ─── decapitalize — huruf awal kecil ───
println!("{:?}", Shift::string("Hello").decapitalize().build()); // Output: "hello"

// ─── to_title_case — kapital tiap kata ───
println!("{:?}", Shift::string("hello world").to_title_case().build()); // Output: "Hello World"

// ─── to_sentence_case — kapital awal kalimat saja ───
println!("{:?}", Shift::string("hello WORLD").to_sentence_case().build()); // Output: "Hello world"

// ─── to_alternating_case — selang-seling besar/kecil ───
println!("{:?}", Shift::string("hello").to_alternating_case().build()); // Output: "HeLlO"

// ─── to_inverse_case — balik besar/kecil ───
println!("{:?}", Shift::string("Hello World").to_inverse_case().build()); // Output: "hELLO wORLD"

// ─── to_camel_case — camelCase ───
println!("{:?}", Shift::string("hello world").to_camel_case().build()); // Output: "helloWorld"

// ─── to_snake_case — snake_case ───
println!("{:?}", Shift::string("hello world").to_snake_case().build()); // Output: "hello_world"

// ─── to_kebab_case — kebab-case ───
println!("{:?}", Shift::string("helloWorld").to_kebab_case().build()); // Output: "hello-world"

// ─── to_train_case — Train-Case ───
println!("{:?}", Shift::string("helloWorld").to_train_case().build()); // Output: "Hello-World"

// ─── to_constant_case — CONSTANT_CASE ───
println!("{:?}", Shift::string("helloWorld").to_constant_case().build()); // Output: "HELLO_WORLD"

// ─── to_pascal_case — PascalCase ───
println!("{:?}", Shift::string("hello world").to_pascal_case().build()); // Output: "HelloWorld"

// ─── to_dot_case — dot.case ───
println!("{:?}", Shift::string("helloWorld").to_dot_case().build()); // Output: "hello.world"

// ─── to_path_case — path/case ───
println!("{:?}", Shift::string("HelloWorld").to_path_case().build()); // Output: "hello/world"
```

### 2. Replace — Ganti Bagian String

**Untuk apa?** Mengganti kata, karakter, atau pola dalam teks. Ada 18 method inti (plus 2 method regex `replace_pattern` dan `replace_all_pattern` yang butuh fitur `regex`). Mulai dari ganti semua kemunculan, ganti kemunculan ke-n, ganti kata berdasarkan urutan, hingga ganti teks di antara dua penanda.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `replace(from, to)` | Ganti **semua** kemunculan `from` dengan `to` | `replace("hello world hello", "hello", "hi")` | `"hi world hi"` |
| `replace_nth(from, to, n)` | Ganti kemunculan **ke-n** saja (n dimulai dari 1) | `replace_nth("a a a", "a", "b", 2)` | `"a b a"` |
| `replace_from_end(from, to)` | Ganti kemunculan **terakhir** saja | `replace_from_end("hello nama hello", "hello", "anjay")` | `"hello nama anjay"` |
| `replace_from_start(from, to)` | Ganti kemunculan **pertama** saja | `replace_from_start("hello nama hello", "hello", "hai")` | `"hai nama hello"` |
| `replace_group(index, repl)` | Ganti kata **ke-index** (dipisah spasi, 0-indexed) | `replace_group("hello nama hello", 0, "hai")` | `"hai nama hello"` |
| `replace_group_range(start, end, repl)` | Ganti **rentang kata** dari `start` sampai `end` (0-indexed, end eksklusif) | `replace_group_range("a b c d", 1, 3, "X")` | `"a X d"` |
| `replace_between(l, r, repl)` | Ganti teks di antara penanda **pertama** `l` dan `r` | `replace_between("hello [old] world", "[", "]", "new")` | `"hello [new] world"` |
| `replace_between_all(l, r, repl)` | Ganti teks di antara semua pasangan penanda `l`/`r` | `replace_between_all("hello [a] [b] world", "[", "]", "X")` | `"hello [X [X world"` |
| `replace_pattern(re, repl)` | Ganti semua kecocokan **regex** (butuh fitur `regex`) | `replace_pattern("hello 123 world", "\\d+", "NUM")` | `"hello NUM world"` |
| `replace_all_before(pat, repl)` | Ganti **seluruh teks sebelum** `pat` dengan `repl` | `replace_all_before("hello world", "world", "hi ")` | `"hi world"` |
| `replace_all_after(pat, repl)` | Ganti **seluruh teks setelah** `pat` dengan `repl` | `replace_all_after("hello world", "hello", "!!!")` | `"hello!!!"` |
| `replace_whitespace(repl)` | Ganti semua spasi dengan `repl` | `replace_whitespace("a b c", "_")` | `"a_b_c"` |
| `expand_tabs(size)` | Ganti setiap tab dengan `size` spasi | `expand_tabs("a\tb", 4)` | `"a    b"` |
| `replace_newlines(repl)` | Ganti semua newline dengan `repl` | `replace_newlines("a\nb\nc", ", ")` | `"a, b, c"` |
| `remove_pattern(pat)` | Hapus semua kemunculan `pat` (ganti dengan string kosong) | `remove_pattern("hello world hello", "hello")` | `" world "` |
| `replace_range(start, end, repl)` | Ganti rentang byte/karakter dari `start` sampai `end` dengan `repl` | `replace_range("hello", 1, 4, "XY")` | `"hXYo"` |
| `replace_char_at(index, ch)` | Ganti satu karakter pada posisi `index` dengan `ch` | `replace_char_at("hello", 1, 'a')` | `"hallo"` |
| `replace_digits(repl)` | Ganti semua digit (0-9) dengan `repl` | `replace_digits("abc123def", "#")` | `"abc###def"` |
| `replace_letters(repl)` | Ganti semua huruf dengan `repl` | `replace_letters("abc123", "X")` | `"XXX123"` |
| `replace_all_pattern(re, repl)` | Ganti semua kecocokan **regex** dengan `repl` (butuh fitur `regex`) | `replace_all_pattern("a1 b2 c3", "\\d", "X")` | `"aX bX cX"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── replace — ganti semua kemunculan ───
println!("{:?}", Shift::string("hello world hello").replace("hello", "hi").build()); // Output: "hi world hi"

// ─── replace_nth — ganti kemunculan ke-n ───
println!("{:?}", Shift::string("a a a").replace_nth("a", "b", 2).build()); // Output: "a b a"

// ─── replace_from_end — ganti kemunculan terakhir ───
println!("{:?}", Shift::string("hello nama hello").replace_from_end("hello", "anjay").build()); // Output: "hello nama anjay"

// ─── replace_from_start — ganti kemunculan pertama ───
println!("{:?}", Shift::string("hello nama hello").replace_from_start("hello", "hai").build()); // Output: "hai nama hello"

// ─── replace_group — ganti kata ke-index ───
println!("{:?}", Shift::string("hello nama hello").replace_group(0, "hai").build()); // Output: "hai nama hello"

// ─── replace_group_range — ganti rentang kata ───
println!("{:?}", Shift::string("a b c d").replace_group_range(1, 3, "X").build()); // Output: "a X d"

// ─── replace_between — ganti teks di antara penanda pertama ───
println!("{:?}", Shift::string("hello [old] world").replace_between("[", "]", "new").build()); // Output: "hello [new] world"

// ─── replace_between_all — ganti teks di antara semua penanda ───
println!("{:?}", Shift::string("hello [a] [b] world").replace_between_all("[", "]", "X").build()); // Output: "hello [X [X world"

// ─── replace_pattern — ganti kecocokan regex ───
println!("{:?}", Shift::string("hello 123 world").replace_pattern(r"\d+", "NUM").build()); // Output: "hello NUM world"

// ─── replace_all_before — ganti seluruh teks sebelum pola ───
println!("{:?}", Shift::string("hello world").replace_all_before("world", "hi ").build()); // Output: "hi world"

// ─── replace_all_after — ganti seluruh teks setelah pola ───
println!("{:?}", Shift::string("hello world").replace_all_after("hello", "!!!").build()); // Output: "hello!!!"

// ─── replace_whitespace — ganti spasi ───
println!("{:?}", Shift::string("a b c").replace_whitespace("_").build()); // Output: "a_b_c"

// ─── expand_tabs — tab menjadi spasi ───
println!("{:?}", Shift::string("a\tb").expand_tabs(4).build()); // Output: "a    b"

// ─── replace_newlines — ganti newline ───
println!("{:?}", Shift::string("a\nb\nc").replace_newlines(", ").build()); // Output: "a, b, c"

// ─── remove_pattern — hapus semua kemunculan pola ───
println!("{:?}", Shift::string("hello world hello").remove_pattern("hello").build()); // Output: " world "

// ─── replace_range — ganti rentang karakter ───
println!("{:?}", Shift::string("hello").replace_range(1, 4, "XY").build()); // Output: "hXYo"

// ─── replace_char_at — ganti satu karakter ───
println!("{:?}", Shift::string("hello").replace_char_at(1, 'a').build()); // Output: "hallo"

// ─── replace_digits — ganti semua digit ───
println!("{:?}", Shift::string("abc123def").replace_digits("#").build()); // Output: "abc###def"

// ─── replace_letters — ganti semua huruf ───
println!("{:?}", Shift::string("abc123").replace_letters("X").build()); // Output: "XXX123"

// ─── replace_all_pattern — ganti semua kecocokan regex ───
println!("{:?}", Shift::string("a1 b2 c3").replace_all_pattern(r"\d", "X").build()); // Output: "aX bX cX"
```

### 3. Trim — Bersihkan Spasi/Karakter

**Untuk apa?** Membersihkan string dari karakter yang tidak diinginkan di bagian pinggir (kiri/kanan), menghapus awalan/akhiran tertentu, atau memastikan string punya awalan/akhiran yang diinginkan. Ada 13 method. `trim_chars`, `trim_start_chars`, dan `trim_end_chars` menerima `&str` berisi satu set karakter yang akan dihapus dari sisi terkait.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `trim()` | Hapus spasi di kiri dan kanan | `trim("  hello  ")` | `"hello"` |
| `trim_start()` | Hapus spasi di kiri saja | `trim_start("  hello")` | `"hello"` |
| `trim_end()` | Hapus spasi di kanan saja | `trim_end("hello  ")` | `"hello"` |
| `trim_chars(chars)` | Hapus semua karakter dalam set `chars` dari kiri dan kanan | `trim_chars("...hello...", ".")` | `"hello"` |
| `trim_start_chars(chars)` | Hapus karakter dalam set `chars` dari kiri saja | `trim_start_chars("...hello", ".")` | `"hello"` |
| `trim_end_chars(chars)` | Hapus karakter dalam set `chars` dari kanan saja | `trim_end_chars("hello...", ".")` | `"hello"` |
| `trim_matches(pred)` | Hapus karakter selama memenuhi closure `pred` | `trim_matches("__hello__", \|c\| c == '_')` | `"hello"` |
| `strip_prefix(prefix)` | Hapus awalan `prefix` kalau ada | `strip_prefix("hello world", "hello ")` | `"world"` |
| `strip_suffix(suffix)` | Hapus akhiran `suffix` kalau ada | `strip_suffix("hello.txt", ".txt")` | `"hello"` |
| `ensure_prefix(prefix)` | Tambah `prefix` di depan kalau belum ada | `ensure_prefix("world", "hello ")` | `"hello world"` |
| `ensure_suffix(suffix)` | Tambah `suffix` di belakang kalau belum ada | `ensure_suffix("hello", ".txt")` | `"hello.txt"` |
| `replace_prefix(from, to)` | Ganti awalan `from` dengan `to` (kalau cocok) | `replace_prefix("Mr. Smith", "Mr.", "Ms.")` | `"Ms. Smith"` |
| `replace_suffix(from, to)` | Ganti akhiran `from` dengan `to` (kalau cocok) | `replace_suffix("hello.txt", ".txt", ".rs")` | `"hello.rs"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── trim — hapus spasi kiri dan kanan ───
println!("{:?}", Shift::string("  hello  ").trim().build()); // Output: "hello"

// ─── trim_start — hapus spasi kiri saja ───
println!("{:?}", Shift::string("  hello").trim_start().build()); // Output: "hello"

// ─── trim_end — hapus spasi kanan saja ───
println!("{:?}", Shift::string("hello  ").trim_end().build()); // Output: "hello"

// ─── trim_chars — hapus set karakter di pinggir ───
println!("{:?}", Shift::string("...hello...").trim_chars(".").build()); // Output: "hello"

// ─── trim_start_chars — hapus set karakter di kiri ───
println!("{:?}", Shift::string("...hello").trim_start_chars(".").build()); // Output: "hello"

// ─── trim_end_chars — hapus set karakter di kanan ───
println!("{:?}", Shift::string("hello...").trim_end_chars(".").build()); // Output: "hello"

// ─── trim_matches — hapus dengan kondisi closure ───
println!("{:?}", Shift::string("__hello__").trim_matches(|c| c == '_').build()); // Output: "hello"

// ─── strip_prefix — hapus awalan kalau ada ───
println!("{:?}", Shift::string("hello world").strip_prefix("hello ").build()); // Output: "world"

// ─── strip_suffix — hapus akhiran kalau ada ───
println!("{:?}", Shift::string("hello.txt").strip_suffix(".txt").build()); // Output: "hello"

// ─── ensure_prefix — tambah awalan kalau belum ada ───
println!("{:?}", Shift::string("world").ensure_prefix("hello ").build()); // Output: "hello world"

// ─── ensure_suffix — tambah akhiran kalau belum ada ───
println!("{:?}", Shift::string("hello").ensure_suffix(".txt").build()); // Output: "hello.txt"

// ─── replace_prefix — ganti awalan ───
println!("{:?}", Shift::string("Mr. Smith").replace_prefix("Mr.", "Ms.").build()); // Output: "Ms. Smith"

// ─── replace_suffix — ganti akhiran ───
println!("{:?}", Shift::string("hello.txt").replace_suffix(".txt", ".rs").build()); // Output: "hello.rs"
```

---

### 4. Padding — Tambah Karakter di Kiri/Kanan

**Untuk apa?** Membuat string memiliki panjang tertentu dengan menambah karakter di kiri, kanan, atau kedua sisi. Berguna untuk nomor urut, kolom rata, atau angka dengan leading zero.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `pad_left(width, pad)` | Tambah `pad` dari kiri sampai panjang `width` | `pad_left("42", 5, "0")` | `"00042"` |
| `pad_right(width, pad)` | Tambah `pad` dari kanan sampai panjang `width` | `pad_right("42", 5, "0")` | `"42000"` |
| `pad_center(width, pad)` | Tambah `pad` di kedua sisi agar rata tengah (sisa ganjil ditaruh kanan) | `pad_center("hi", 5, "-")` | `"-hi--"` |
| `pad_zero(width)` | Pad kiri dengan `"0"` sampai panjang `width` (khusus angka) | `pad_zero("7", 3)` | `"007"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── pad_left — nomor dengan leading zero ───
println!("{:?}", Shift::string("42").pad_left(5, "0").build()); // Output: "00042"

// ─── pad_right — rata kiri dalam kolom ───
println!("{:?}", Shift::string("42").pad_right(5, "0").build()); // Output: "42000"

// ─── pad_center — rata tengah ───
println!("{:?}", Shift::string("hi").pad_center(5, "-").build()); // Output: "-hi--"

// ─── pad_zero — angka dengan leading zero ───
println!("{:?}", Shift::string("7").pad_zero(3).build()); // Output: "007"
```

### 5. Split — Potong String Jadi Bagian-bagian

**Untuk apa?** Memecah string menjadi `Vec<String>` atau `Vec<char>`. Ada 14 method: potong per pemisah, potong dari kanan, potong dengan batas, potong per kata (spasi), per baris, per kalimat, per paragraf, hingga memisah camelCase. `split_groups()` memotong per spasi (sama seperti `split_whitespace`); ada pula `split_words()` yang menghasilkan daftar kata.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `split(sep)` | Potong berdasarkan semua kemunculan `sep` | `split("a,b,c", ",")` | `["a", "b", "c"]` |
| `split_n(sep, n)` | Potong maksimal `n` bagian (sisanya utuh) | `split_n("a,b,c", ",", 2)` | `["a", "b,c"]` |
| `split_groups()` | Potong per spasi (sama dengan split_whitespace) | `split_groups("hello nama hello")` | `["hello", "nama", "hello"]` |
| `lines()` | Potong per baris | `lines("a\nb\nc")` | `["a", "b", "c"]` |
| `chars()` | Dapatkan karakter sebagai `Vec<char>` | `chars("abc")` | `['a', 'b', 'c']` |
| `split_sentences()` | Potong per kalimat (`.`/`!`/`?` dipertahankan) | `split_sentences("Hello. World! Test?")` | `["Hello.", "World!", "Test?"]` |
| `split_paragraphs()` | Potong per paragraf (pemisah baris kosong) | `split_paragraphs("a\n\nb\n\nc")` | `["a", "b", "c"]` |
| `split_camelcase()` | Pisah kata pada batas camelCase | `split_camelcase("camelCase")` | `["camel", "Case"]` |
| `split_inclusive(sep)` | Potong tapi **simpan** pemisah di tiap potongan | `split_inclusive("a,b,c", ",")` | `["a,", "b,", "c"]` |
| `rsplit(sep)` | Potong dari **kanan** (urutan hasil terbalik) | `rsplit("a,b,c", ",")` | `["c", "b", "a"]` |
| `rsplit_n(sep, n)` | Potong dari kanan maksimal `n` bagian | `rsplit_n("a,b,c", ",", 2)` | `["c", "a,b"]` |
| `split_once(sep)` | Potong **pertama kali** saja → `Option<(String, String)>` | `split_once("a=b=c", "=")` | `Some(("a", "b=c"))` |
| `rsplit_once(sep)` | Potong **terakhir kali** saja → `Option<(String, String)>` | `rsplit_once("a=b=c", "=")` | `Some(("a=b", "c"))` |
| `split_words()` | Daftar kata (dipisah spasi) | `split_words("hello world foo")` | `["hello", "world", "foo"]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── split — potong berdasarkan pemisah ───
println!("{:?}", Shift::string("a,b,c").split(",")); // Output: ["a", "b", "c"]

// ─── split_n — potong dengan batas ───
println!("{:?}", Shift::string("a,b,c").split_n(",", 2)); // Output: ["a", "b,c"]

// ─── split_groups — potong per spasi ───
println!("{:?}", Shift::string("hello nama hello").split_groups()); // Output: ["hello", "nama", "hello"]

// ─── lines — potong per baris ───
println!("{:?}", Shift::string("a\nb\nc").lines()); // Output: ["a", "b", "c"]

// ─── chars — karakter sebagai Vec ───
println!("{:?}", Shift::string("abc").chars()); // Output: ['a', 'b', 'c']

// ─── split_sentences — potong per kalimat ───
println!("{:?}", Shift::string("Hello. World! Test?").split_sentences()); // Output: ["Hello.", "World!", "Test?"]

// ─── split_paragraphs — potong per paragraf ───
println!("{:?}", Shift::string("a\n\nb\n\nc").split_paragraphs()); // Output: ["a", "b", "c"]

// ─── split_camelcase — pisah camelCase ───
println!("{:?}", Shift::string("camelCase").split_camelcase()); // Output: ["camel", "Case"]

// ─── split_inclusive — potong dengan pemisah ikut ───
println!("{:?}", Shift::string("a,b,c").split_inclusive(",")); // Output: ["a,", "b,", "c"]

// ─── rsplit — potong dari kanan ───
println!("{:?}", Shift::string("a,b,c").rsplit(",")); // Output: ["c", "b", "a"]

// ─── rsplit_n — potong dari kanan dengan batas ───
println!("{:?}", Shift::string("a,b,c").rsplit_n(",", 2)); // Output: ["c", "a,b"]

// ─── split_once — potong pertama kali ───
println!("{:?}", Shift::string("a=b=c").split_once("=")); // Output: Some(("a", "b=c"))

// ─── rsplit_once — potong terakhir kali ───
println!("{:?}", Shift::string("a=b=c").rsplit_once("=")); // Output: Some(("a=b", "c"))

// ─── split_words — daftar kata ───
println!("{:?}", Shift::string("hello world foo").split_words()); // Output: ["hello", "world", "foo"]
```

---

### 6. Index & Position — Cari Posisi

**Untuk apa?** Mengetahui posisi suatu pola dalam string (indeks byte), cek kemunculan, dan ambil semua posisi. Ada 10 method. Perhatikan: `nth_index_of(pattern, n)` bersifat **1-indexed** (n=1 berarti kemunculan pertama), berbeda dengan `nth_index` pada array yang 0-indexed.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `index_of(pattern)` | Posisi **pertama** `pattern` (indeks byte) | `index_of("hello world", "world")` | `Some(6)` |
| `last_index_of(pattern)` | Posisi **terakhir** `pattern` | `last_index_of("hello hello", "hello")` | `Some(6)` |
| `nth_index_of(pattern, n)` | Posisi kemunculan **ke-n** (n dimulai dari 1) | `nth_index_of("a a a", "a", 2)` | `Some(2)` |
| `word_index(word)` | Urutan kata **ke berapa** (0-indexed, dipisah spasi) | `word_index("hello nama hello", "nama")` | `Some(1)` |
| `contains(pattern)` | Apakah string mengandung `pattern`? | `contains("hello world", "world")` | `true` |
| `starts_with(pattern)` | Apakah diawali `pattern`? | `starts_with("hello world", "hello")` | `true` |
| `ends_with(pattern)` | Apakah diakhiri `pattern`? | `ends_with("hello world", "world")` | `true` |
| `positions_of(pattern)` | **Semua** posisi `pattern` | `positions_of("a a a", "a")` | `[0, 2, 4]` |
| `ranges_of(pattern)` | **Semua** rentang byte `pattern` | `ranges_of("a a a", "a")` | `[0..1, 2..3, 4..5]` |
| `match_indices(pattern)` | Pasangan (posisi, teks) setiap kecocokan | `match_indices("aba", "a")` | `[(0, "a"), (2, "a")]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── index_of — posisi pertama pola ───
println!("{:?}", Shift::string("hello world").index_of("world")); // Output: Some(6)

// ─── last_index_of — posisi terakhir pola ───
println!("{:?}", Shift::string("hello hello").last_index_of("hello")); // Output: Some(6)

// ─── nth_index_of — posisi kemunculan ke-n ───
println!("{:?}", Shift::string("a a a").nth_index_of("a", 2)); // Output: Some(2)

// ─── word_index — urutan kata ke berapa ───
println!("{:?}", Shift::string("hello nama hello").word_index("nama")); // Output: Some(1)

// ─── contains — cek mengandung pola ───
println!("{:?}", Shift::string("hello world").contains("world")); // Output: true

// ─── starts_with — cek diawali pola ───
println!("{:?}", Shift::string("hello world").starts_with("hello")); // Output: true

// ─── ends_with — cek diakhiri pola ───
println!("{:?}", Shift::string("hello world").ends_with("world")); // Output: true

// ─── positions_of — semua posisi pola ───
println!("{:?}", Shift::string("a a a").positions_of("a")); // Output: [0, 2, 4]

// ─── ranges_of — semua rentang byte pola ───
println!("{:?}", Shift::string("a a a").ranges_of("a")); // Output: [0..1, 2..3, 4..5]

// ─── match_indices — posisi dan teks yang cocok ───
println!("{:?}", Shift::string("aba").match_indices("a")); // Output: [(0, "a"), (2, "a")]
```

### 7. Find & Search — Cari dengan Detail

**Untuk apa?** Mencari pola dengan informasi lengkap berupa objek `Match`. Ada 5 method inti (plus 3 method regex `find_pattern`, `find_all_pattern`, `capture_groups` yang butuh fitur `regex`). Struct `Match` berisi `start` (posisi awal byte), `end` (posisi akhir byte), dan `text` (teks yang cocok). Debug print-nya berbentuk `Match { start: 6, end: 11, text: "world" }`.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `find(pattern)` | Cari pola **pertama** → `Option<Match>` | `find("hello world", "world")` | `Some(Match { start: 6, end: 11, text: "world" })` |
| `find_all(pattern)` | Cari **semua** pola → `Vec<Match>` | `find_all("a a a", "a")` | `[Match { start: 0, end: 1, text: "a" }, Match { start: 2, end: 3, text: "a" }, Match { start: 4, end: 5, text: "a" }]` |
| `find_nth(pattern, n)` | Cari pola **ke-n** (0-indexed) → `Option<Match>` | `find_nth("a a a", "a", 2)` | `Some(Match { start: 2, end: 3, text: "a" })` |
| `find_from_end(pattern)` | Cari pola dari **belakang** → `Option<Match>` | `find_from_end("hello hello", "hello")` | `Some(Match { start: 6, end: 11, text: "hello" })` |
| `find_between(l, r)` | Cari semua teks di antara penanda `l` dan `r` | `find_between("x(hello)y(world)z", "(", ")")` | `["hello", "world"]` |
| `find_pattern(re)` | Cari kecocokan **regex** pertama (butuh fitur `regex`) | `find_pattern("hello 123 world", "\\d+")` | `Some(Match { start: 6, end: 9, text: "123" })` |
| `find_all_pattern(re)` | Cari **semua** kecocokan **regex** (butuh fitur `regex`) | `find_all_pattern("a1 b2 c3", "\\d")` | `[Match { start: 1, end: 2, text: "1" }, Match { start: 4, end: 5, text: "2" }, Match { start: 7, end: 8, text: "3" }]` |
| `capture_groups(re)` | Ambil grup tangkap regex (butuh fitur `regex`) | `capture_groups("hello:world", "(\\w+):(\\w+)")` | `[["hello:world", "hello", "world"]]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── find — cari pola pertama ───
println!("{:?}", Shift::string("hello world").find("world")); // Output: Some(Match { start: 6, end: 11, text: "world" })

// ─── find_all — cari semua pola ───
println!("{:?}", Shift::string("a a a").find_all("a")); // Output: [Match { start: 0, end: 1, text: "a" }, Match { start: 2, end: 3, text: "a" }, Match { start: 4, end: 5, text: "a" }]

// ─── find_nth — cari pola ke-n ───
println!("{:?}", Shift::string("a a a").find_nth("a", 2)); // Output: Some(Match { start: 2, end: 3, text: "a" })

// ─── find_from_end — cari dari belakang ───
println!("{:?}", Shift::string("hello hello").find_from_end("hello")); // Output: Some(Match { start: 6, end: 11, text: "hello" })

// ─── find_between — cari teks di antara penanda ───
println!("{:?}", Shift::string("x(hello)y(world)z").find_between("(", ")")); // Output: ["hello", "world"]

// ─── find_pattern — cari kecocokan regex ───
println!("{:?}", Shift::string("hello 123 world").find_pattern(r"\d+")); // Output: Some(Match { start: 6, end: 9, text: "123" })

// ─── find_all_pattern — semua kecocokan regex ───
println!("{:?}", Shift::string("a1 b2 c3").find_all_pattern(r"\d")); // Output: [Match { start: 1, end: 2, text: "1" }, Match { start: 4, end: 5, text: "2" }, Match { start: 7, end: 8, text: "3" }]

// ─── capture_groups — ambil grup tangkap regex ───
println!("{:?}", Shift::string("hello:world").capture_groups(r"(\w+):(\w+)")); // Output: [["hello:world", "hello", "world"]]
```

---

### 8. Matching — Cocokkan String

**Untuk apa?** Mengecek apakah string cocok dengan satu pola, sekumpulan pola, glob, wildcard, atau semua kata dalam daftar. Ada 10 method inti (plus `matches_pattern` berbasis regex yang butuh fitur `regex`). Berguna untuk filter, validasi input, dan routing.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `matches_any(patterns)` | Cocok dengan **salah satu** pola sebagai substring? | `matches_any("hello world", ["hello", "x"])` | `true` |
| `matches_all(patterns)` | Cocok dengan **semua** pola sebagai substring? | `matches_all("hello world", ["hello", "world"])` | `true` |
| `match_word(word)` | Apakah ada kata yang **tepat sama** (dipisah spasi)? | `match_word("hello world", "hello")` | `true` |
| `match_any_word(words)` | Apakah ada **salah satu** kata yang tepat sama? | `match_any_word("hello world", ["world", "x"])` | `true` |
| `matches_glob(pattern)` | Cocok dengan pola **glob** (`*` = banyak, `?` = satu karakter) | `matches_glob("hello.rs", "*.rs")` | `true` |
| `matches_wildcard(pattern)` | Cocok dengan pola **wildcard** (`*` = banyak karakter) | `matches_wildcard("test.rs", "*.rs")` | `true` |
| `matches_none(patterns)` | Tidak cocok dengan **semua** pola? | `matches_none("hello world", ["x", "y"])` | `true` |
| `matches_exact(other)` | Seluruh string **persis sama** dengan `other`? | `matches_exact("hello", "hello")` | `true` |
| `matches_all_words(words)` | Mengandung **semua** kata dalam daftar? | `matches_all_words("hello world foo", ["hello", "world"])` | `true` |
| `matches_any_prefix(prefixes)` | Diawali **salah satu** awalan? | `matches_any_prefix("hello world", ["he", "x"])` | `true` |
| `matches_pattern(re)` | Cocok dengan pola **regex** (butuh fitur `regex`) | `matches_pattern("hello123", "^[a-z]+\\d+$")` | `true` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── matches_any — cocok dengan salah satu pola ───
println!("{:?}", Shift::string("hello world").matches_any(&["hello", "x"])); // Output: true

// ─── matches_all — cocok dengan semua pola ───
println!("{:?}", Shift::string("hello world").matches_all(&["hello", "world"])); // Output: true

// ─── match_word — kata yang tepat sama ───
println!("{:?}", Shift::string("hello world").match_word("hello")); // Output: true

// ─── match_any_word — salah satu kata tepat sama ───
println!("{:?}", Shift::string("hello world").match_any_word(&["world", "x"])); // Output: true

// ─── matches_glob — cocok dengan pola glob ───
println!("{:?}", Shift::string("hello.rs").matches_glob("*.rs")); // Output: true

// ─── matches_wildcard — cocok dengan pola wildcard ───
println!("{:?}", Shift::string("test.rs").matches_wildcard("*.rs")); // Output: true

// ─── matches_none — tidak cocok dengan semua pola ───
println!("{:?}", Shift::string("hello world").matches_none(&["x", "y"])); // Output: true

// ─── matches_exact — seluruh string sama persis ───
println!("{:?}", Shift::string("hello").matches_exact("hello")); // Output: true

// ─── matches_all_words — mengandung semua kata ───
println!("{:?}", Shift::string("hello world foo").matches_all_words(&["hello", "world"])); // Output: true

// ─── matches_any_prefix — diawali salah satu awalan ───
println!("{:?}", Shift::string("hello world").matches_any_prefix(&["he", "x"])); // Output: true

// ─── matches_pattern — cocok dengan regex ───
println!("{:?}", Shift::string("hello123").matches_pattern(r"^[a-z]+\d+$")); // Output: true
```

### 9. Count — Hitung Sesuatu

**Untuk apa?** Menghitung berbagai aspek dari string: kemunculan pola, jumlah kata, baris, karakter, byte, kalimat, paragraf, hingga karakter per kategori (vokal, konsonan, digit, huruf, spesial). Ada 19 method. `count_chars()` menghitung karakter Unicode, sedangkan `count_bytes()` menghitung byte UTF-8 (bisa berbeda untuk teks non-ASCII).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `count(pattern)` | Hitung berapa kali `pattern` muncul | `count("hello hello", "hello")` | `2` |
| `count_words()` | Hitung jumlah kata (dipisah spasi) | `count_words("hello world foo")` | `3` |
| `count_lines()` | Hitung jumlah baris | `count_lines("a\nb\nc")` | `3` |
| `count_chars()` | Hitung jumlah karakter (Unicode) | `count_chars("hello")` | `5` |
| `count_bytes()` | Hitung jumlah byte (UTF-8) | `count_bytes("hello")` | `5` |
| `len()` | Alias `count_bytes` (panjang byte) | `len("hello")` | `5` |
| `is_empty()` | Apakah string kosong? | `is_empty("")` | `true` |
| `count_vowels()` | Hitung vokal (a, i, u, e, o) | `count_vowels("hello")` | `2` |
| `count_consonants()` | Hitung konsonan | `count_consonants("hello")` | `3` |
| `count_sentences()` | Hitung jumlah kalimat (`.`/`!`/`?`) | `count_sentences("Hello. World!")` | `2` |
| `count_paragraphs()` | Hitung jumlah paragraf (baris kosong) | `count_paragraphs("a\n\nb\n\nc")` | `3` |
| `count_tabs()` | Hitung jumlah tab | `count_tabs("a\tb\tc")` | `2` |
| `count_spaces()` | Hitung jumlah spasi | `count_spaces("a b c")` | `2` |
| `count_newlines()` | Hitung jumlah newline | `count_newlines("a\nb\nc\n")` | `3` |
| `count_uppercase()` | Hitung huruf kapital | `count_uppercase("Hello World")` | `2` |
| `count_lowercase()` | Hitung huruf kecil | `count_lowercase("Hello World")` | `8` |
| `count_digits()` | Hitung digit (0-9) | `count_digits("abc123def456")` | `6` |
| `count_letters()` | Hitung huruf (A-Z, a-z) | `count_letters("abc123")` | `3` |
| `count_special()` | Hitung karakter khusus (bukan huruf/angka/spasi) | `count_special("hello!@#")` | `3` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── count — hitung kemunculan pola ───
println!("{:?}", Shift::string("hello hello").count("hello")); // Output: 2

// ─── count_words — jumlah kata ───
println!("{:?}", Shift::string("hello world foo").count_words()); // Output: 3

// ─── count_lines — jumlah baris ───
println!("{:?}", Shift::string("a\nb\nc").count_lines()); // Output: 3

// ─── count_chars — jumlah karakter ───
println!("{:?}", Shift::string("hello").count_chars()); // Output: 5

// ─── count_bytes — jumlah byte ───
println!("{:?}", Shift::string("hello").count_bytes()); // Output: 5

// ─── len — panjang byte ───
println!("{:?}", Shift::string("hello").len()); // Output: 5

// ─── is_empty — cek string kosong ───
println!("{:?}", Shift::string("").is_empty()); // Output: true

// ─── count_vowels — jumlah vokal ───
println!("{:?}", Shift::string("hello").count_vowels()); // Output: 2

// ─── count_consonants — jumlah konsonan ───
println!("{:?}", Shift::string("hello").count_consonants()); // Output: 3

// ─── count_sentences — jumlah kalimat ───
println!("{:?}", Shift::string("Hello. World!").count_sentences()); // Output: 2

// ─── count_paragraphs — jumlah paragraf ───
println!("{:?}", Shift::string("a\n\nb\n\nc").count_paragraphs()); // Output: 3

// ─── count_tabs — jumlah tab ───
println!("{:?}", Shift::string("a\tb\tc").count_tabs()); // Output: 2

// ─── count_spaces — jumlah spasi ───
println!("{:?}", Shift::string("a b c").count_spaces()); // Output: 2

// ─── count_newlines — jumlah newline ───
println!("{:?}", Shift::string("a\nb\nc\n").count_newlines()); // Output: 3

// ─── count_uppercase — jumlah huruf kapital ───
println!("{:?}", Shift::string("Hello World").count_uppercase()); // Output: 2

// ─── count_lowercase — jumlah huruf kecil ───
println!("{:?}", Shift::string("Hello World").count_lowercase()); // Output: 8

// ─── count_digits — jumlah digit ───
println!("{:?}", Shift::string("abc123def456").count_digits()); // Output: 6

// ─── count_letters — jumlah huruf ───
println!("{:?}", Shift::string("abc123").count_letters()); // Output: 3

// ─── count_special — jumlah karakter khusus ───
println!("{:?}", Shift::string("hello!@#").count_special()); // Output: 3
```

---

### 10. Transform — Ubah Bentuk String

**Untuk apa?** Operasi transformasi umum pada string: membalik, mengulang, menyisipkan, menghapus, memotong, memadatkan spasi, mengurutkan karakter, mengambil/membuang bagian, hingga mengisi karakter. Ada 23 method. Catatan: `shuffle()` menghasilkan urutan acak, jadi outputnya non-deterministik.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `reverse()` | Balik urutan karakter | `reverse("hello")` | `"olleh"` |
| `repeat(n)` | Ulang string sebanyak `n` kali | `repeat("ab", 3)` | `"ababab"` |
| `insert(index, s)` | Sisipkan `s` pada posisi byte `index` | `insert("hello", 2, "XY")` | `"heXYllo"` |
| `remove(start, end)` | Hapus karakter dari `start` sampai `end` | `remove("hello", 1, 4)` | `"ho"` |
| `truncate(max_chars)` | Potong sampai maksimal `max_chars` karakter | `truncate("hello world", 5)` | `"hello"` |
| `chop(n)` | Hapus `n` karakter dari belakang | `chop("hello", 2)` | `"hel"` |
| `extract(start, end)` | Ambil karakter dari `start` sampai `end` | `extract("hello", 1, 4)` | `"ell"` |
| `collapse_spaces()` | Rapikan spasi berlebih jadi satu spasi | `collapse_spaces("hello   world  foo")` | `"hello world foo"` |
| `remove_whitespace()` | Hapus semua spasi | `remove_whitespace("h e l l o")` | `"hello"` |
| `sort_chars()` | Urutkan karakter secara alfabetis | `sort_chars("cba")` | `"abc"` |
| `unique_chars()` | Pertahankan karakter unik sesuai urutan kemunculan | `unique_chars("hello")` | `"helo"` |
| `ellipsis(max_len)` | Potong lalu tambah `...` | `ellipsis("hello world", 8)` | `"hello..."` |
| `remove_non_alphanumeric()` | Hapus semua karakter non huruf/angka | `remove_non_alphanumeric("hello! world?")` | `"hello world"` |
| `remove_non_numeric()` | Hapus semua karakter non digit | `remove_non_numeric("abc123def456")` | `"123456"` |
| `replace_non_alphanumeric(r)` | Ganti karakter non huruf/angka dengan `r` | `replace_non_alphanumeric("a!b@c", "_")` | `"a_b_c"` |
| `shuffle()` | Acak urutan karakter (acak) | `shuffle("abc")` | `"acb"` |
| `take(n)` | Ambil `n` karakter pertama | `take("hello world", 5)` | `"hello"` |
| `take_last(n)` | Ambil `n` karakter terakhir | `take_last("hello world", 5)` | `"world"` |
| `drop(n)` | Buang `n` karakter pertama | `drop("hello", 2)` | `"llo"` |
| `drop_last(n)` | Buang `n` karakter terakhir | `drop_last("hello", 2)` | `"hel"` |
| `fill(ch)` | Isi seluruh string dengan karakter `ch` (panjang tetap) | `fill("hello", '*')` | `"*****"` |
| `set_char_at(index, ch)` | Ubah karakter pada posisi `index` menjadi `ch` | `set_char_at("hello", 1, 'a')` | `"hallo"` |
| `splice(start, end, s)` | Ganti rentang dari `start` sampai `end` dengan `s` | `splice("hello", 1, 4, "XY")` | `"hXYo"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── reverse — balik string ───
println!("{:?}", Shift::string("hello").reverse().build()); // Output: "olleh"

// ─── repeat — ulang string ───
println!("{:?}", Shift::string("ab").repeat(3).build()); // Output: "ababab"

// ─── insert — sisipkan teks ───
println!("{:?}", Shift::string("hello").insert(2, "XY").build()); // Output: "heXYllo"

// ─── remove — hapus rentang ───
println!("{:?}", Shift::string("hello").remove(1, 4).build()); // Output: "ho"

// ─── truncate — potong sampai maksimal n ───
println!("{:?}", Shift::string("hello world").truncate(5).build()); // Output: "hello"

// ─── chop — hapus dari belakang ───
println!("{:?}", Shift::string("hello").chop(2).build()); // Output: "hel"

// ─── extract — ambil rentang ───
println!("{:?}", Shift::string("hello").extract(1, 4).build()); // Output: "ell"

// ─── collapse_spaces — rapikan spasi ───
println!("{:?}", Shift::string("hello   world  foo").collapse_spaces().build()); // Output: "hello world foo"

// ─── remove_whitespace — hapus semua spasi ───
println!("{:?}", Shift::string("h e l l o").remove_whitespace().build()); // Output: "hello"

// ─── sort_chars — urutkan karakter ───
println!("{:?}", Shift::string("cba").sort_chars().build()); // Output: "abc"

// ─── unique_chars — karakter unik ───
println!("{:?}", Shift::string("hello").unique_chars().build()); // Output: "helo"

// ─── ellipsis — potong dengan tanda ... ───
println!("{:?}", Shift::string("hello world").ellipsis(8).build()); // Output: "hello..."

// ─── remove_non_alphanumeric — hapus non huruf/angka ───
println!("{:?}", Shift::string("hello! world?").remove_non_alphanumeric().build()); // Output: "hello world"

// ─── remove_non_numeric — sisakan digit saja ───
println!("{:?}", Shift::string("abc123def456").remove_non_numeric().build()); // Output: "123456"

// ─── replace_non_alphanumeric — ganti non huruf/angka ───
println!("{:?}", Shift::string("a!b@c").replace_non_alphanumeric("_").build()); // Output: "a_b_c"

// ─── shuffle — acak urutan karakter ───
println!("{:?}", Shift::string("abc").shuffle().build()); // Output: "acb" (acak, bisa beda tiap run)

// ─── take — ambil n karakter pertama ───
println!("{:?}", Shift::string("hello world").take(5).build()); // Output: "hello"

// ─── take_last — ambil n karakter terakhir ───
println!("{:?}", Shift::string("hello world").take_last(5).build()); // Output: "world"

// ─── drop — buang n karakter pertama ───
println!("{:?}", Shift::string("hello").drop(2).build()); // Output: "llo"

// ─── drop_last — buang n karakter terakhir ───
println!("{:?}", Shift::string("hello").drop_last(2).build()); // Output: "hel"

// ─── fill — isi seluruh string ───
println!("{:?}", Shift::string("hello").fill('*').build()); // Output: "*****"

// ─── set_char_at — ubah satu karakter ───
println!("{:?}", Shift::string("hello").set_char_at(1, 'a').build()); // Output: "hallo"

// ─── splice — ganti rentang dengan teks ───
println!("{:?}", Shift::string("hello").splice(1, 4, "XY").build()); // Output: "hXYo"
```

### 11. Extract — Ambil Bagian Tertentu

**Untuk apa?** Mengekstrak bagian dari string: teks sebelum/sesudah pola, teks di antara penanda, potongan key=value, hingga angka, email, URL, hashtag, mention, dan kutipan. Ada 16 method. `partition` dan `rpartition` mengembalikan tuple `(String, String, String)` berisi (bagian kiri, pola, bagian kanan).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `before(pattern)` | Ambil teks **sebelum** `pattern` pertama | `before("hello world", " ")` | `"hello"` |
| `after(pattern)` | Ambil teks **setelah** `pattern` pertama | `after("hello world", " ")` | `"world"` |
| `before_last(pattern)` | Ambil teks sebelum `pattern` **terakhir** | `before_last("a/b/c", "/")` | `"a/b"` |
| `after_last(pattern)` | Ambil teks setelah `pattern` **terakhir** | `after_last("a/b/c", "/")` | `"c"` |
| `between(l, r)` | Ambil teks di antara penanda `l` dan `r` pertama | `between("x(hello)y", "(", ")")` | `"hello"` |
| `nth_between(l, r, n)` | Ambil teks di antara penanda **ke-n** (0-indexed) | `nth_between("(a)(b)(c)", "(", ")", 2)` | `"b"` |
| `partition(sep)` | Potong jadi 3 bagian: (kiri, `sep`, kanan) pertama | `partition("hello=world", "=")` | `("hello", "=", "world")` |
| `rpartition(sep)` | Potong dari kanan: (kiri, `sep`, kanan) terakhir | `rpartition("a=b=c", "=")` | `("a=b", "=", "c")` |
| `extract_numbers()` | Ambil semua angka (termasuk desimal) sebagai string | `extract_numbers("abc 123 def 45.6 ghi")` | `["123", "45.6"]` |
| `extract_unique()` | Ambil kata unik sesuai urutan kemunculan | `extract_unique("a b a c b")` | `["a", "b", "c"]` |
| `extract_emails()` | Ambil semua alamat email | `extract_emails("contact user@example.com and admin@test.co.id")` | `["user@example.com", "admin@test.co.id"]` |
| `extract_urls()` | Ambil semua URL | `extract_urls("visit https://example.com and http://test.org")` | `["https://example.com", "http://test.org"]` |
| `extract_hashtags()` | Ambil semua hashtag (tanpa `#`) | `extract_hashtags("#rust #programming lang")` | `["rust", "programming"]` |
| `extract_mentions()` | Ambil semua mention (tanpa `@`) | `extract_mentions("hello @user and @admin")` | `["user", "admin"]` |
| `extract_quoted()` | Ambil semua teks dalam kutipan tunggal/ganda | `extract_quoted("say \"hello\" and 'world'")` | `["hello", "world"]` |
| `grab(index)` | Ambil satu karakter pada posisi `index` | `grab("hello", 1)` | `Some('e')` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── before — teks sebelum pola ───
println!("{:?}", Shift::string("hello world").before(" ").build()); // Output: "hello"

// ─── after — teks setelah pola ───
println!("{:?}", Shift::string("hello world").after(" ").build()); // Output: "world"

// ─── before_last — teks sebelum pola terakhir ───
println!("{:?}", Shift::string("a/b/c").before_last("/").build()); // Output: "a/b"

// ─── after_last — teks setelah pola terakhir ───
println!("{:?}", Shift::string("a/b/c").after_last("/").build()); // Output: "c"

// ─── between — teks di antara penanda ───
println!("{:?}", Shift::string("x(hello)y").between("(", ")").build()); // Output: "hello"

// ─── nth_between — teks di antara penanda ke-n ───
println!("{:?}", Shift::string("(a)(b)(c)").nth_between("(", ")", 2).build()); // Output: "b"

// ─── partition — potong jadi tiga bagian ───
println!("{:?}", Shift::string("hello=world").partition("=")); // Output: ("hello", "=", "world")

// ─── rpartition — potong dari kanan ───
println!("{:?}", Shift::string("a=b=c").rpartition("=")); // Output: ("a=b", "=", "c")

// ─── extract_numbers — ambil semua angka ───
println!("{:?}", Shift::string("abc 123 def 45.6 ghi").extract_numbers()); // Output: ["123", "45.6"]

// ─── extract_unique — ambil kata unik ───
println!("{:?}", Shift::string("a b a c b").extract_unique()); // Output: ["a", "b", "c"]

// ─── extract_emails — ambil semua email ───
println!("{:?}", Shift::string("contact user@example.com and admin@test.co.id").extract_emails()); // Output: ["user@example.com", "admin@test.co.id"]

// ─── extract_urls — ambil semua URL ───
println!("{:?}", Shift::string("visit https://example.com and http://test.org").extract_urls()); // Output: ["https://example.com", "http://test.org"]

// ─── extract_hashtags — ambil hashtag ───
println!("{:?}", Shift::string("#rust #programming lang").extract_hashtags()); // Output: ["rust", "programming"]

// ─── extract_mentions — ambil mention ───
println!("{:?}", Shift::string("hello @user and @admin").extract_mentions()); // Output: ["user", "admin"]

// ─── extract_quoted — ambil teks berkutip ───
println!("{:?}", Shift::string("say \"hello\" and 'world'").extract_quoted()); // Output: ["hello", "world"]

// ─── grab — ambil satu karakter ───
println!("{:?}", Shift::string("hello").grab(1)); // Output: Some('e')
```

---

### 12. Validate — Periksa Sifat String

**Untuk apa?** Memeriksa karakteristik string untuk validasi input: apakah hanya huruf, hanya angka, palindrome, mengandung huruf besar/kecil/digit, atau memenuhi format tertentu (email, URL, JSON, base64, hex, title case). Ada 22 method. Semua mengembalikan `bool`.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `is_alpha()` | Hanya huruf (A-Z, a-z)? | `is_alpha("hello")` | `true` |
| `is_numeric()` | Hanya digit? | `is_numeric("123")` | `true` |
| `is_alphanumeric()` | Hanya huruf dan digit? | `is_alphanumeric("abc123")` | `true` |
| `is_uppercase()` | Semua huruf kapital? | `is_uppercase("HELLO")` | `true` |
| `is_lowercase()` | Semua huruf kecil? | `is_lowercase("hello")` | `true` |
| `is_whitespace()` | Hanya spasi? | `is_whitespace("   ")` | `true` |
| `is_palindrome()` | Terbaca sama dari depan dan belakang? | `is_palindrome("radar")` | `true` |
| `has_upper()` | Mengandung huruf kapital? | `has_upper("Hello")` | `true` |
| `has_lower()` | Mengandung huruf kecil? | `has_lower("Hello")` | `true` |
| `has_digit()` | Mengandung digit? | `has_digit("abc123")` | `true` |
| `has_whitespace()` | Mengandung spasi? | `has_whitespace("a b")` | `true` |
| `has_special()` | Mengandung karakter khusus? | `has_special("hello!")` | `true` |
| `is_ascii()` | Semua karakter ASCII? | `is_ascii("hello")` | `true` |
| `is_title_case()` | Format judul (tiap kata kapital)? | `is_title_case("Hello World")` | `true` |
| `is_sentence()` | Format kalimat (kapital di awal)? | `is_sentence("Hello world.")` | `true` |
| `is_hex()` | Hanya karakter heksadesimal? | `is_hex("A1B2")` | `true` |
| `is_email()` | Format email valid? | `is_email("user@example.com")` | `true` |
| `is_url()` | Format URL valid? | `is_url("https://example.com")` | `true` |
| `is_json()` | JSON valid? | `is_json("{\"key\": \"value\"}")` | `true` |
| `is_base64()` | Base64 valid? | `is_base64("SGVsbG8=")` | `true` |
| `has_tabs()` | Mengandung tab? | `has_tabs("a\tb")` | `true` |
| `has_newlines()` | Mengandung newline? | `has_newlines("a\nb")` | `true` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── is_alpha — hanya huruf ───
println!("{:?}", Shift::string("hello").is_alpha()); // Output: true

// ─── is_numeric — hanya digit ───
println!("{:?}", Shift::string("123").is_numeric()); // Output: true

// ─── is_alphanumeric — huruf dan digit ───
println!("{:?}", Shift::string("abc123").is_alphanumeric()); // Output: true

// ─── is_uppercase — semua kapital ───
println!("{:?}", Shift::string("HELLO").is_uppercase()); // Output: true

// ─── is_lowercase — semua kecil ───
println!("{:?}", Shift::string("hello").is_lowercase()); // Output: true

// ─── is_whitespace — hanya spasi ───
println!("{:?}", Shift::string("   ").is_whitespace()); // Output: true

// ─── is_palindrome — palindrome ───
println!("{:?}", Shift::string("radar").is_palindrome()); // Output: true

// ─── has_upper — mengandung kapital ───
println!("{:?}", Shift::string("Hello").has_upper()); // Output: true

// ─── has_lower — mengandung kecil ───
println!("{:?}", Shift::string("Hello").has_lower()); // Output: true

// ─── has_digit — mengandung digit ───
println!("{:?}", Shift::string("abc123").has_digit()); // Output: true

// ─── has_whitespace — mengandung spasi ───
println!("{:?}", Shift::string("a b").has_whitespace()); // Output: true

// ─── has_special — mengandung karakter khusus ───
println!("{:?}", Shift::string("hello!").has_special()); // Output: true

// ─── is_ascii — semua ASCII ───
println!("{:?}", Shift::string("hello").is_ascii()); // Output: true

// ─── is_title_case — format judul ───
println!("{:?}", Shift::string("Hello World").is_title_case()); // Output: true

// ─── is_sentence — format kalimat ───
println!("{:?}", Shift::string("Hello world.").is_sentence()); // Output: true

// ─── is_hex — heksadesimal ───
println!("{:?}", Shift::string("A1B2").is_hex()); // Output: true

// ─── is_email — email valid ───
println!("{:?}", Shift::string("user@example.com").is_email()); // Output: true

// ─── is_url — URL valid ───
println!("{:?}", Shift::string("https://example.com").is_url()); // Output: true

// ─── is_json — JSON valid ───
println!("{:?}", Shift::string("{\"key\": \"value\"}").is_json()); // Output: true

// ─── is_base64 — base64 valid ───
println!("{:?}", Shift::string("SGVsbG8=").is_base64()); // Output: true

// ─── has_tabs — mengandung tab ───
println!("{:?}", Shift::string("a\tb").has_tabs()); // Output: true

// ─── has_newlines — mengandung newline ───
println!("{:?}", Shift::string("a\nb").has_newlines()); // Output: true
```

### 13. Escape — Aman untuk URL/HTML

**Untuk apa?** Mengamankan string agar aman ditempatkan di URL, HTML, JSON, atau debug output (mencegah error parsing dan XSS). Ada 13 method: encoding/decoding URL, escape HTML, escape debug/default/unicode, escape kutipan, hingga escape gabungan dan kebalikannya.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `url_encode()` | Encode untuk URL (spasi jadi `%20`) | `url_encode("hello world")` | `"hello%20world"` |
| `url_decode()` | Decode dari URL | `url_decode("hello%20world")` | `"hello world"` |
| `html_escape()` | Escape karakter HTML (`<` → `&lt;`, `"` → `&quot;`, `'` → `&#x27;`) | `html_escape("<tag>\"it's\"</tag>")` | `"&lt;tag&gt;&quot;it&#x27;s&quot;&lt;/tag&gt;"` |
| `html_unescape()` | Balik dari escape HTML | `html_unescape("&lt;tag&gt;")` | `"<tag>"` |
| `escape_debug()` | Escape seperti `{:?}` (`\n` jadi `\\n`) | `escape_debug("hello\nworld")` | `"hello\\nworld"` |
| `escape_default()` | Escape standar Rust (`\t` jadi `\\t`) | `escape_default("hello\tworld")` | `"hello\\tworld"` |
| `escape_unicode()` | Escape ke notasi unicode (`♥` jadi `\\u{2665}`) | `escape_unicode("a\u{2665}b")` | `"a\\u{2665}b"` |
| `escape_json()` | Escape string agar aman untuk JSON | `escape_json("hello\n\"world\"")` | `"hello\\n\\\"world\\\""` |
| `escape_single_quotes()` | Escape kutip tunggal (`'` → `\\'`) | `escape_single_quotes("it's")` | `"it\\'s"` |
| `escape_double_quotes()` | Escape kutip ganda (`"` → `\\"`) | `escape_double_quotes("say \"hi\"")` | `"say \\\"hi\\\""` |
| `escape_control()` | Escape karakter kontrol (`\0` → `\\x00`) | `escape_control("a\x00b")` | `"a\\x00b"` |
| `escape_all()` | Escape semua: kutip tunggal, kutip ganda, dan newline | `escape_all("a'b\"c\nd")` | `"a\\'b\\\"c\\nd"` |
| `unescape_all()` | Balik dari `escape_all` | `unescape_all("a\\'b\\\"c\\nd")` | `"a'b\"c\nd"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── url_encode — encode untuk URL ───
println!("{:?}", Shift::string("hello world").url_encode().build()); // Output: "hello%20world"

// ─── url_decode — decode dari URL ───
println!("{:?}", Shift::string("hello%20world").url_decode().build()); // Output: "hello world"

// ─── html_escape — escape karakter HTML ───
println!("{:?}", Shift::string("<tag>\"it's\"</tag>").html_escape().build()); // Output: "&lt;tag&gt;&quot;it&#x27;s&quot;&lt;/tag&gt;"

// ─── html_unescape — balik dari escape HTML ───
println!("{:?}", Shift::string("&lt;tag&gt;").html_unescape().build()); // Output: "<tag>"

// ─── escape_debug — escape gaya debug ───
println!("{:?}", Shift::string("hello\nworld").escape_debug().build()); // Output: "hello\\nworld"

// ─── escape_default — escape standar Rust ───
println!("{:?}", Shift::string("hello\tworld").escape_default().build()); // Output: "hello\\tworld"

// ─── escape_unicode — escape ke notasi unicode ───
println!("{:?}", Shift::string("a\u{2665}b").escape_unicode().build()); // Output: "a\\u{2665}b"

// ─── escape_json — escape untuk JSON ───
println!("{:?}", Shift::string("hello\n\"world\"").escape_json().build()); // Output: "hello\\n\\\"world\\\""

// ─── escape_single_quotes — escape kutip tunggal ───
println!("{:?}", Shift::string("it's").escape_single_quotes().build()); // Output: "it\\'s"

// ─── escape_double_quotes — escape kutip ganda ───
println!("{:?}", Shift::string("say \"hi\"").escape_double_quotes().build()); // Output: "say \\\"hi\\\""

// ─── escape_control — escape karakter kontrol ───
println!("{:?}", Shift::string("a\x00b").escape_control().build()); // Output: "a\\x00b"

// ─── escape_all — escape semua karakter ───
println!("{:?}", Shift::string("a'b\"c\nd").escape_all().build()); // Output: "a\\'b\\\"c\\nd"

// ─── unescape_all — balik dari escape_all ───
println!("{:?}", Shift::string("a\\'b\\\"c\\nd").unescape_all().build()); // Output: "a'b\"c\nd"
```

---

### 14. Mask — Sembunyikan Data Sensitif

**Untuk apa?** Menyembunyikan sebagian atau seluruh data sensitif seperti nomor kartu, email, dan nomor telepon agar aman ditampilkan ke publik. Ada 7 method. Semua menggunakan karakter `*` sebagai penutup.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `mask_all()` | Ganti **semua** karakter dengan `*` | `mask_all("hello")` | `"*****"` |
| `mask_from(start)` | Mask mulai dari posisi byte `start` | `mask_from("hello", 2)` | `"he***"` |
| `mask_keep_start(n)` | Biarkan `n` karakter pertama tetap terlihat | `mask_keep_start("hello", 2)` | `"he***"` |
| `mask_keep_end(n)` | Biarkan `n` karakter terakhir tetap terlihat | `mask_keep_end("hello", 2)` | `"***lo"` |
| `mask_keep_both(start, end)` | Biarkan `start` karakter awal dan `end` karakter akhir | `mask_keep_both("hello", 1, 1)` | `"h***o"` |
| `mask_email()` | Mask username email, pertahankan domain | `mask_email("user@example.com")` | `"u***@example.com"` |
| `mask_phone()` | Mask nomor telepon dengan pola `***-***-XXXX` | `mask_phone("08123456789")` | `"***-***-6789"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── mask_all — sembunyikan semua ───
println!("{:?}", Shift::string("hello").mask_all().build()); // Output: "*****"

// ─── mask_from — mask dari posisi tertentu ───
println!("{:?}", Shift::string("hello").mask_from(2).build()); // Output: "he***"

// ─── mask_keep_start — biarkan n awal terlihat ───
println!("{:?}", Shift::string("hello").mask_keep_start(2).build()); // Output: "he***"

// ─── mask_keep_end — biarkan n akhir terlihat ───
println!("{:?}", Shift::string("hello").mask_keep_end(2).build()); // Output: "***lo"

// ─── mask_keep_both — biarkan awal dan akhir terlihat ───
println!("{:?}", Shift::string("hello").mask_keep_both(1, 1).build()); // Output: "h***o"

// ─── mask_email — mask username email ───
println!("{:?}", Shift::string("user@example.com").mask_email().build()); // Output: "u***@example.com"

// ─── mask_phone — mask nomor telepon ───
println!("{:?}", Shift::string("08123456789").mask_phone().build()); // Output: "***-***-6789"
```

### 15. Similarity — Seberapa Mirip Dua String?

**Untuk apa?** Membandingkan dua string untuk mengetahui seberapa mirip mereka. Berguna untuk koreksi ejaan, deteksi duplikat, pencarian fuzzy, atau plagiarism check. Ada 17 method: dari edit distance (Levenshtein, Damerau-Levenshtein, Hamming), similarity berbasis bigram/set (Jaro, Jaro-Winkler, Sorensen-Dice, Cosine, Jaccard, Overlap, Tversky), hingga perbandingan kata dan awalan/akhiran bersama.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `levenshtein(other)` | Edit distance minimal (insert/delete/replace) | `levenshtein("kitten", "sitting")` | `3` |
| `hamming(other)` | Jumlah posisi berbeda (harus sama panjang) → `Option<usize>` | `hamming("abc", "abd")` | `Some(1)` |
| `damerau_levenshtein(other)` | Edit distance + transposisi | `damerau_levenshtein("ab", "ba")` | `1` |
| `jaro(other)` | Jaro similarity 0.0–1.0 | `jaro("martha", "marhta")` | `0.9444444444444445` |
| `jaro_winkler(other)` | Jaro + bonus prefix yang sama | `jaro_winkler("martha", "marhta")` | `0.9611111111111111` |
| `sorensen_dice(other)` | Similarity berbasis bigram 0.0–1.0 | `sorensen_dice("hello", "hello")` | `1.0` |
| `cosine_similarity(other)` | Similarity vektor frekuensi bigram 0.0–1.0 | `cosine_similarity("hello", "hello")` | `1.0` |
| `jaccard(other)` | Irisan / gabungan set huruf unik | `jaccard("abc", "abd")` | `0.5` |
| `overlap(other)` | Irisan / panjang set terkecil | `overlap("abc", "abd")` | `0.6666666666666666` |
| `tversky(other, α, β)` | Similarity asimetris dengan bobot α (A) dan β (B) | `tversky("abc", "abc", 1.0, 1.0)` | `1.0` |
| `longest_common_prefix(other)` | Panjang awalan bersama (usize) | `longest_common_prefix("abcdef", "abcxyz")` | `3` |
| `longest_common_suffix(other)` | Panjang akhiran bersama (usize) | `longest_common_suffix("abcdef", "xyzdef")` | `3` |
| `similar_words(other)` | Rasio kata yang sama terhadap total kata | `similar_words("hello world foo", "hello world bar")` | `0.5` |
| `similarity(other)` | Normalized Levenshtein 0.0–1.0 | `similarity("hello", "hallo")` | `0.8` |
| `normalized_similarity(other)` | Normalized Damerau-Levenshtein 0.0–1.0 | `normalized_similarity("hello", "hallo")` | `0.8` |
| `contains_any(words)` | Mengandung salah satu kata? | `contains_any("hello world", ["hello", "x"])` | `true` |
| `contains_all(words)` | Mengandung semua kata? | `contains_all("hello world", ["hello", "world"])` | `true` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── levenshtein — edit distance ───
println!("{:?}", Shift::string("kitten").levenshtein("sitting")); // Output: 3

// ─── hamming — perbedaan posisi ───
println!("{:?}", Shift::string("abc").hamming("abd")); // Output: Some(1)

// ─── damerau_levenshtein — edit distance + transposisi ───
println!("{:?}", Shift::string("ab").damerau_levenshtein("ba")); // Output: 1

// ─── jaro — jaro similarity ───
println!("{:?}", Shift::string("martha").jaro("marhta")); // Output: 0.9444444444444445

// ─── jaro_winkler — jaro + bonus prefix ───
println!("{:?}", Shift::string("martha").jaro_winkler("marhta")); // Output: 0.9611111111111111

// ─── sorensen_dice — bigram overlap ───
println!("{:?}", Shift::string("hello").sorensen_dice("hello")); // Output: 1.0

// ─── cosine_similarity — vektor bigram ───
println!("{:?}", Shift::string("hello").cosine_similarity("hello")); // Output: 1.0

// ─── jaccard — irisan / gabungan set huruf ───
println!("{:?}", Shift::string("abc").jaccard("abd")); // Output: 0.5

// ─── overlap — irisan / set terkecil ───
println!("{:?}", Shift::string("abc").overlap("abd")); // Output: 0.6666666666666666

// ─── tversky — similarity asimetris ───
println!("{:?}", Shift::string("abc").tversky("abc", 1.0, 1.0)); // Output: 1.0

// ─── longest_common_prefix — panjang awalan bersama ───
println!("{:?}", Shift::string("abcdef").longest_common_prefix("abcxyz")); // Output: 3

// ─── longest_common_suffix — panjang akhiran bersama ───
println!("{:?}", Shift::string("abcdef").longest_common_suffix("xyzdef")); // Output: 3

// ─── similar_words — rasio kata yang sama ───
println!("{:?}", Shift::string("hello world foo").similar_words("hello world bar")); // Output: 0.5

// ─── similarity — normalized levenshtein ───
println!("{:?}", Shift::string("hello").similarity("hallo")); // Output: 0.8

// ─── normalized_similarity — normalized damerau-levenshtein ───
println!("{:?}", Shift::string("hello").normalized_similarity("hallo")); // Output: 0.8

// ─── contains_any — mengandung salah satu kata ───
println!("{:?}", Shift::string("hello world").contains_any(&["hello", "x"])); // Output: true

// ─── contains_all — mengandung semua kata ───
println!("{:?}", Shift::string("hello world").contains_all(&["hello", "world"])); // Output: true
```

---

### 16. Wrap — Atur Tata Letak Teks

**Untuk apa?** Mengatur tampilan teks: wrapping otomatis, indentasi, dedentasi, dan perataan kiri/kanan/tengah sampai lebar tertentu. Ada 6 method.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `word_wrap(width)` | Pindah baris otomatis pada lebar `width` (tidak memotong kata) | `word_wrap("hello world foo bar", 10)` | `"hello\nworld foo\nbar"` |
| `indent(n)` | Tambah `n` spasi di awal setiap baris | `indent("hello\nworld", 2)` | `"  hello\n  world"` |
| `dedent()` | Hapus indentasi bersama di setiap baris | `dedent("  hello\n  world")` | `"hello\nworld"` |
| `align_left(w, pad)` | Rata kiri sampai lebar `w` (isi sisa dengan `pad`) | `align_left("hi", 5, ".")` | `"hi..."` |
| `align_right(w, pad)` | Rata kanan sampai lebar `w` | `align_right("hi", 5, ".")` | `"...hi"` |
| `align_center(w, pad)` | Rata tengah sampai lebar `w` (sisa ganjil ditaruh kanan) | `align_center("hi", 5, ".")` | `".hi.."` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── word_wrap — pindah baris otomatis ───
println!("{:?}", Shift::string("hello world foo bar").word_wrap(10).build()); // Output: "hello\nworld foo\nbar"

// ─── indent — tambah spasi per baris ───
println!("{:?}", Shift::string("hello\nworld").indent(2).build()); // Output: "  hello\n  world"

// ─── dedent — hapus indentasi bersama ───
println!("{:?}", Shift::string("  hello\n  world").dedent().build()); // Output: "hello\nworld"

// ─── align_left — rata kiri ───
println!("{:?}", Shift::string("hi").align_left(5, ".").build()); // Output: "hi..."

// ─── align_right — rata kanan ───
println!("{:?}", Shift::string("hi").align_right(5, ".").build()); // Output: "...hi"

// ─── align_center — rata tengah ───
println!("{:?}", Shift::string("hi").align_center(5, ".").build()); // Output: ".hi.."
```

### 17. Path — Urusan Path File

**Untuk apa?** Memanipulasi path file/direktori: mengambil ekstensi, nama file, direktori, menormalkan separator, dan mengubah gaya path (unix vs windows). Ada 6 method.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `extension()` | Ambil ekstensi file (tanpa titik) | `extension("file.rs")` | `"rs"` |
| `basename()` | Ambil nama file dari path | `basename("/home/user/file.rs")` | `"file.rs"` |
| `dirname()` | Ambil direktori dari path | `dirname("/home/user/file.rs")` | `"/home/user"` |
| `normalize_path()` | Normalisasi path (backslash → slash) | `normalize_path("a\\b\\c")` | `"a/b/c"` |
| `to_unix_path()` | Ubah backslash menjadi slash | `to_unix_path("a\\b\\c")` | `"a/b/c"` |
| `to_windows_path()` | Ubah slash menjadi backslash | `to_windows_path("a/b/c")` | `"a\\b\\c"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── extension — ambil ekstensi file ───
println!("{:?}", Shift::string("file.rs").extension().build()); // Output: "rs"

// ─── basename — ambil nama file ───
println!("{:?}", Shift::string("/home/user/file.rs").basename().build()); // Output: "file.rs"

// ─── dirname — ambil direktori ───
println!("{:?}", Shift::string("/home/user/file.rs").dirname().build()); // Output: "/home/user"

// ─── normalize_path — normalisasi path ───
println!("{:?}", Shift::string("a\\b\\c").normalize_path().build()); // Output: "a/b/c"

// ─── to_unix_path — ubah ke gaya unix ───
println!("{:?}", Shift::string("a\\b\\c").to_unix_path().build()); // Output: "a/b/c"

// ─── to_windows_path — ubah ke gaya windows ───
println!("{:?}", Shift::string("a/b/c").to_windows_path().build()); // Output: "a\\b\\c"
```

---

### 18. Random — Generate String Acak

**Untuk apa?** Membuat string acak untuk password, token, kode OTP, ID unik — tanpa dependency external (pakai PRNG xorshift internal). Ada 8 method, semuanya **associated functions** pada `ShiftString` (dipanggil dengan `ShiftString::random_*`, bukan method chaining). Output bersifat **non-deterministik** — nilai di bawah hanya contoh hasil satu run.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `random_alpha(len)` | Huruf acak (a-z, A-Z) | `random_alpha(10)` | `"KnOBLvvIhO"` |
| `random_alphanumeric(len)` | Huruf + angka acak | `random_alphanumeric(15)` | `"LMaYOYg2fTnHBHr"` |
| `random_numeric(len)` | Angka acak saja | `random_numeric(8)` | `"55157066"` |
| `random_hex(len)` | Karakter heksadesimal acak | `random_hex(6)` | `"9a10c0"` |
| `random_upper(len)` | Huruf besar acak saja | `random_upper(5)` | `"SUVFS"` |
| `random_lower(len)` | Huruf kecil acak saja | `random_lower(5)` | `"icwxy"` |
| `random_special(len)` | Karakter spesial acak | `random_special(5)` | `"@,?}'"` |
| `random_chars(len, charset)` | String acak dari kumpulan karakter `charset` | `random_chars(10, "ABC123")` | `"3B1CB13312"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::ShiftString;

// ─── random_alpha — huruf acak ───
println!("{:?}", ShiftString::random_alpha(10)); // Output: "KnOBLvvIhO" (acak, bisa beda tiap run)

// ─── random_alphanumeric — huruf dan angka acak ───
println!("{:?}", ShiftString::random_alphanumeric(15)); // Output: "LMaYOYg2fTnHBHr" (acak, bisa beda tiap run)

// ─── random_numeric — angka acak ───
println!("{:?}", ShiftString::random_numeric(8)); // Output: "55157066" (acak, bisa beda tiap run)

// ─── random_hex — heksadesimal acak ───
println!("{:?}", ShiftString::random_hex(6)); // Output: "9a10c0" (acak, bisa beda tiap run)

// ─── random_upper — huruf besar acak ───
println!("{:?}", ShiftString::random_upper(5)); // Output: "SUVFS" (acak, bisa beda tiap run)

// ─── random_lower — huruf kecil acak ───
println!("{:?}", ShiftString::random_lower(5)); // Output: "icwxy" (acak, bisa beda tiap run)

// ─── random_special — karakter spesial acak ───
println!("{:?}", ShiftString::random_special(5)); // Output: "@,?}'" (acak, bisa beda tiap run)

// ─── random_chars — acak dari charset kustom ───
println!("{:?}", ShiftString::random_chars(10, "ABC123")); // Output: "3B1CB13312" (acak, bisa beda tiap run)
```

### 19. Encode — Encode/Decode String

**Untuk apa?** Mengubah format string: heksadesimal, ROT13, ROT47, biner, dan kode Morse. Ada 8 method. Berguna untuk penyimpanan data biner, obfuscation sederhana, atau komunikasi berbasis kode.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `to_hex()` | Encode ke heksadesimal | `to_hex("hello")` | `"68656c6c6f"` |
| `from_hex()` | Decode dari heksadesimal | `from_hex("68656c6c6f")` | `"hello"` |
| `rot13()` | Encode ROT13 (pergeseran huruf 13) | `rot13("hello")` | `"uryyb"` |
| `rot47()` | Encode ROT47 (pergeseran ASCII 47) | `rot47("Hello!")` | `"w6==@P"` |
| `to_binary()` | Encode ke biner 8-bit per karakter | `to_binary("A")` | `"01000001"` |
| `from_binary()` | Decode dari biner | `from_binary("01000001")` | `"A"` |
| `to_morse()` | Encode ke kode Morse | `to_morse("SOS")` | `"... --- ..."` |
| `from_morse()` | Decode dari kode Morse (hasil huruf kecil) | `from_morse("... --- ...")` | `"sos"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── to_hex — encode ke hex ───
println!("{:?}", Shift::string("hello").to_hex().build()); // Output: "68656c6c6f"

// ─── from_hex — decode dari hex ───
println!("{:?}", Shift::string("68656c6c6f").from_hex().build()); // Output: "hello"

// ─── rot13 — ROT13 ───
println!("{:?}", Shift::string("hello").rot13().build()); // Output: "uryyb"

// ─── rot47 — ROT47 ───
println!("{:?}", Shift::string("Hello!").rot47().build()); // Output: "w6==@P"

// ─── to_binary — encode ke biner ───
println!("{:?}", Shift::string("A").to_binary().build()); // Output: "01000001"

// ─── from_binary — decode dari biner ───
println!("{:?}", Shift::string("01000001").from_binary().build()); // Output: "A"

// ─── to_morse — encode ke Morse ───
println!("{:?}", Shift::string("SOS").to_morse().build()); // Output: "... --- ..."

// ─── from_morse — decode dari Morse ───
println!("{:?}", Shift::string("... --- ...").from_morse().build()); // Output: "sos"
```

---

### 20. Format — Format String

**Untuk apa?** Memformat string untuk tampilan yang lebih rapi: ribuan dengan koma, mata uang, persen, plural, ringkasan kata, pembungkus tiap kata/baris, pemisah karakter, indentasi, dan penomoran baris. Ada 12 method.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `comma_separated()` | Tambahkan pemisah ribuan (koma) | `comma_separated("1000000")` | `"1,000,000"` |
| `to_currency(symbol)` | Awali angka dengan simbol mata uang | `to_currency("5000", "$")` | `"$5000"` |
| `to_percentage(decimals)` | Ubah angka desimal menjadi persen | `to_percentage("0.5", 1)` | `"50.0%"` |
| `pluralize()` | Ubah kata ke bentuk jamak | `pluralize("city")` | `"cities"` |
| `truncate_words(n)` | Potong sampai `n` kata lalu tambah `...` | `truncate_words("a b c d e", 3)` | `"a b c..."` |
| `wrap_each(l, r)` | Bungkus **setiap karakter** dengan penanda | `wrap_each("ab", "(", ")")` | `"(a)(b)"` |
| `prepend_each_line(prefix)` | Tambah `prefix` di awal setiap baris | `prepend_each_line("a\nb", "-")` | `"-a\n-b"` |
| `append_each_line(suffix)` | Tambah `suffix` di akhir setiap baris | `append_each_line("a\nb", "!")` | `"a!\nb!"` |
| `to_spaced()` | Sisipkan spasi di antara setiap karakter | `to_spaced("abc")` | `"a b c"` |
| `to_delimited(delim)` | Sisipkan `delim` di antara setiap karakter | `to_delimited("abc", ",")` | `"a,b,c"` |
| `indent_lines(n)` | Tambah `n` spasi di awal setiap baris | `indent_lines("a\nb", 2)` | `"  a\n  b"` |
| `add_line_numbers(start)` | Tambah nomor baris mulai dari `start` (format 4 digit) | `add_line_numbers("a\nb\nc", 1)` | `"   1. a\n   2. b\n   3. c"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── comma_separated — pemisah ribuan ───
println!("{:?}", Shift::string("1000000").comma_separated().build()); // Output: "1,000,000"

// ─── to_currency — simbol mata uang ───
println!("{:?}", Shift::string("5000").to_currency("$").build()); // Output: "$5000"

// ─── to_percentage — format persen ───
println!("{:?}", Shift::string("0.5").to_percentage(1).build()); // Output: "50.0%"

// ─── pluralize — bentuk jamak ───
println!("{:?}", Shift::string("city").pluralize().build()); // Output: "cities"

// ─── truncate_words — potong per kata ───
println!("{:?}", Shift::string("a b c d e").truncate_words(3).build()); // Output: "a b c..."

// ─── wrap_each — bungkus tiap karakter ───
println!("{:?}", Shift::string("ab").wrap_each("(", ")").build()); // Output: "(a)(b)"

// ─── prepend_each_line — prefix per baris ───
println!("{:?}", Shift::string("a\nb").prepend_each_line("-").build()); // Output: "-a\n-b"

// ─── append_each_line — suffix per baris ───
println!("{:?}", Shift::string("a\nb").append_each_line("!").build()); // Output: "a!\nb!"

// ─── to_spaced — sisipkan spasi ───
println!("{:?}", Shift::string("abc").to_spaced().build()); // Output: "a b c"

// ─── to_delimited — sisipkan pemisah ───
println!("{:?}", Shift::string("abc").to_delimited(",").build()); // Output: "a,b,c"

// ─── indent_lines — indentasi per baris ───
println!("{:?}", Shift::string("a\nb").indent_lines(2).build()); // Output: "  a\n  b"

// ─── add_line_numbers — nomor baris ───
println!("{:?}", Shift::string("a\nb\nc").add_line_numbers(1).build()); // Output: "   1. a\n   2. b\n   3. c"
```

### 21. Surround — Bungkus/Lepas String

**Untuk apa?** Menambah atau menghapus pembungkus string — kurung, kutip, backtick, atau pasangan penanda bebas. Ada 15 method: 9 method membungkus dan 6 method melepas (unwrap).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `surround(l, r)` | Bungkus dengan penanda kiri `l` dan kanan `r` | `surround("hello", "<", ">")` | `"<hello>"` |
| `enclose(l, r)` | Sama seperti `surround` | `enclose("hello", "(", ")")` | `"(hello)"` |
| `quote()` | Bungkus dengan kutip tunggal | `quote("hello")` | `"'hello'"` |
| `double_quote()` | Bungkus dengan kutip ganda | `double_quote("hello")` | `"\"hello\""` |
| `backtick()` | Bungkus dengan backtick | `backtick("hello")` | `` "`hello`" `` |
| `wrap_in_brackets()` | Bungkus dengan kurung siku | `wrap_in_brackets("hello")` | `"[hello]"` |
| `wrap_in_parentheses()` | Bungkus dengan kurung bulat | `wrap_in_parentheses("hello")` | `"(hello)"` |
| `wrap_in_braces()` | Bungkus dengan kurung kurawal | `wrap_in_braces("hello")` | `"{hello}"` |
| `wrap_in_angles()` | Bungkus dengan kurung sudut | `wrap_in_angles("hello")` | `"<hello>"` |
| `strip_enclosure(l, r)` | Lepas penanda kiri `l` dan kanan `r` kalau cocok | `strip_enclosure("<hello>", "<", ">")` | `"hello"` |
| `unwrap_brackets()` | Lepas kurung siku | `unwrap_brackets("[hello]")` | `"hello"` |
| `unwrap_parentheses()` | Lepas kurung bulat | `unwrap_parentheses("(hello)")` | `"hello"` |
| `unwrap_braces()` | Lepas kurung kurawal | `unwrap_braces("{hello}")` | `"hello"` |
| `unwrap_angles()` | Lepas kurung sudut | `unwrap_angles("<hello>")` | `"hello"` |
| `unwrap_quotes()` | Lepas kutip ganda | `unwrap_quotes("\"hello\"")` | `"hello"` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── surround — bungkus dengan penanda bebas ───
println!("{:?}", Shift::string("hello").surround("<", ">").build()); // Output: "<hello>"

// ─── enclose — bungkus kiri dan kanan ───
println!("{:?}", Shift::string("hello").enclose("(", ")").build()); // Output: "(hello)"

// ─── quote — kutip tunggal ───
println!("{:?}", Shift::string("hello").quote().build()); // Output: "'hello'"

// ─── double_quote — kutip ganda ───
println!("{:?}", Shift::string("hello").double_quote().build()); // Output: "\"hello\""

// ─── backtick — backtick ───
println!("{:?}", Shift::string("hello").backtick().build()); // Output: "`hello`"

// ─── wrap_in_brackets — kurung siku ───
println!("{:?}", Shift::string("hello").wrap_in_brackets().build()); // Output: "[hello]"

// ─── wrap_in_parentheses — kurung bulat ───
println!("{:?}", Shift::string("hello").wrap_in_parentheses().build()); // Output: "(hello)"

// ─── wrap_in_braces — kurung kurawal ───
println!("{:?}", Shift::string("hello").wrap_in_braces().build()); // Output: "{hello}"

// ─── wrap_in_angles — kurung sudut ───
println!("{:?}", Shift::string("hello").wrap_in_angles().build()); // Output: "<hello>"

// ─── strip_enclosure — lepas penanda kiri/kanan ───
println!("{:?}", Shift::string("<hello>").strip_enclosure("<", ">").build()); // Output: "hello"

// ─── unwrap_brackets — lepas kurung siku ───
println!("{:?}", Shift::string("[hello]").unwrap_brackets().build()); // Output: "hello"

// ─── unwrap_parentheses — lepas kurung bulat ───
println!("{:?}", Shift::string("(hello)").unwrap_parentheses().build()); // Output: "hello"

// ─── unwrap_braces — lepas kurung kurawal ───
println!("{:?}", Shift::string("{hello}").unwrap_braces().build()); // Output: "hello"

// ─── unwrap_angles — lepas kurung sudut ───
println!("{:?}", Shift::string("<hello>").unwrap_angles().build()); // Output: "hello"

// ─── unwrap_quotes — lepas kutip ganda ───
println!("{:?}", Shift::string("\"hello\"").unwrap_quotes().build()); // Output: "hello"
```

---

## Shift::array — Manipulasi Array

**Untuk apa?** `Shift::array(...)` membungkus `Vec<T>` menjadi `ShiftArray<T>` dengan ~155 method untuk operasi array: construct, statistik, frekuensi, himpunan, pencarian, posisi, random, dan daftar string. **Tanpa dependency external.**

```rust
use shift::Shift;

let arr = Shift::array(vec![3, 1, 2, 2]);
let total = arr.sum();              // 10.0
let uniq = arr.unique();            // [3, 1, 2]
let rata = arr.mean();              // 2.0
```

Method statistik menerima `T: Copy + Into<f64>` (angka bulat/desimal), operasi himpunan butuh `Clone + PartialEq`, dan sebagian butuh `Ord`/`ToString`. Constructor associated seperti `from_range` dan `range_step` mengembalikan `Vec` (bukan `ShiftArray`).

### A. Construct & Generate

**Untuk apa?** Membuat array baru — dari satu elemen, pengulangan, closure, rentang angka, atau semua nol/satu. Ada 24 method. Catatan penting: `from_range(start, end)` **inklusif** terhadap `end` (contoh: `from_range(1, 5)` menghasilkan `[1, 2, 3, 4, 5]`).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `ShiftArray::from_single(item)` | Array satu elemen | `from_single(7)` | `[7]` |
| `ShiftArray::from_repeat(item, n)` | Elemen diulang `n` kali | `from_repeat(3, 4)` | `[3, 3, 3, 3]` |
| `ShiftArray::from_fn(n, f)` | Generate `n` elemen dari closure | `from_fn(5, \|i\| i as i32 * 2)` | `[0, 2, 4, 6, 8]` |
| `ShiftArray::from_range(start, end)` | Rentang angka **inklusif** `start`..=`end` | `from_range(1, 5)` | `[1, 2, 3, 4, 5]` |
| `ShiftArray::range_step(start, end, step)` | Rentang dengan langkah `step` (end inklusif) | `range_step(0, 10, 3)` | `[0, 3, 6, 9]` |
| `ShiftArray::zeros(n)` | Array berisi `n` angka nol | `zeros(3)` | `[0, 0, 0]` |
| `ShiftArray::ones(n)` | Array berisi `n` angka satu | `ones(3)` | `[1, 1, 1]` |
| `flatten()` | Ratakan `Vec<Vec<T>>` jadi satu array | `flatten([[1,2],[3],[4,5]])` | `[1, 2, 3, 4, 5]` |
| `zip_with(other)` | Gabung berpasangan dengan array lain | `zip_with([1,2,3], [4,5,6])` | `[(1, 4), (2, 5), (3, 6)]` |
| `repeat(n)` | Ulang seluruh array `n` kali | `repeat([1,2], 2)` | `[1, 2, 1, 2]` |
| `cycle(n)` | Sama seperti `repeat` (siklus array) | `cycle([1,2], 2)` | `[1, 2, 1, 2]` |
| `chunk(size)` | Potong jadi potongan berukuran `size` (sisa di akhir) | `chunk([1,2,3,4,5], 2)` | `[[1, 2], [3, 4], [5]]` |
| `windows(size)` | Jendela geser berukuran `size` | `windows([1,2,3,4], 2)` | `[[1, 2], [2, 3], [3, 4]]` |
| `partition_by(pred)` | Pisah dua array: (sesuai pred, tidak sesuai pred) | `partition_by([1,2,3,4,5], \|x\| x % 2 == 0)` | `([2, 4], [1, 3, 5])` |
| `take(n)` | Ambil `n` elemen pertama | `take([1,2,3,4,5], 2)` | `[1, 2]` |
| `skip(n)` | Buang `n` elemen pertama | `skip([1,2,3,4,5], 2)` | `[3, 4, 5]` |
| `take_last(n)` | Ambil `n` elemen terakhir | `take_last([1,2,3,4,5], 2)` | `[4, 5]` |
| `skip_last(n)` | Buang `n` elemen terakhir | `skip_last([1,2,3,4,5], 2)` | `[1, 2, 3]` |
| `resize_to(len, fill)` | Ubah panjang jadi `len`, isi kekurangan dengan `fill` | `resize_to([1,2,3], 5, 0)` | `[1, 2, 3, 0, 0]` |
| `interleave(other)` | Selang-seling elemen dua array | `interleave([1,3,5], [2,4,6])` | `[1, 2, 3, 4, 5, 6]` |
| `prepend(item)` | Tambah `item` di posisi paling depan | `prepend([2,3], 1)` | `[1, 2, 3]` |
| `append_item(item)` | Tambah `item` di posisi paling belakang | `append_item([2,3], 4)` | `[2, 3, 4]` |
| `reversed()` | Balik urutan (salinan) | `reversed([1,2,3,4])` | `[4, 3, 2, 1]` |
| `step_by(n)` | Ambil setiap elemen ke-`n` | `step_by([1,2,3,4], 2)` | `[1, 3]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::{Shift, ShiftArray};

// ─── from_single — array satu elemen ───
println!("{:?}", ShiftArray::from_single(7)); // Output: [7]

// ─── from_repeat — elemen diulang ───
println!("{:?}", ShiftArray::from_repeat(3, 4)); // Output: [3, 3, 3, 3]

// ─── from_fn — generate dari closure ───
println!("{:?}", ShiftArray::from_fn(5, |i| i as i32 * 2)); // Output: [0, 2, 4, 6, 8]

// ─── from_range — rentang inklusif ───
println!("{:?}", ShiftArray::<i64>::from_range(1, 5)); // Output: [1, 2, 3, 4, 5]

// ─── range_step — rentang dengan langkah ───
println!("{:?}", ShiftArray::<i64>::range_step(0, 10, 3)); // Output: [0, 3, 6, 9]

// ─── zeros — array semua nol ───
println!("{:?}", ShiftArray::<i64>::zeros(3)); // Output: [0, 0, 0]

// ─── ones — array semua satu ───
println!("{:?}", ShiftArray::<i64>::ones(3)); // Output: [1, 1, 1]

// ─── flatten — ratakan nested array ───
println!("{:?}", Shift::array(vec![vec![1, 2], vec![3], vec![4, 5]]).flatten()); // Output: [1, 2, 3, 4, 5]

// ─── zip_with — gabung berpasangan ───
println!("{:?}", Shift::array(vec![1, 2, 3]).zip_with(vec![4, 5, 6])); // Output: [(1, 4), (2, 5), (3, 6)]

// ─── repeat — ulang seluruh array ───
println!("{:?}", Shift::array(vec![1, 2]).repeat(2)); // Output: [1, 2, 1, 2]

// ─── cycle — siklus array ───
println!("{:?}", Shift::array(vec![1, 2]).cycle(2)); // Output: [1, 2, 1, 2]

// ─── chunk — potong jadi potongan ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).chunk(2)); // Output: [[1, 2], [3, 4], [5]]

// ─── windows — jendela geser ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).windows(2)); // Output: [[1, 2], [2, 3], [3, 4]]

// ─── partition_by — pisah dua berdasarkan predikat ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).partition_by(|x| x % 2 == 0)); // Output: ([2, 4], [1, 3, 5])

// ─── take — ambil n pertama ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).take(2)); // Output: [1, 2]

// ─── skip — buang n pertama ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip(2)); // Output: [3, 4, 5]

// ─── take_last — ambil n terakhir ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).take_last(2)); // Output: [4, 5]

// ─── skip_last — buang n terakhir ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip_last(2)); // Output: [1, 2, 3]

// ─── resize_to — ubah panjang ───
println!("{:?}", Shift::array(vec![1, 2, 3]).resize_to(5, 0)); // Output: [1, 2, 3, 0, 0]

// ─── interleave — selang-seling dua array ───
println!("{:?}", Shift::array(vec![1, 3, 5]).interleave(vec![2, 4, 6])); // Output: [1, 2, 3, 4, 5, 6]

// ─── prepend — tambah di depan ───
println!("{:?}", Shift::array(vec![2, 3]).prepend(1)); // Output: [1, 2, 3]

// ─── append_item — tambah di belakang ───
println!("{:?}", Shift::array(vec![2, 3]).append_item(4)); // Output: [2, 3, 4]

// ─── reversed — balik urutan ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).reversed()); // Output: [4, 3, 2, 1]

// ─── step_by — ambil setiap elemen ke-n ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).step_by(2)); // Output: [1, 3]
```

### B. Statistics

**Untuk apa?** Menghitung statistik deskriptif dari array numerik: jumlah, rata-rata, variansi, standar deviasi, persentil, median, hingga ukuran distribusi seperti skewness dan kurtosis. Ada 29 method, semua untuk `T: Copy + Into<f64>`. Method `variance`/`stddev` memakai populasi; `sample_variance`/`sample_stddev` memakai sampel (n-1).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `sum()` | Jumlah semua elemen → `f64` | `sum([1,2,3,4])` | `10.0` |
| `product()` | Hasil kali semua elemen → `f64` | `product([1,2,3,4])` | `24.0` |
| `mean()` | Rata-rata aritmetik | `mean([1,2,3,4])` | `2.5` |
| `variance()` | Variansi populasi | `variance([2,4,4,4,5,5,7,9])` | `4.0` |
| `sample_variance()` | Variansi sampel (n-1) | `sample_variance([2,4,4,4,5,5,7,9])` | `4.571428571428571` |
| `stddev()` | Standar deviasi populasi | `stddev([2,4,4,4,5,5,7,9])` | `2.0` |
| `sample_stddev()` | Standar deviasi sampel | `sample_stddev([2,4,4,4,5,5,7,9])` | `2.138089935299395` |
| `geometric_mean()` | Rata-rata geometrik | `geometric_mean([1,4])` | `2.0` |
| `harmonic_mean()` | Rata-rata harmonik | `harmonic_mean([1,4])` | `1.6` |
| `zscores()` | Skor-z tiap elemen | `zscores([1,2,3,4])` | `[-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]` |
| `standardize()` | Standardisasi (sama dengan z-scores) | `standardize([1,2,3,4])` | `[-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]` |
| `normalize()` | Skala min-max ke rentang 0.0–1.0 | `normalize([1,2,3,4])` | `[0.0, 0.3333333333333333, 0.6666666666666666, 1.0]` |
| `abs_all()` | Nilai absolut semua elemen | `abs_all([-2,3])` | `[2.0, 3.0]` |
| `squared_all()` | Kuadrat semua elemen | `squared_all([-2,3])` | `[4.0, 9.0]` |
| `weighted_mean(weights)` | Rata-rata berbobot | `weighted_mean([10,20,30], [1,1,2])` | `22.5` |
| `zscore_of(value)` | Skor-z dari satu nilai terhadap data | `zscore_of([1,2,3,4], 2.5)` | `0.0` |
| `percentile(p)` | Nilai persentil `p` | `percentile([1,2,3,4], 50.0)` | `2.5` |
| `quartiles()` | Empat nilai kuartil | `quartiles([1,2,3,4])` | `[1.0, 1.5, 2.5, 3.5]` |
| `median()` | Nilai tengah (rata-rata dua nilai tengah bila genap) | `median([1,2,3,4])` | `2.5` |
| `skewness()` | Ukuran kemiringan distribusi | `skewness([1,1,2,2,3,3,4,4])` | `0.0` |
| `kurtosis()` | Ukuran keruncingan distribusi | `kurtosis([1,1,2,2,3,3,4,4])` | `-0.40171428571428525` |
| `mad()` | Median absolute deviation | `mad([1,1,2,2,3,3,4,4])` | `1.0` |
| `min()` | Nilai terkecil → `Option<T>` | `min([3,1,4,1,5])` | `Some(1)` |
| `max()` | Nilai terbesar → `Option<T>` | `max([3,1,4,1,5])` | `Some(5)` |
| `minmax()` | (min, max) → `Option<(T, T)>` | `minmax([3,1,4,1,5])` | `Some((1, 5))` |
| `clamp_all(lo, hi)` | Batasi semua elemen ke rentang `lo`..`hi` | `clamp_all([1,5,10,20], 5, 10)` | `[5, 5, 10, 10]` |
| `range()` | Selisih max − min → `f64` | `range([1,2,3,10])` | `9.0` |
| `midrange()` | Rata-rata (min + max)/2 | `midrange([1,2,3,10])` | `5.5` |
| `mode()` | Nilai yang paling sering muncul | `mode([1,2,2,3,3,3,4])` | `[3]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── sum — jumlah semua elemen ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).sum()); // Output: 10.0

// ─── product — hasil kali semua elemen ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).product()); // Output: 24.0

// ─── mean — rata-rata ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).mean()); // Output: 2.5

// ─── variance — variansi populasi ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).variance()); // Output: 4.0

// ─── sample_variance — variansi sampel ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_variance()); // Output: 4.571428571428571

// ─── stddev — standar deviasi populasi ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).stddev()); // Output: 2.0

// ─── sample_stddev — standar deviasi sampel ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_stddev()); // Output: 2.138089935299395

// ─── geometric_mean — rata-rata geometrik ───
println!("{:?}", Shift::array(vec![1, 4]).geometric_mean()); // Output: 2.0

// ─── harmonic_mean — rata-rata harmonik ───
println!("{:?}", Shift::array(vec![1, 4]).harmonic_mean()); // Output: 1.6

// ─── zscores — skor-z tiap elemen ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).zscores()); // Output: [-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]

// ─── standardize — standardisasi ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).standardize()); // Output: [-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]

// ─── normalize — skala min-max ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).normalize()); // Output: [0.0, 0.3333333333333333, 0.6666666666666666, 1.0]

// ─── abs_all — nilai absolut ───
println!("{:?}", Shift::array(vec![-2, 3]).abs_all()); // Output: [2.0, 3.0]

// ─── squared_all — kuadrat semua elemen ───
println!("{:?}", Shift::array(vec![-2, 3]).squared_all()); // Output: [4.0, 9.0]

// ─── weighted_mean — rata-rata berbobot ───
println!("{:?}", Shift::array(vec![10, 20, 30]).weighted_mean(&[1.0, 1.0, 2.0])); // Output: 22.5

// ─── zscore_of — skor-z satu nilai ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).zscore_of(2.5)); // Output: 0.0

// ─── percentile — nilai persentil ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).percentile(50.0)); // Output: 2.5

// ─── quartiles — nilai kuartil ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).quartiles()); // Output: [1.0, 1.5, 2.5, 3.5]

// ─── median — nilai tengah ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).median()); // Output: 2.5

// ─── skewness — kemiringan distribusi ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).skewness()); // Output: 0.0

// ─── kurtosis — keruncingan distribusi ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).kurtosis()); // Output: -0.40171428571428525

// ─── mad — median absolute deviation ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).mad()); // Output: 1.0

// ─── min — nilai terkecil ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).min()); // Output: Some(1)

// ─── max — nilai terbesar ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).max()); // Output: Some(5)

// ─── minmax — nilai min dan max ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).minmax()); // Output: Some((1, 5))

// ─── clamp_all — batasi ke rentang ───
println!("{:?}", Shift::array(vec![1, 5, 10, 20]).clamp_all(5, 10)); // Output: [5, 5, 10, 10]

// ─── range — selisih max - min ───
println!("{:?}", Shift::array(vec![1, 2, 3, 10]).range()); // Output: 9.0

// ─── midrange — rata-rata (min + max) / 2 ───
println!("{:?}", Shift::array(vec![1, 2, 3, 10]).midrange()); // Output: 5.5

// ─── mode — nilai paling sering muncul ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3, 4]).mode()); // Output: [3]
```

### C. Frequency & Rank

**Untuk apa?** Menganalisis frekuensi kemunculan elemen, peringkat berdasarkan frekuensi, proporsi, kelompok berurutan, dan run. Ada 11 method.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `frequencies()` | Pasangan (item, jumlah kemunculan) sesuai urutan kemunculan | `frequencies(["a","b","a","c","b","b"])` | `[("a", 2), ("b", 3), ("c", 1)]` |
| `frequency_of(item)` | Jumlah kemunculan satu item | `frequency_of([1,2,2,2,3], &2)` | `3` |
| `most_common(n)` | `n` item paling sering muncul + jumlahnya | `most_common([1,2,2,3,3,3], 2)` | `[(3, 3), (2, 2)]` |
| `least_common(n)` | `n` item paling jarang muncul + jumlahnya | `least_common([1,2,2,3,3,3], 1)` | `[(1, 1)]` |
| `top_n(n)` | `n` nilai terbesar (urut menurun) | `top_n([1,2,2,3,3,3], 2)` | `[3, 2]` |
| `bottom_n(n)` | `n` nilai terkecil | `bottom_n([1,2,2,3,3,3], 1)` | `[1]` |
| `rank_by_frequency()` | Item diurutkan dari paling sering ke paling jarang | `rank_by_frequency([1,2,2,3])` | `[2, 1, 3]` |
| `distinct_count()` | Jumlah item unik | `distinct_count([1,1,2,3,3,3])` | `3` |
| `proportions()` | Pasangan (item, proporsi 0.0–1.0) | `proportions([1,1,2])` | `[(1, 0.6666666666666666), (2, 0.3333333333333333)]` |
| `groups()` | Kelompok elemen berurutan yang sama | `groups([1,1,2,2,2,3])` | `[[1, 1], [2, 2, 2], [3]]` |
| `runs()` | Pasangan (item, panjang run berurutan) | `runs([1,1,2,2,2,3])` | `[(1, 2), (2, 3), (3, 1)]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── frequencies — frekuensi tiap item ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "b", "b"]).frequencies()); // Output: [("a", 2), ("b", 3), ("c", 1)]

// ─── frequency_of — frekuensi satu item ───
println!("{:?}", Shift::array(vec![1, 2, 2, 2, 3]).frequency_of(&2)); // Output: 3

// ─── most_common — item paling sering ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).most_common(2)); // Output: [(3, 3), (2, 2)]

// ─── least_common — item paling jarang ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).least_common(1)); // Output: [(1, 1)]

// ─── top_n — nilai terbesar n ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).top_n(2)); // Output: [3, 2]

// ─── bottom_n — nilai terkecil n ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).bottom_n(1)); // Output: [1]

// ─── rank_by_frequency — urut berdasarkan frekuensi ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).rank_by_frequency()); // Output: [2, 1, 3]

// ─── distinct_count — jumlah item unik ───
println!("{:?}", Shift::array(vec![1, 1, 2, 3, 3, 3]).distinct_count()); // Output: 3

// ─── proportions — proporsi tiap item ───
println!("{:?}", Shift::array(vec![1, 1, 2]).proportions()); // Output: [(1, 0.6666666666666666), (2, 0.3333333333333333)]

// ─── groups — kelompok berurutan ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).groups()); // Output: [[1, 1], [2, 2, 2], [3]]

// ─── runs — run berurutan ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).runs()); // Output: [(1, 2), (2, 3), (3, 1)]
```

---

### D. Set Operations

**Untuk apa?** Operasi himpunan pada array: unik, duplikat, gabungan, irisan, selisih, selisih simetris, dan relasi antar himpunan. Ada 18 method, butuh `Clone + PartialEq + Eq`.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `unique()` | Item unik sesuai urutan kemunculan | `unique([1,2,2,3,1,3])` | `[1, 2, 3]` |
| `dedup()` | Hapus duplikat **berurutan** | `dedup([1,1,2,2,2,1])` | `[1, 2, 1]` |
| `duplicates()` | Item yang muncul lebih dari sekali | `duplicates([1,2,2,3,3,3])` | `[2, 3]` |
| `unique_count()` | Jumlah item unik | `unique_count([1,1,2,3,3])` | `3` |
| `contains(item)` | Array mengandung `item`? | `contains([1,2,3], &2)` | `true` |
| `contains_any(items)` | Mengandung salah satu item? | `contains_any([1,2,3], [8,3])` | `true` |
| `contains_all(items)` | Mengandung semua item? | `contains_all([1,2,3], [1,3])` | `true` |
| `contains_none(items)` | Tidak mengandung satu pun item? | `contains_none([1,2,3], [7,8])` | `true` |
| `union(other)` | Gabungan dua array (unik) | `union([1,2,3], [3,4,5])` | `[1, 2, 3, 4, 5]` |
| `intersection(other)` | Irisan dua array | `intersection([1,2,3,4], [2,4,6])` | `[2, 4]` |
| `difference(other)` | Elemen di array ini yang tidak ada di `other` | `difference([1,2,3,4], [2,4])` | `[1, 3]` |
| `symmetric_difference(other)` | Elemen yang hanya ada di salah satu array | `symmetric_difference([1,2,3], [3,4,5])` | `[1, 2, 4, 5]` |
| `xor(other)` | Sama dengan `symmetric_difference` | `xor([1,2,3], [3,4,5])` | `[1, 2, 4, 5]` |
| `is_subset(other)` | Semua elemen ada di `other`? | `is_subset([1,2,3], [1,2,3,4])` | `true` |
| `is_superset(other)` | `other` adalah subset dari array ini? | `is_superset([1,2,3], [2])` | `true` |
| `is_disjoint(other)` | Tidak ada elemen yang sama dengan `other`? | `is_disjoint([1,2], [3,4])` | `true` |
| `common_count(other)` | Jumlah elemen yang muncul di kedua array (hitung duplikat) | `common_count([1,2,2,3], [2,3,3,9])` | `2` |
| `missing(other)` | Elemen di `other` yang tidak ada di array ini | `missing([1,2], [2,3,4])` | `[3, 4]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── unique — item unik ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 1, 3]).unique()); // Output: [1, 2, 3]

// ─── dedup — hapus duplikat berurutan ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 1]).dedup()); // Output: [1, 2, 1]

// ─── duplicates — item yang berulang ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).duplicates()); // Output: [2, 3]

// ─── unique_count — jumlah item unik ───
println!("{:?}", Shift::array(vec![1, 1, 2, 3, 3]).unique_count()); // Output: 3

// ─── contains — cek keanggotaan ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains(&2)); // Output: true

// ─── contains_any — mengandung salah satu ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_any(&[8, 3])); // Output: true

// ─── contains_all — mengandung semua ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_all(&[1, 3])); // Output: true

// ─── contains_none — tidak mengandung satu pun ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_none(&[7, 8])); // Output: true

// ─── union — gabungan ───
println!("{:?}", Shift::array(vec![1, 2, 3]).union(&[3, 4, 5])); // Output: [1, 2, 3, 4, 5]

// ─── intersection — irisan ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).intersection(&[2, 4, 6])); // Output: [2, 4]

// ─── difference — selisih ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).difference(&[2, 4])); // Output: [1, 3]

// ─── symmetric_difference — selisih simetris ───
println!("{:?}", Shift::array(vec![1, 2, 3]).symmetric_difference(&[3, 4, 5])); // Output: [1, 2, 4, 5]

// ─── xor — selisih simetris ───
println!("{:?}", Shift::array(vec![1, 2, 3]).xor(&[3, 4, 5])); // Output: [1, 2, 4, 5]

// ─── is_subset — subset ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_subset(&[1, 2, 3, 4])); // Output: true

// ─── is_superset — superset ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_superset(&[2])); // Output: true

// ─── is_disjoint — saling lepas ───
println!("{:?}", Shift::array(vec![1, 2]).is_disjoint(&[3, 4])); // Output: true

// ─── common_count — jumlah elemen sama ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).common_count(&[2, 3, 3, 9])); // Output: 2

// ─── missing — elemen di other yang tidak ada ───
println!("{:?}", Shift::array(vec![1, 2]).missing(&[2, 3, 4])); // Output: [3, 4]
```

### E. Search & Sort

**Untuk apa?** Mencari elemen atau sub-array, mengecek predikat, dan mengurutkan. Ada 21 method. Method `find_by`/`rfind_by` mengembalikan posisi elemen yang memenuhi closure (bukan nilai elemennya).

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `index_of(item)` | Posisi pertama `item` | `index_of([1,2,3,2], &2)` | `Some(1)` |
| `last_index_of(item)` | Posisi terakhir `item` | `last_index_of([1,2,3,2], &2)` | `Some(3)` |
| `positions_of(item)` | Semua posisi `item` | `positions_of(["a","b","a","c","a"], &"a")` | `[0, 2, 4]` |
| `count_of(item)` | Jumlah kemunculan `item` | `count_of(["a","b","a","c","a"], &"a")` | `3` |
| `find_any(items)` | Posisi elemen pertama yang ada di daftar `items` | `find_any([1,2,3,4], [8,3])` | `Some(2)` |
| `adjacent_find()` | Posisi dua elemen berurutan yang sama | `adjacent_find([1,2,2,3])` | `Some(1)` |
| `is_palindrome()` | Array sama dari dua arah? | `is_palindrome([1,2,3,2,1])` | `true` |
| `is_subsequence(sub)` | `sub` adalah sub-array (tidak harus berurutan)? | `is_subsequence([1,2,3,4,5], [1,3,5])` | `true` |
| `index_of_subsequence(sub)` | Posisi pertama sub-array `sub` | `index_of_subsequence([1,2,3,4,1,2], [1,2])` | `Some(0)` |
| `count_equals(other)` | Jumlah posisi yang nilainya sama dengan `other` | `count_equals([1,2,3,4], [1,9,3,9])` | `2` |
| `starts_with_slice(prefix)` | Array diawali `prefix`? | `starts_with_slice([1,2,3,4], [1,2])` | `true` |
| `ends_with_slice(suffix)` | Array diakhiri `suffix`? | `ends_with_slice([1,2,3,4], [3,4])` | `true` |
| `any(pred)` | Ada elemen yang memenuhi `pred`? | `any([1,3,5,7], \|x\| *x > 6)` | `true` |
| `all(pred)` | Semua elemen memenuhi `pred`? | `all([1,3,5,7], \|x\| *x % 2 == 1)` | `true` |
| `none(pred)` | Tidak ada elemen yang memenuhi `pred`? | `none([1,3,5,7], \|x\| *x == 2)` | `true` |
| `find_by(pred)` | Posisi elemen pertama yang memenuhi `pred` | `find_by([1,3,5,7], \|x\| *x > 4)` | `Some(2)` |
| `rfind_by(pred)` | Posisi elemen terakhir yang memenuhi `pred` | `rfind_by([1,3,5,7], \|x\| *x > 4)` | `Some(3)` |
| `find_all_by(pred)` | Semua posisi elemen yang memenuhi `pred` | `find_all_by([1,3,5,7], \|x\| *x > 4)` | `[2, 3]` |
| `sorted()` | Urutkan naik (salinan) | `sorted([3,1,2])` | `[1, 2, 3]` |
| `sorted_desc()` | Urutkan menurun (salinan) | `sorted_desc([3,1,2])` | `[3, 2, 1]` |
| `binary_search(item)` | Cari `item` di array terurut | `binary_search([1,3,5,7,9], &5)` | `Some(2)` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── index_of — posisi pertama ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2]).index_of(&2)); // Output: Some(1)

// ─── last_index_of — posisi terakhir ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2]).last_index_of(&2)); // Output: Some(3)

// ─── positions_of — semua posisi ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).positions_of(&"a")); // Output: [0, 2, 4]

// ─── count_of — jumlah kemunculan ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).count_of(&"a")); // Output: 3

// ─── find_any — posisi salah satu item ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).find_any(&[8, 3])); // Output: Some(2)

// ─── adjacent_find — duplikat berurutan ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).adjacent_find()); // Output: Some(1)

// ─── is_palindrome — palindrome array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2, 1]).is_palindrome()); // Output: true

// ─── is_subsequence — cek sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).is_subsequence(&[1, 3, 5])); // Output: true

// ─── index_of_subsequence — posisi sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 1, 2]).index_of_subsequence(&[1, 2])); // Output: Some(0)

// ─── count_equals — posisi bernilai sama ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).count_equals(&[1, 9, 3, 9])); // Output: 2

// ─── starts_with_slice — diawali sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).starts_with_slice(&[1, 2])); // Output: true

// ─── ends_with_slice — diakhiri sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).ends_with_slice(&[3, 4])); // Output: true

// ─── any — ada yang memenuhi predikat ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).any(|x| *x > 6)); // Output: true

// ─── all — semua memenuhi predikat ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).all(|x| *x % 2 == 1)); // Output: true

// ─── none — tidak ada yang memenuhi predikat ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).none(|x| *x == 2)); // Output: true

// ─── find_by — posisi pertama yang memenuhi ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).find_by(|x| *x > 4)); // Output: Some(2)

// ─── rfind_by — posisi terakhir yang memenuhi ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).rfind_by(|x| *x > 4)); // Output: Some(3)

// ─── find_all_by — semua posisi yang memenuhi ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).find_all_by(|x| *x > 4)); // Output: [2, 3]

// ─── sorted — urut naik ───
println!("{:?}", Shift::array(vec![3, 1, 2]).sorted()); // Output: [1, 2, 3]

// ─── sorted_desc — urut menurun ───
println!("{:?}", Shift::array(vec![3, 1, 2]).sorted_desc()); // Output: [3, 2, 1]

// ─── binary_search — cari di array terurut ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7, 9]).binary_search(&5)); // Output: Some(2)
```

### F. Position & Index

**Untuk apa?** Menemukan posisi nilai min/max, posisi kemunculan ke-n, rentang indeks tiap run, hingga posisi elemen terdekat/terjauh dari sebuah nilai. Ada 10 method. Method ini mengembalikan **posisi** (indeks), bukan nilai.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `nth_index(item, n)` | Posisi kemunculan ke-`n` dari `item` (0-indexed) | `nth_index(["x","y","x","y","x"], &"x", 1)` | `Some(2)` |
| `index_ranges()` | Pasangan `(posisi_awal, panjang)` untuk setiap run berurutan | `index_ranges([1,1,2,2,2,3])` | `[(0, 2), (2, 3), (5, 1)]` |
| `position_min()` | Posisi nilai terkecil (yang pertama) | `position_min([3,1,4,1,5])` | `Some(1)` |
| `position_max()` | Posisi nilai terbesar | `position_max([3,1,4,1,5])` | `Some(4)` |
| `position_minmax()` | Posisi nilai terkecil dan terbesar | `position_minmax([3,1,4,1,5])` | `Some((1, 4))` |
| `positions_of_min()` | Semua posisi nilai terkecil | `positions_of_min([2,1,3,1])` | `[1, 3]` |
| `positions_of_max()` | Semua posisi nilai terbesar | `positions_of_max([2,1,3,1])` | `[2]` |
| `extremes()` | Tuple `(min, max, pos_min, pos_max)` | `extremes([3,1,4,1,5])` | `Some((1, 5, 1, 4))` |
| `position_nearest(target)` | Posisi elemen yang paling dekat dengan `target` | `position_nearest([10,20,30,40], 25.0)` | `Some(1)` |
| `position_farthest(target)` | Posisi elemen yang paling jauh dari `target` | `position_farthest([10,20,30,40], 25.0)` | `Some(3)` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── nth_index — posisi kemunculan ke-n ───
println!("{:?}", Shift::array(vec!["x", "y", "x", "y", "x"]).nth_index(&"x", 1)); // Output: Some(2)

// ─── index_ranges — rentang indeks tiap run ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).index_ranges()); // Output: [(0, 2), (2, 3), (5, 1)]

// ─── position_min — posisi nilai terkecil ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_min()); // Output: Some(1)

// ─── position_max — posisi nilai terbesar ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_max()); // Output: Some(4)

// ─── position_minmax — posisi min dan max ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_minmax()); // Output: Some((1, 4))

// ─── positions_of_min — semua posisi nilai terkecil ───
println!("{:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_min()); // Output: [1, 3]

// ─── positions_of_max — semua posisi nilai terbesar ───
println!("{:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_max()); // Output: [2]

// ─── extremes — min, max, dan posisinya ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).extremes()); // Output: Some((1, 5, 1, 4))

// ─── position_nearest — posisi elemen terdekat ───
println!("{:?}", Shift::array(vec![10, 20, 30, 40]).position_nearest(25.0)); // Output: Some(1)

// ─── position_farthest — posisi elemen terjauh ───
println!("{:?}", Shift::array(vec![10, 20, 30, 40]).position_farthest(25.0)); // Output: Some(3)
```

---

### G. Random Sampling

**Untuk apa?** Mengambil elemen acak, mengacak urutan, hingga sampling berbobot. Ada 13 method. **Semua output bersifat acak** — nilai di bawah adalah contoh dari satu run, bisa berbeda setiap kali dijalankan.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `random_index()` | Indeks acak yang valid | `random_index([1,2,3,4,5])` | `Some(1)` (acak) |
| `pick()` | Satu elemen acak | `pick([1,2,3,4,5])` | `Some(2)` (acak) |
| `pick_n(n)` | `n` elemen acak dengan pengulangan | `pick_n([1,2,3], 5)` | `[3, 1, 1, 3, 3]` (acak) |
| `sample(n)` | `n` elemen acak tanpa pengulangan | `sample([1,2,3,4,5], 3)` | `[2, 4, 1]` (acak) |
| `sample_reservoir(n)` | `n` elemen acak (algoritma reservoir) | `sample_reservoir([1,2,3,4,5], 3)` | `[1, 2, 3]` (acak) |
| `shuffle()` | Salinan array dengan urutan diacak | `shuffle([1,2,3,4,5])` | `[4, 5, 3, 1, 2]` (acak) |
| `random_permutation()` | Permutasi acak dari elemen | `random_permutation([1,2,3,4,5])` | `[1, 5, 4, 3, 2]` (acak) |
| `random_subset(n)` | Subset acak berisi `n` elemen | `random_subset([1,2,3,4,5], 3)` | `[3, 1, 2]` (acak) |
| `random_chunk(n)` | Potongan berurutan berisi `n` elemen acak | `random_chunk([1,2,3,4,5], 2)` | `[2, 3]` (acak) |
| `rotate_random()` | Rotasi array ke posisi acak | `rotate_random([1,2,3,4,5])` | `[1, 2, 3, 4, 5]` (acak) |
| `weighted_pick(weights)` | Satu elemen acak berbobot | `weighted_pick(["low","high"], [1.0, 99.0])` | `Some("high")` (acak) |
| `weighted_sample(weights, n)` | `n` elemen acak berbobot (dengan pengulangan) | `weighted_sample(["low","high"], [1.0, 99.0], 3)` | `["high", "high", "high"]` (acak) |
| `shuffle_in_place()` | Mengacak array secara langsung (in-place, butuh `let mut`) | `shuffle_in_place([1,2,3,4,5])` | `[4, 1, 3, 2, 5]` (acak) |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── random_index — indeks acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_index()); // Output: Some(1) // RANDOM

// ─── pick — satu elemen acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).pick()); // Output: Some(2) // RANDOM

// ─── pick_n — n elemen acak dengan pengulangan ───
println!("{:?}", Shift::array(vec![1, 2, 3]).pick_n(5)); // Output: [3, 1, 1, 3, 3] // RANDOM

// ─── sample — n elemen acak tanpa pengulangan ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).sample(3)); // Output: [2, 4, 1] // RANDOM

// ─── sample_reservoir — n elemen acak (reservoir) ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).sample_reservoir(3)); // Output: [1, 2, 3] // RANDOM

// ─── shuffle — salinan dengan urutan diacak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).shuffle()); // Output: [4, 5, 3, 1, 2] // RANDOM

// ─── random_permutation — permutasi acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_permutation()); // Output: [1, 5, 4, 3, 2] // RANDOM

// ─── random_subset — subset acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_subset(3)); // Output: [3, 1, 2] // RANDOM

// ─── random_chunk — potongan acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_chunk(2)); // Output: [2, 3] // RANDOM

// ─── rotate_random — rotasi ke posisi acak ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).rotate_random()); // Output: [1, 2, 3, 4, 5] // RANDOM

// ─── weighted_pick — satu elemen berbobot ───
println!("{:?}", Shift::array(vec!["low", "high"]).weighted_pick(&[1.0, 99.0])); // Output: Some("high") // RANDOM

// ─── weighted_sample — n elemen berbobot ───
println!("{:?}", Shift::array(vec!["low", "high"]).weighted_sample(&[1.0, 99.0], 3)); // Output: ["high", "high", "high"] // RANDOM

// ─── shuffle_in_place — mengacak in-place ───
let mut arr = Shift::array(vec![1, 2, 3, 4, 5]);
arr.shuffle_in_place();
println!("{:?}", arr.as_slice()); // Output: [4, 1, 3, 2, 5] // RANDOM
```

### H. String List

**Untuk apa?** Menggabungkan elemen menjadi satu string (join/csv/tsv), membuat daftar (bullet/numbered), serta memproses array string: transformasi semua elemen, pencarian substring, hingga statistik panjang. Ada 29 method. Method yang membutuhkan elemen bertipe `String` (`&[String]`) memakai contoh array `String` agar sesuai dengan `ToString`.

| Method | Penjelasan Detail | Contoh | Output |
|--------|-------------------|--------|--------|
| `join(sep)` | Gabung semua elemen dengan pemisah `sep` | `join([1,2,3], "-")` | `"1-2-3"` |
| `concat()` | Gabung semua elemen tanpa pemisah | `concat([1,2,3])` | `"123"` |
| `csv()` | Gabung dengan koma tanpa spasi | `csv([1,2,3])` | `"1,2,3"` |
| `tsv()` | Gabung dengan tab | `tsv([1,2,3])` | `"1\t2\t3"` |
| `lines()` | Gabung dengan newline | `lines(["a","b"])` | `"a\nb"` |
| `comma_separated()` | Gabung dengan ", " (koma + spasi) | `comma_separated([1,2,3])` | `"1, 2, 3"` |
| `pipe()` | Gabung dengan `\|` | `pipe([1,2,3])` | `"1\|2\|3"` |
| `bullet_list()` | Daftar ber-bullet "- " | `bullet_list(["x","y"])` | `"- x\n- y"` |
| `numbered_list()` | Daftar bernomor "1. " | `numbered_list(["x","y"])` | `"1. x\n2. y"` |
| `prefix_all(pre)` | Tambah prefiks ke semua elemen | `prefix_all(["a","b"], ">")` | `[">a", ">b"]` |
| `suffix_all(suf)` | Tambah sufiks ke semua elemen | `suffix_all(["a","b"], "!")` | `["a!", "b!"]` |
| `wrap_all(l, r)` | Bungkus semua elemen dengan `l` dan `r` | `wrap_all(["a","b"], "(", ")")` | `["(a)", "(b)"]` |
| `upper_all()` | Uppercase semua elemen | `upper_all(["aB","Cd"])` | `["AB", "CD"]` |
| `lower_all()` | Lowercase semua elemen | `lower_all(["aB","Cd"])` | `["ab", "cd"]` |
| `trim_all()` | Trim semua elemen | `trim_all([" hi "," yo "])` | `["hi", "yo"]` |
| `strip_all(chars)` | Buang karakter `chars` di ujung semua elemen | `strip_all(["a-b","b-c"], "-")` | `["ab", "bc"]` |
| `replace_all(from, to)` | Ganti `from` dengan `to` di semua elemen | `replace_all(["a-b","b-c"], "b", "X")` | `["a-X", "X-c"]` |
| `longest()` | Elemen terpanjang | `longest(["tiny","longer"])` | `Some("longer")` |
| `shortest()` | Elemen terpendek | `shortest(["tiny","longer"])` | `Some("tiny")` |
| `total_len()` | Total panjang semua elemen | `total_len(["tiny","longer"])` | `10` |
| `average_len()` | Rata-rata panjang elemen | `average_len(["tiny","longer"])` | `5.0` |
| `sort_by_len()` | Urutkan berdasarkan panjang | `sort_by_len(["bb","a","ccc"])` | `["a", "bb", "ccc"]` |
| `sort_alpha()` | Urutkan alfabetis | `sort_alpha(["bb","a","ccc"])` | `["a", "bb", "ccc"]` |
| `contains_substr(sub)` | Elemen yang mengandung substring `sub` | `contains_substr(["hello","help","world"], "hel")` | `["hello", "help"]` |
| `starts_with_all(pre)` | Elemen yang diawali `pre` | `starts_with_all(["hello","help","world"], "he")` | `["hello", "help"]` |
| `ends_with_all(suf)` | Elemen yang diakhiri `suf` | `ends_with_all(["hello","help","world"], "ld")` | `["world"]` |
| `sentence_case_all()` | Sentence case semua elemen | `sentence_case_all(["aB","Cd"])` | `["Ab", "Cd"]` |
| `numbered()` | Daftar bernomor (alias `numbered_list`) | `numbered(["x","y"])` | `["1. x", "2. y"]` |
| `join_pairs(other, sep)` | Gabungkan elemen berpasangan dengan array lain | `join_pairs(["a","b"], ["1","2"], "=")` | `["a=1", "b=2"]` |

**Contoh kode lengkap (setiap method):**

```rust
use shift::Shift;

// ─── join — gabung dengan pemisah ───
println!("{:?}", Shift::array(vec![1, 2, 3]).join("-")); // Output: "1-2-3"

// ─── concat — gabung tanpa pemisah ───
println!("{:?}", Shift::array(vec![1, 2, 3]).concat()); // Output: "123"

// ─── csv — gabung koma ───
println!("{:?}", Shift::array(vec![1, 2, 3]).csv()); // Output: "1,2,3"

// ─── tsv — gabung tab ───
println!("{:?}", Shift::array(vec![1, 2, 3]).tsv()); // Output: "1\t2\t3"

// ─── lines — gabung newline ───
println!("{:?}", Shift::array(vec!["a", "b"]).lines()); // Output: "a\nb"

// ─── comma_separated — gabung koma + spasi ───
println!("{:?}", Shift::array(vec![1, 2, 3]).comma_separated()); // Output: "1, 2, 3"

// ─── pipe — gabung pipe ───
println!("{:?}", Shift::array(vec![1, 2, 3]).pipe()); // Output: "1|2|3"

// ─── bullet_list — daftar bullet ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).bullet_list()); // Output: "- x\n- y"

// ─── numbered_list — daftar bernomor ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered_list()); // Output: "1. x\n2. y"

// ─── prefix_all — tambah prefiks semua elemen ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).prefix_all(">")); // Output: [">a", ">b"]

// ─── suffix_all — tambah sufiks semua elemen ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).suffix_all("!")); // Output: ["a!", "b!"]

// ─── wrap_all — bungkus semua elemen ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).wrap_all("(", ")")); // Output: ["(a)", "(b)"]

// ─── upper_all — uppercase semua elemen ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).upper_all()); // Output: ["AB", "CD"]

// ─── lower_all — lowercase semua elemen ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).lower_all()); // Output: ["ab", "cd"]

// ─── trim_all — trim semua elemen ───
println!("{:?}", Shift::array(vec![String::from(" hi "), String::from(" yo ")]).trim_all()); // Output: ["hi", "yo"]

// ─── strip_all — buang karakter di ujung semua elemen ───
println!("{:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).strip_all("-")); // Output: ["ab", "bc"]

// ─── replace_all — ganti di semua elemen ───
println!("{:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).replace_all("b", "X")); // Output: ["a-X", "X-c"]

// ─── longest — elemen terpanjang ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).longest()); // Output: Some("longer")

// ─── shortest — elemen terpendek ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).shortest()); // Output: Some("tiny")

// ─── total_len — total panjang semua elemen ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).total_len()); // Output: 10

// ─── average_len — rata-rata panjang elemen ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).average_len()); // Output: 5.0

// ─── sort_by_len — urutkan berdasarkan panjang ───
println!("{:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_by_len()); // Output: ["a", "bb", "ccc"]

// ─── sort_alpha — urutkan alfabetis ───
println!("{:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_alpha()); // Output: ["a", "bb", "ccc"]

// ─── contains_substr — elemen yang mengandung substring ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).contains_substr("hel")); // Output: ["hello", "help"]

// ─── starts_with_all — elemen yang diawali prefiks ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).starts_with_all("he")); // Output: ["hello", "help"]

// ─── ends_with_all — elemen yang diakhiri sufiks ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).ends_with_all("ld")); // Output: ["world"]

// ─── sentence_case_all — sentence case semua elemen ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).sentence_case_all()); // Output: ["Ab", "Cd"]

// ─── numbered — daftar bernomor ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered()); // Output: ["1. x", "2. y"]

// ─── join_pairs — gabung elemen berpasangan ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).join_pairs(&Shift::array(vec![String::from("1"), String::from("2")]), "=")); // Output: ["a=1", "b=2"]
```

---

## Feature Flags

| Flag | Deskripsi | Method yang Terpengaruh |
|------|-----------|-------------------------|
| `regex` | Mengaktifkan method pencarian/penggantian berbasis regex (butuh dependensi `regex`) | `find_pattern`, `find_all_pattern`, `capture_groups`, `replace_pattern`, `replace_all_pattern`, `matches_pattern` |

Tanpa flag `regex`, method tersebut **tidak tersedia** dan kode yang memanggilnya tidak akan ter-compile. Aktifkan dengan:

```toml
[dependencies]
shift = { version = "0.1", features = ["regex"] }
```

---

## Tips & Trik

1. **Selalu akhiri builder dengan `.build()`** — `Shift::string(...)` mengembalikan `ShiftString`; method non-terminal seperti `to_uppercase` mengembalikan `ShiftString` lagi, jadi rantai method harus diakhiri `.build()` untuk mendapatkan `Cow<str>`. Method terminal (mis. `count`, `find`, `levenshtein`, `is_*`) langsung mengembalikan nilainya.
2. **`from_range(start, end)` inklusif di kedua ujung** — `ShiftArray::<i64>::from_range(1, 5)` menghasilkan `[1, 2, 3, 4, 5]`. Ini berbeda dari range Rust biasa (`1..5`).
3. **Bedakan `nth_index` vs `nth_index_of`** — pada string, `nth_index_of(pattern, n)` bersifat 1-indexed (kemunculan ke-1, ke-2, ...); pada array, `nth_index(item, n)` bersifat 0-indexed.
4. **`split_groups()` vs `split_words()`** — keduanya memecah per spasi; gunakan yang konsisten dengan kode Anda.
5. **Output random tidak bisa diharapkan sama** — method di kategori *Random* (string & array) menghasilkan nilai acak; jangan jadikan output mereka sebagai patokan tes yang kaku.
6. **Regex butuh fitur `regex`** — semua method regex (Find, Replace, Matching) hanya aktif jika fitur `regex` diaktifkan di `Cargo.toml`.
7. **Method tanpa duplikat** — beberapa method punya alias: `xor` = `symmetric_difference`, `numbered` = `numbered_list`, `standardize` = `zscores`. Pilih yang paling mudah dibaca di kode Anda.
8. **Ekspektasi integer vs float** — method statistik array mengembalikan `f64` (mis. `sum` → `10.0`), sedangkan method posisi/pencarian mengembalikan `Option<usize>`. Perhatikan tipe saat menulis kode.
9. **`replace_between_all` tidak menutup delimiter** — outputnya menyimpan pembuka yang tersisa (`"hello [X [X world"`). Bila Anda butuh hasil yang "rapi", proses ulang hasilnya.
10. **Gunakan `let mut` untuk operasi in-place** — `shuffle_in_place()` (array) memerlukan variabel `mut`; sedangkan `shuffle()` mengembalikan salinan.

---

## Referensi Cepat

| Kategori | Method yang Tersedia | Jumlah |
|----------|----------------------|--------|
| Core | `Shift::string`, `Shift::array`, `as_str`, `build`, `new`, `into_vec`, `as_slice`, `len`, `is_empty`, `iter` | 10 |
| Case | `to_uppercase`, `to_lowercase`, `capitalize`, `decapitalize`, `to_title_case`, `to_sentence_case`, `to_alternating_case`, `to_inverse_case`, `to_camel_case`, `to_snake_case`, `to_kebab_case`, `to_train_case`, `to_constant_case`, `to_pascal_case`, `to_dot_case`, `to_path_case` | 16 |
| Replace | `replace`, `replace_nth`, `replace_from_end`, `replace_from_start`, `replace_group`, `replace_group_range`, `replace_between`, `replace_between_all`, `replace_pattern`, `replace_all_before`, `replace_all_after`, `replace_whitespace`, `expand_tabs`, `replace_newlines`, `remove_pattern`, `replace_range`, `replace_char_at`, `replace_digits`, `replace_letters`, `replace_all_pattern` | 20 |
| Trim | `trim`, `trim_start`, `trim_end`, `trim_chars`, `trim_start_chars`, `trim_end_chars`, `trim_matches`, `strip_prefix`, `strip_suffix`, `ensure_prefix`, `ensure_suffix`, `replace_prefix`, `replace_suffix` | 13 |
| Padding | `pad_left`, `pad_right`, `pad_center`, `pad_zero` | 4 |
| Split | `split`, `split_n`, `split_groups`, `lines`, `chars`, `split_sentences`, `split_paragraphs`, `split_camelcase`, `split_inclusive`, `rsplit`, `rsplit_n`, `split_once`, `rsplit_once`, `split_words` | 14 |
| Index | `index_of`, `last_index_of`, `nth_index_of`, `word_index`, `contains`, `starts_with`, `ends_with`, `positions_of`, `ranges_of`, `match_indices` | 10 |
| Find | `find`, `find_all`, `find_nth`, `find_from_end`, `find_between`, `find_pattern`, `find_all_pattern`, `capture_groups` | 8 |
| Matching | `matches_any`, `matches_all`, `match_word`, `match_any_word`, `matches_glob`, `matches_wildcard`, `matches_none`, `matches_exact`, `matches_all_words`, `matches_any_prefix`, `matches_pattern` | 11 |
| Count | `count`, `count_words`, `count_lines`, `count_chars`, `count_bytes`, `len`, `is_empty`, `count_vowels`, `count_consonants`, `count_sentences`, `count_paragraphs`, `count_tabs`, `count_spaces`, `count_newlines`, `count_uppercase`, `count_lowercase`, `count_digits`, `count_letters`, `count_special` | 19 |
| Transform | `reverse`, `repeat`, `insert`, `remove`, `truncate`, `chop`, `extract`, `collapse_spaces`, `remove_whitespace`, `sort_chars`, `unique_chars`, `ellipsis`, `remove_non_alphanumeric`, `remove_non_numeric`, `replace_non_alphanumeric`, `shuffle`, `take`, `take_last`, `drop`, `drop_last`, `fill`, `set_char_at`, `splice` | 23 |
| Extract | `before`, `after`, `before_last`, `after_last`, `between`, `nth_between`, `partition`, `rpartition`, `extract_numbers`, `extract_unique`, `extract_emails`, `extract_urls`, `extract_hashtags`, `extract_mentions`, `extract_quoted`, `grab` | 16 |
| Validate | `is_alpha`, `is_numeric`, `is_alphanumeric`, `is_uppercase`, `is_lowercase`, `is_whitespace`, `is_palindrome`, `has_upper`, `has_lower`, `has_digit`, `has_whitespace`, `has_special`, `is_ascii`, `is_title_case`, `is_sentence`, `is_hex`, `is_email`, `is_url`, `is_json`, `is_base64`, `has_tabs`, `has_newlines` | 22 |
| Escape | `url_encode`, `url_decode`, `html_escape`, `html_unescape`, `escape_debug`, `escape_default`, `escape_unicode`, `escape_json`, `escape_single_quotes`, `escape_double_quotes`, `escape_control`, `escape_all`, `unescape_all` | 13 |
| Mask | `mask_all`, `mask_from`, `mask_keep_start`, `mask_keep_end`, `mask_keep_both`, `mask_email`, `mask_phone` | 7 |
| Similarity | `levenshtein`, `hamming`, `damerau_levenshtein`, `jaro`, `jaro_winkler`, `sorensen_dice`, `cosine_similarity`, `jaccard`, `overlap`, `tversky`, `longest_common_prefix`, `longest_common_suffix`, `similar_words`, `similarity`, `normalized_similarity`, `contains_any`, `contains_all` | 17 |
| Wrap | `word_wrap`, `indent`, `dedent`, `align_left`, `align_right`, `align_center` | 6 |
| Path | `extension`, `basename`, `dirname`, `normalize_path`, `to_unix_path`, `to_windows_path` | 6 |
| Random | `random_alpha`, `random_alphanumeric`, `random_numeric`, `random_hex`, `random_upper`, `random_lower`, `random_special`, `random_chars` | 8 |
| Encode | `to_hex`, `from_hex`, `rot13`, `rot47`, `to_binary`, `from_binary`, `to_morse`, `from_morse` | 8 |
| Format | `comma_separated`, `to_currency`, `to_percentage`, `pluralize`, `truncate_words`, `wrap_each`, `prepend_each_line`, `append_each_line`, `to_spaced`, `to_delimited`, `indent_lines`, `add_line_numbers` | 12 |
| Surround | `surround`, `enclose`, `quote`, `double_quote`, `backtick`, `wrap_in_brackets`, `wrap_in_parentheses`, `wrap_in_braces`, `wrap_in_angles`, `strip_enclosure`, `unwrap_brackets`, `unwrap_parentheses`, `unwrap_braces`, `unwrap_angles`, `unwrap_quotes` | 15 |
| **String** | **Semua kategori string di atas** | **~281** |
| Array: Construct | `from_single`, `from_repeat`, `from_fn`, `from_range`, `range_step`, `zeros`, `ones`, `flatten`, `zip_with`, `repeat`, `cycle`, `chunk`, `windows`, `partition_by`, `take`, `skip`, `take_last`, `skip_last`, `resize_to`, `interleave`, `prepend`, `append_item`, `reversed`, `step_by` | 24 |
| Array: Statistics | `sum`, `product`, `mean`, `variance`, `sample_variance`, `stddev`, `sample_stddev`, `geometric_mean`, `harmonic_mean`, `zscores`, `standardize`, `normalize`, `abs_all`, `squared_all`, `weighted_mean`, `zscore_of`, `percentile`, `quartiles`, `median`, `skewness`, `kurtosis`, `mad`, `min`, `max`, `minmax`, `clamp_all`, `range`, `midrange`, `mode` | 29 |
| Array: Frequency | `frequencies`, `frequency_of`, `most_common`, `least_common`, `top_n`, `bottom_n`, `rank_by_frequency`, `distinct_count`, `proportions`, `groups`, `runs` | 11 |
| Array: Set | `unique`, `dedup`, `duplicates`, `unique_count`, `contains`, `contains_any`, `contains_all`, `contains_none`, `union`, `intersection`, `difference`, `symmetric_difference`, `xor`, `is_subset`, `is_superset`, `is_disjoint`, `common_count`, `missing` | 18 |
| Array: Search | `index_of`, `last_index_of`, `positions_of`, `count_of`, `find_any`, `adjacent_find`, `is_palindrome`, `is_subsequence`, `index_of_subsequence`, `count_equals`, `starts_with_slice`, `ends_with_slice`, `any`, `all`, `none`, `find_by`, `rfind_by`, `find_all_by`, `sorted`, `sorted_desc`, `binary_search` | 21 |
| Array: Position | `nth_index`, `index_ranges`, `position_min`, `position_max`, `position_minmax`, `positions_of_min`, `positions_of_max`, `extremes`, `position_nearest`, `position_farthest` | 10 |
| Array: Random | `random_index`, `pick`, `pick_n`, `sample`, `sample_reservoir`, `shuffle`, `random_permutation`, `random_subset`, `random_chunk`, `rotate_random`, `weighted_pick`, `weighted_sample`, `shuffle_in_place` | 13 |
| Array: String List | `join`, `concat`, `csv`, `tsv`, `lines`, `comma_separated`, `pipe`, `bullet_list`, `numbered_list`, `prefix_all`, `suffix_all`, `wrap_all`, `upper_all`, `lower_all`, `trim_all`, `strip_all`, `replace_all`, `longest`, `shortest`, `total_len`, `average_len`, `sort_by_len`, `sort_alpha`, `contains_substr`, `starts_with_all`, `ends_with_all`, `sentence_case_all`, `numbered`, `join_pairs` | 29 |
| **Array** | **Semua kategori array di atas** | **~155** |
| **Total (String + Array)** | **Semua method** | **~436** |
