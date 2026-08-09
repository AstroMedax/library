# 📚 Library Workspace — octopus

> Cargo workspace dengan **10 library crate**. Total ~207+ test (elephant) + ~110 test (extcp) + ~85 test (compux) + ~436 test (shift) + ~62 test (cos) + ~50 test (owl) + 118+1 test (velox) + 134+1 test (kitmap) + 15+5 test (ttime) = **1217+ test**.

---

## Daftar Isi

| # | Library | Version | Deskripsi |
|---|---------|---------|-----------|
| 1 | [cos](#1-cos) | 0.1.0 | 141 utility macros |
| 2 | [extcp](#2-extcp) | 0.1.0 | Async TCP networking library |
| 3 | [hash_g](#3-hash_g) | 0.1.0 | Hash, encrypt, token library |
| 4 | [elephant](#4-elephant) | 0.1.0 | Thread-safe shared state (17 types) |
| 5 | [owl](#5-owl) | 0.4.0 | Async task scheduler |
| 6 | [compux](#6-compux) | 0.1.0 | Cross-platform hardware info |
| 7 | [shift](#7-shift) | 0.1.0 | Utility library — `Shift::string` + `Shift::array` (~300+ methods) |
| 8 | [velox](#8-velox) | 0.1.0 | Fast, safe, lock-free file I/O — pengganti `std::fs` |
| 9 | [kitmap](#9-kitmap) | 0.1.0 | Embedded document store (.kitmap, query `json!{}`) |
| 10 | [ttime](#10-ttime) | 0.2.0 | Time utility — parsing, formatting, durasi, rentang, business day, humanize EN/ID |

---

## 1. cos

**Package:** `cos` | **File:** `library/cos/src/index.rs` | **Tests:** ~62

Utility macro library — 141 macros dalam satu file. Setiap macro menggunakan `#[macro_export]`, bisa dipanggil dengan `cos::nama_makro!(...)`.

### Kategori Macro

| Kategori | Jumlah | Contoh |
|----------|--------|--------|
| **env** | 5+ | `getenv!`, `env_opt!`, `env_int!`, `env_float!`, `env_bool!` |
| **control_flow** | 10+ | `retry!`, `defer!`, `match!`, `guard!`, `try_or!` |
| **collections** | 15+ | `hashmap!`, `btreemap!`, `set!`, `vec!`, `list!` |
| **strings** | 20+ | `upper!`, `lower!`, `capitalize!`, `camel!`, `snake!`, `kebab!`, `trim!`, `reverse!` |
| **math** | 15+ | `clamp!`, `lerp!`, `avg!`, `sum!`, `min!`, `max!`, `round!`, `ceil!`, `floor!` |
| **time** | 5+ | `timer!`, `elapsed!`, `now!`, `sleep_ms!` |
| **debug** | 8+ | `trace!`, `dump!`, `type_of!`, `here!`, `line!`, `file!` |
| **io** | 5+ | `read_file!`, `write_file!`, `append_file!` |
| **conversion** | 8+ | `to_str!`, `to_int!`, `to_float!`, `from_hex!`, `to_hex!` |
| **regex** | 5+ | `regex_match!`, `regex_capture!`, `regex_replace!`, `regex_find!` |
| **misc** | 10+ | `force_close!`, `todo!`, `unimplemented!` (wrapped) |

### Kapan Pakai

- **Butuh shorthand** untuk operasi Rust standar (hashmap literal, clamp, dll)
- **Ingin kode lebih pendek** tanpa fungsi pembantu
- **Env variable** dengan default value yang aman
- **String manipulation** cepat (case conversion, regex)
- **Debugging** cepat (dump variable, trace)

---

## 2. extcp

**Package:** `extcp` | **File:** `library/extcp/src/` | **Tests:** ~110 (39 async + 71 sync, plus 48 pre-existing)

Async TCP networking library. Protocol: length-prefixed frames (4-byte LE u32), bincode-serialized Request/Response, zstd compression support.

### Struktur Module

| Module | Pub Items | Deskripsi |
|--------|-----------|-----------|
| **protocol** | `Request`, `Response`, `RequestBuilder`, `ResponseBuilder`, `FrameReader`, `JsonData`, `write_frame`, `read_frame`, `write_frame_auto`, `send_request`, `recv_request`, `send_response`, `recv_response` (+ auto variants) | Frame protocol, serialization/deserialization |
| **router** | `Router` | Async route dispatch by string, middleware chain, `mount()` |
| **server** | `TcpServer`, `ServerConfig`, `ConnectionInfo`, `LinuxTcpOptions` | TCP server with graceful shutdown, connection tracking |
| **client** | `TcpClient`, `ClientConfig` | TCP client with retry loop, `is_connected()`, `disconnect()` |
| **pool** | `ConnectionPool`, `PooledClient` | Connection pool with RAII return-to-pool via Drop |
| **broadcast** | `Broadcast` | Pub/sub broadcast with dead-connection cleanup |
| **middleware** | `MiddlewareFn`, logging, auth, timeout, `block`, `simple`, `custom` | Middleware chain for request processing |
| **error** | `ExtcpError` (10 variants), `ExtcpResult` | Error handling |
| **handler** | `Handler`, `handler()` | Async handler type |
| **status** | (status codes) | Response status codes |
| **uring_*** | `UringServer`, `UringClient` (Linux only) | io_uring backend (monoio-based) |

### Fitur Unggulan

| Fitur | Status | Keterangan |
|-------|--------|------------|
| BufWriter + FrameReader | ✅ | Optimasi I/O buffering |
| Arc\<str\> + AHashMap | ✅ | Optimalisasi memory |
| write_vectored | ✅ | I/O vectored write |
| bincode v2 serde | ✅ | Serialisasi biner kompak |
| Thread-per-core | ✅ | Isolasi core |
| Linux TCP optimasi | ✅ | 3 presets (low_latency, throughput, balanced) |
| io_uring backend | ✅ (Linux) | Monoio-based async I/O |
| Streaming compression | ✅ | FLAG_CHUNKED, 64KB chunks |

### Kapan Pakai

- **Membangun TCP server/client** dari scratch dengan protokol biner
- **Butuh routing** dengan middleware chain (mirip Express.js)
- **Koneksi pooling** untuk efisiensi
- **Broadcast** pattern (publish ke banyak koneksi)
- **High-performance** TCP dengan io_uring di Linux
- **Compression** untuk bandwidth-sensitive aplikasi

### Kapan Tidak Pakai

- HTTP/HTTPS — gunakan `axum`/`actix-web`/`hyper`
- WebSocket — gunakan `tokio-tungstenite`
- gRPC — gunakan `tonic`

---

## 3. hash_g

**Package:** `hash_g` | **File:** `library/hash_g/src/lib.rs` | **Tests:** ~19+ (lib.rs)

Hash, encryption, token, dan kriptografi library — port dari Go `hashG`.

### Fitur

| Kategori | Pub Functions/Structs | Deskripsi |
|----------|----------------------|-----------|
| **Hash functions** | `md5`, `sha1`, `sha224`, `sha256`, `sha384`, `sha512`, `sha3_224/256/384/512`, `ripemd160`, `blake2b512`, `blake2s256`, `hsm` | 12+ algoritma hash |
| **Base64** | `base64_encode`, `base64_decode` | Encode/decode Base64 |
| **Encryption** | `stir`, `separate` | Multi-layer AES-GCM + XChaCha20-Poly1305 |
| **Random** | `random(length, chars)` | Random string generator |
| **Password** | `aps_lock`, `aps_unlock` | Argon2id-based encryption |
| **Token** | `generate_token`, `open_token` | Token generation/verification |
| **CRAM** | `cram`, `cram_fast`, `cram_auth`, `cram_heavy`, `CramOptions`, `CramAlgo`, `CramStretch` | Deterministic key derivation (4-step) |
| **TioToken** | `tio_token`, `tio_verification`, `tio_token_meta`, `tio_token_is_expired`, `tio_token_ttl`, `tio_token_remaining_string`, `TioTokenInput`, `TioVerifyInput`, `VerifyResult`, `TioHeader` | JSON token signed dengan CRAM |
| **Utility** | `now_unix`, `AnyValue`, `ExpireType`, `HashGError` | Helper types |

### Struct/Enum Penting

| Type | Deskripsi |
|------|-----------|
| `HashGError` | Error enum (5 variants: InvalidInput, Encode, Decode, Crypto, Expired) |
| `AnyValue` | Union type: String, Int, Float, Bool, JSON |
| `CramOptions` | Konfigurasi CRAM (algo, stretch, pepper, length) |
| `CramAlgo` | Sha256, Sha512, Blake2b, Blake2s |
| `CramStretch` | None, Light, Standard, Heavy |
| `TioTokenInput` | Input untuk tio_token (payload, private_key, expire_type, ttl, metadata) |
| `TioHeader` | Header dari TioToken (version, algo, expire_type) |
| `VerifyResult` | Hasil verifikasi (valid, payload, metadata) |

### Kapan Pakai

- **Hash** data (password, checksum, integrity verification)
- **Enkripsi/dekripsi** dengan AES-GCM / XChaCha20-Poly1305
- **Token generation** dengan signature CRAM
- **Password hashing** dengan Argon2id
- **Random** string/token generation
- **Stir/Separate** — multi-layer encryption (port dari Go)

---

## 4. elephant

**Package:** `elephant` | **File:** `library/elephant/src/` | **Tests:** 207+ (91 baru + 100 old)

Thread-safe shared state library. Semua tipe menggunakan `Arc<parking_lot::RwLock<...>>` + **typestate pattern** (ElepRead / ElepReadWrite / ElepAdmin).

### Feature Flags

| Feature | Default | Efek |
|---------|---------|------|
| `serde` | ❌ | Aktifkan `ElepValue` (serde_json::Value) |

### 17 Tipe Data

| # | Tipe | Struktur | READ | WRITE | ADMIN | Tests |
|---|------|----------|------|-------|-------|-------|
| 1 | `ElepVec<T, R>` | `Arc<RwLock<Vec<T>>>` | len, get, find, contains | push, insert, remove, update, swap, dedup | replace, clear | 26 |
| 2 | `ElepMap<K, V, R>` | `Arc<RwLock<HashMap<K,V>>>` | len, get, contains_key, keys, values | insert, extend, remove, update, entry_or_insert | clear | 22 |
| 3 | `ElepString<R>` | `Arc<RwLock<String>>` | len, as_str, contains, chars | push_str, push, replace, truncate, insert_str | clear | 19 |
| 4 | `ElepValue<R>` | `Arc<RwLock<serde_json::Value>>` | get, as_str, as_i64, as_bool, is_null | set, update | clear | 16 |
| 5 | `ElepQueue<T, R>` | `Arc<RwLock<Vec<T>>>` (FIFO) | peek, len, is_empty | push, pop, clear, drain | — | 13 |
| 6 | `ElepStack<T, R>` | `Arc<RwLock<Vec<T>>>` (LIFO) | peek, len, is_empty | push, pop, clear, drain | — | 10 |
| 7 | `ElepBiMap<K, V, R>` | `Arc<RwLock<BiMapInner>>` (2 HashMaps) | get_by_key, get_by_value, contains, keys, values | insert, remove_by_key, remove_by_value | clear | 12 |
| 8 | `ElepMultiMap<K, V, R>` | `Arc<RwLock<HashMap<K,Vec<V>>>>` | get, contains, contains_value, keys | insert, remove, remove_all | clear | 11 |
| 9 | `ElepRingBuf<T, R>` | `Arc<RwLock<RingBufInner>>` | get, len, capacity, to_vec | push, pop | clear | 11 |
| 10 | `ElepPriorityQueue<T, R>` | `Arc<RwLock<Vec<T>>>` (min-heap) | peek, len, is_empty | push, pop, clear, drain | — | 12 |
| 11 | `ElepLazy<T, R>` | `Arc<RwLock<LazyState<T>>>` | get, force_get, is_initialized | — | init, reset | 8 |
| 12 | `ElepCache<K, V, R>` | `Arc<RwLock<HashMap<K,CacheEntry>>>` | get, contains, len, keys | insert(ttl), remove, cleanup | clear | 12 |
| 13 | `ElepCounter<R>` | `Arc<RwLock<CounterInner>>` | get | inc, dec | set, reset | 10 |
| 14 | `ElepThrottle<R>` | `Arc<RwLock<ThrottleInner>>` | allow, remaining, reset_in | — | set_limit | 8 |
| 15 | `ElepMeter<R>` | `Arc<RwLock<MeterInner>>` | get_count, get_avg_ms, all_names | incr, timing | reset, clear | 10 |
| 16 | `ElepLatch<R>` | `Arc<RwLock<LatchInner>>` | count, is_zero, await_latch | count_down | reset | 11 |
| 17 | `ElepPubSub<T, R>` | `Arc<RwLock<PubSubInner>>` + per-sub buffer | subscribe, subscriber_count | publish | clear_subscribers | 14 |

### Typestate Access Levels

| Marker | Baca | Tulis | Admin |
|--------|------|-------|-------|
| `ElepRead` | ✅ | ❌ | ❌ |
| `ElepReadWrite` | ✅ | ✅ | ❌ |
| `ElepAdmin` | ✅ | ✅ | ✅ |

### Shared Pattern

Semua tipe memiliki:
- **`clone_ref()`** — buat handle baru (Arc::clone, bukan clone data). Semua handle lihat data yang sama.
- **`readonly()`** — constructor untuk ElepRead
- **`readwrite()`** — constructor untuk ElepReadWrite
- **Stats tracking** — `stats_reads()`, `stats_writes()`, `stats_errors()`
- **Audit log** — `ElepSecurityConfig` dengan `with_audit(n)` untuk log operasi
- **Timeout** — method `*_timeout()` untuk lock bounded

### Kapan Pakai elephant (secara umum)

- **Data sharing antar thread** — gantikan `Arc<RwLock<Vec/HashMap/String>>` manual
- **Compile-time access control** — bedakan thread read-only vs read-write di type system
- **Stats & audit** — butuh tracking operasi tanpa setup manual
- **17 tipe siap pakai** — queue, stack, cache, pub/sub, throttle, dll

### Dependencies

| Dep | Required | Untuk |
|-----|----------|-------|
| `parking_lot 0.12` | ✅ | RwLock (never poisons, fair, fast) |
| `serde 1` | ❌ (feature) | ElepValue serialization |
| `serde_json 1` | ❌ (feature) | ElepValue JSON handling |

---

## 5. owl

**Package:** `owl` | **File:** `library/owl/src/` | **Tests:** 50 (v0.4.0)

Async task scheduler — set tasks, run automatically, forget. Supports sync (`Blocking`) AND async closures via `MaybeAsync` trait.

### Modules

| Module | Pub Items | Deskripsi |
|--------|-----------|-----------|
| **owl** | `Owl`, `OwlBuilder`, `TaskBuilder` | Core scheduler + builders |
| **task** | `MaybeAsync` trait, `Blocking<F>` | Task abstraction (sync + async) |
| **scheduler** | (internal) | Task execution engine |
| **cron** | `CronExpr` | Cron expression parser |
| **group** | `GroupManager` | Task group management |
| **priority** | `Priority` | Task priority levels |
| **registry** | `TaskInfo`, `TaskKind`, `TaskStatus` | Task metadata tracking |
| **history** | `HistoryEntry`, `HistoryLog` | Execution history |
| **error** | `OwlError`, `OwlResult` | Error handling |

### Fitur

| Fitur | Deskripsi |
|-------|-----------|
| `Owl::new()` | Create scheduler |
| `OwlBuilder` | Builder pattern config |
| `TaskBuilder` | Fluent API for task creation |
| `set_once(task)` | Run task once (sync or async) |
| `set_interval(task, duration)` | Run repeatedly with interval |
| `set_cron(task, expr)` | Run on cron schedule |
| `Blocking<F>` | Wrap sync closure untuk digunakan di Owl |
| `MaybeAsync` trait | Single generic for both sync and async |
| `Priority` | Task prioritization |
| `GroupManager` | Organize tasks into groups |
| `HistoryLog` | Track execution history |
| `TaskStatus` | Monitor task state |
| Cron expression | Parse standard cron syntax |
| Graceful shutdown | Cancel all tasks on drop |
| **Implements Clone** | Cheap via Arc fields |

### Kapan Pakai

- **Periodic task** — cleanup, sync, heartbeat, health check
- **Scheduled job** — backup pukul 02:00 setiap hari
- **Delayed execution** — run task after delay
- **Task grouping** — start/stop/cancel groups of tasks
- **Mixed sync/async** — gunakan `Blocking` untuk sync code di scheduler async

### Kapan Tidak Pakai

- One-shot task sederhana — cukup `tokio::spawn`
- Complex workflow — gunakan temporal.io / `tokio-rs/loom`
- Distributed scheduling — gunakan `celery` / `rq` (Python) atau `bull` (JS)

---

## 6. compux

**Package:** `compux` | **File:** `library/compux/src/` | **Tests:** 85

Cross-platform hardware information library. Supports Windows, Linux, macOS.

### Modules

| Module | Deskripsi |
|--------|-----------|
| **cpu** | CPU info (cores, frequency, usage, model, vendor) |
| **memory** | RAM info (total, used, free, available, swap) |
| **disk** | Disk info (total, used, free, mount points, partitions) |
| **disk_io** | Disk I/O per-process (read/write bytes + count) |
| **network** | Network interfaces (name, IP, MAC, RX/TX) |
| **process** | Process list, by_name, by_pid, top_cpu, top_memory, `ProcessInfo`, `ProcessDetail` (17 fields), `DiskIo` |
| **kill** | Safe process termination (`kill`, `kill_force`, `kill_by_name`, `is_protected`) |
| **battery** | Battery status (percentage, charging, time remaining) — platform-specific |
| **os** | OS info (name, version, kernel, hostname, arch, distribution) |
| **gpu** | GPU info (name, vendor, memory, driver) — platform-specific |
| **sensor** | Temperature, fan speed, voltage — platform-specific |
| **system** | System info (hostname, uptime, boot time, OS version) |
| **win** (cfg windows) | WMI query via PowerShell Get-CimInstance + serde_json |
| **error** | `CompuxError` (6 variants: NotSupported, PermissionDenied, ProtectedProcess, Io, Parse, NotFound) |

### Fitur Unggulan

| Fitur | Platform | Detail |
|-------|----------|--------|
| Disk I/O per PID | Linux/Win/Mac | `/proc/{pid}/io`, `GetProcessIoCounters`, `proc_pidinfo` |
| Process Detail (17 fields) | All | RAM, virtual, CPU, exe path, cwd, parent PID, user, env, runtime |
| Kill with protection | All | `ElepError::ProtectedProcess` untuk sistem critical |
| GPU info | Win via PS | `Win32_VideoController` via PowerShell |
| Sensor (temp/fan/volt) | Win via PS | `MSAcpi_ThermalZoneTemperature`, `Win32_Fan` |
| Battery | Win via PS | `Win32_Battery` via PowerShell |
| Zero heavy deps | Win32 FFI raw | `OpenProcess`, `TerminateProcess`, `GetProcessIoCounters` via raw `extern "system"` (no `windows` crate) |

### Dependencies

| Dep | Required | Untuk |
|-----|----------|-------|
| `sysinfo 0.35` | ✅ | Core hardware info |
| `serde 1` | ✅ | Serialization |
| `serde_json 1` | ✅ | JSON handling |
| `libc 0.2` | ❌ unix-only | Unix FFI |

### Kapan Pakai

- **System monitoring** — butuh info CPU, RAM, disk, network
- **Process management** — list, kill, detail process
- **Dashboard** — hardware stats untuk admin panel (via `server_info` handler)
- **Cross-platform** — satu API untuk Windows, Linux, macOS
- **Disk I/O monitoring** — track read/write per process

### Kapan Tidak Pakai

- Info real-time — `sysinfo` sudah provides polling
- GPU/sensor detail — terbatas pada platform support. GPU NVIDIA/AMD detail → dedicated library
- Embedded/no-std — `sysinfo` requires std

---

## 7. shift

**Package:** `shift` | **File:** `library/shift/src/` | **Tests:** 436

Utility library dengan dua namespace: `Shift::string(...)` (string manipulation, builder pattern) dan `Shift::array(...)` (array manipulation). ~300+ methods.

### Fitur Utama

- **`Shift::string`** — builder pattern, semua transform method bisa dirantai
- **`Shift::array`** — ~155 methods untuk operasi array (construct, stats, frequency, set, search, position, random, string_vec)
- **Cow\<str\>** — zero-cost untuk chain read-only, auto-owned saat mutasi
- **~200+ string methods** — 21 kategori: case, replace, trim, padding, split, find, matching, count, transform, extract, validate, escape, mask, similarity, wrap, path, random, encode, format, surround
- **Regex optional** — di belakang feature flag `regex`
- **Glob/wildcard** — tanpa dependency external (algoritma rekursif sendiri)
- **Zero runtime deps** untuk fitur default

### Method Categories

| Kategori | Jumlah Method | Contoh |
|----------|--------------|--------|
| Case | 16 | `to_uppercase()`, `to_camel_case()`, `to_kebab_case()`, `to_pascal_case()` |
| Replace | 18 + 2 (regex) | `replace_nth()`, `replace_between()`, `replace_digits()`, `replace_whitespace()` |
| Trim | 13 | `trim()`, `strip_prefix()`, `ensure_prefix()`, `replace_prefix()` |
| Padding | 11 | `pad_left()`, `pad_center()`, `pad_zero()`, `pad_left_exact()` |
| Split | 14 | `split()`, `chars()`, `split_camelcase()`, `split_once()`, `split_words()` |
| Index | 10 | `index_of()`, `word_index()`, `positions_of()` |
| Find | 5 + 3 (regex) | `find()`, `find_between()`, `capture_groups()` |
| Matching | 10 + 1 (regex) | `match_word()`, `matches_glob()`, `matches_all_words()`, `matches_any_prefix()` |
| Count | 19 | `count()`, `count_vowels()`, `count_tabs()`, `count_uppercase()`, `count_special()` |
| Transform | 23 | `reverse()`, `collapse_spaces()`, `shuffle()`, `take()`, `drop()`, `fill()`, `splice()` |
| Extract | 16 | `before()`, `after_last()`, `extract_emails()`, `extract_urls()`, `grab()` |
| Validate | 22 | `is_alpha()`, `is_hex()`, `is_email()`, `is_url()`, `is_json()`, `has_tabs()` |
| Escape | 13 | `url_encode()`, `html_escape()`, `escape_json()`, `escape_all()`, `unescape_all()` |
| Mask | 10 | `mask_all()`, `mask_email()`, `mask_phone()`, `mask_words()` |
| Similarity | 15 | `levenshtein()`, `jaro()`, `jaro_winkler()`, `cosine_similarity()`, `jaccard()`, `damerau_levenshtein()`, `sorensen_dice()`, `overlap()`, `tversky()`, `longest_common_prefix()`, `longest_common_suffix()`, `similar_words()`, `normalized_similarity()` |
| Wrap | 3 | `word_wrap()`, `wrap_lines()`, `wrap_fill()` |
| Path | 7 | `extension()`, `basename()`, `dirname()`, `path_components()`, `tilde_expand()` |
| Random | 8 | `random_alpha()`, `random_numeric()`, `random_hex()`, `random_special()` |
| Encode | 8 | `encode_hex()`, `encode_rot13()`, `encode_morse()`, `decode_morse()` |
| Format | 12 | `comma_separated()`, `pluralize()`, `to_currency()`, `indent_lines()` |
| Surround | 10 | `surround()`, `quote()`, `double_quote()`, `wrap_in_round()`, `strip_enclosure()` |

### Contoh

```rust
use shift::Shift;

// String manipulation (builder pattern)
let s = Shift::string("  Hello   WORLD  ")
    .trim()
    .collapse_spaces()
    .to_sentence_case()
    .build();
// "Hello world"

// Mask email
let masked = Shift::string("user@example.com").mask_email().build();
// "u***@example.com"

// URL encode
let encoded = Shift::string("hello world").url_encode().build();
// "hello%20world"

// Array manipulation
let stats = Shift::array(vec![1, 2, 2, 3, 4]);
let mean = stats.mean();            // 2.4
let uniq = stats.unique();          // [1, 2, 3, 4]
let joined = Shift::array(vec![1, 2, 3]).join("-");  // "1-2-3"
```

### Module Files

#### String Modules (`src/string/`)

| File | Methods |
|------|---------|
| `case.rs` | 16 case methods |
| `replace.rs` | 18 replace + 2 regex |
| `trim.rs` | 13 trim/strip/ensure |
| `padding.rs` | 11 padding |
| `split.rs` | 14 split variants |
| `index.rs` | 10 index/position |
| `find.rs` | 5 find + 3 regex |
| `matching.rs` | 10 matching + 1 regex |
| `count.rs` | 19 count variants |
| `transform.rs` | 23 transform |
| `extract.rs` | 16 extract/partition |
| `validate.rs` | 22 validation |
| `escape.rs` | 13 escape/encode |
| `mask.rs` | 10 masking |
| `similarity.rs` | 15 similarity |
| `wrap.rs` | 3 wrap/align |
| `path.rs` | 7 path operations |
| `random.rs` | 8 random generators |
| `encode.rs` | 8 encode/decode |
| `format.rs` | 12 formatting |
| `surround.rs` | 10 surround/wrap |

#### Array Modules (`src/array/`)

| File | Methods |
|------|---------|
| `construct.rs` | 25 construct/generate |
| `stats.rs` | 29 statistik |
| `frequency.rs` | 11 frekuensi/rank |
| `set.rs` | 18 operasi set |
| `search.rs` | 21 search/sort |
| `position.rs` | 10 posisi/index |
| `random.rs` | 13 random sampling |
| `string_vec.rs` | 28 string list

### Dependensi

| Crate | Keterangan |
|-------|------------|
| `regex` (opsional) | Regex pattern |

Zero runtime dependencies untuk fitur default.

Dokumentasi: `library/shift/src/documentation/README_id.md`

---

## 8. velox — Fast, Safe, Lock-Free File I/O

**Package:** `velox` | **File:** `library/velox/src/` | **Tests:** 118 unit + 1 doctest

Pengganti `std::fs` yang aman-by-default dan efisien-by-design: tulis atomik, mmap untuk file besar, copy paralel, dan batch ratusan file dengan isolasi error — **tanpa global lock**.

### Modul

| Modul | Fitur |
|-------|-------|
| `error.rs` | `VeloxError` (11 variant), `VeloxResult<T>`, `From<std::io::Error>`, `Send + Sync` |
| `path.rs` | `sanitize_name`, `is_traversal` (ParentDir/RootDir/Prefix/absolut), `ensure_within`, `safe_join` (anti-traversal), `pretty_path` + `PathStyle` (normalisasi separator path: `Unix`, `Windows`, `UnixDouble`, `WindowsDouble`, `JsonEscaped`, `JsonWindows`) |
| `meta.rs` | `exists`, `is_file`, `is_dir`, `size`, `create_dir_all` (rekursif, idempoten), `remove` (file atau folder rekursif) |
| `read.rs` | `read`, `read_string` (UTF-8 lossy), `ChunkReader<R>` (generik; streaming chunk), `chunks(path, size)`, `chunks_range(path, off, len, size)` (streaming byte range via `Take`), `skip_bytes`, `position`, `copy_to<W: Write>` (pipe 1-buffer, tanpa alokasi/chunk) — file hilang → `NotFound(path)` |
| `atomic.rs` | `replace_file` (Windows `MoveFileExW` FFI / Unix `rename`), `AtomicWriter` (temp + fsync + commit/abort/Drop-cleanup), `Durability` (Durable/Buffered) |
| `write.rs` | `write` (atomik, auto `create_dir_all`), `write_buffered` (atomik tanpa fsync — RPS tinggi), `write_fast` (mentah), `append`, `ChunkWriter` (M2.3: streaming tulis buffered, temp+rename atomik, `finish`/`finish_buffered`) |
| `copy.rs` | `copy`, `copy_parallel` (auto-threads), `copy_batch` (error-isolation → `BatchReport{total, succeeded, failed}`), `move_file` |
| `shared.rs` | `SharedFile` — baca file yang sedang ditulis proses lain (Windows `FILE_SHARE_READ\|WRITE\|DELETE`, Unix `open` default shared) |
| `mmap.rs` | `MappedFile` — memory-mapped read-only zero-copy (`map`, `as_bytes`, `read_at`, `chunks`), `Send + Sync` |
| `aio/` (feature `async`) | **Async I/O core (fondasi file engine)**: `AsyncFile` (read_at/write_at/read_to_end/len/set_len/sync_all) + `IoQueue` (bounded concurrency via Semaphore → backpressure, `Clone`) |
| `detect.rs` | **Deteksi tipe (M2.1, port Fomo)**: `detect` (magic bytes → `DetectedType{mime, ext, description}`), `detect_file` (512 byte pertama), 130+ signature, special case WebP/AVI/WAV/MKV-WebM/Office/APK/JAR, 9 kategori (`is_image/video/audio/document/archive/font/database/certificate/dangerous`), `validate_extension`, `FileValidationError` — zero-dep, always-on |
| `binary.rs` | **Binary & teks (M2.2)**: `is_binary`/`is_text` (heuristik NUL+printable), `encode_hex`/`encode_hex_upper`/`decode_hex`, `encode_base64`/`decode_base64` (whitespace-tolerant) + endian read/write `u16/u32/u64/i16/i32/i64/f32/f64` LE/BE (`velox::binary::*`) |

### Fitur Cargo

| Fitur | Deskripsi |
|-------|-----------|
| `mmap` (default) | Aktifkan modul `mmap.rs` (dep `memmap2`) |
| `async` (default) | Aktifkan modul `aio/` (dep `tokio` — AsyncFile + IoQueue) |

### Pemakaian

```rust
use velox::prelude::*;

// sync leaf-ops
let path = velox::join("octopus/upload", "photo.jpg")?;  // anti-traversal
velox::write_buffered(&path, bytes)?;                    // atomik, tanpa fsync (RPS tinggi)

// async engine core (tokio)
let mut f = AsyncFile::create("f.bin").await?;
f.write_all_at(&buf, 0).await?;
let q = IoQueue::new(64);                                 // max 64 op bersamaan
let bytes = q.read_at("f.bin", 0, 4096).await?;           // backpressure otomatis
```

Benchmark: `cargo run -p velox --example bench_async [concurrency] [ops]` · `cargo run -p velox --example bench_chunks [size_mb]`

### Dokumentasi

- **Panduan lengkap (ID):** `src/documentation/README_id.md` — format sama dengan shift (header versi/test, Daftar Isi, kategori API lengkap + contoh, Feature Flags, Tips & Trik, Referensi Cepat).
- **Complete guide (EN):** `src/documentation/README_en.md` — padanan bahasa Inggris.
- **Verifikasi contoh:** `examples/api_demo.rs` (semua kategori API, output deterministik) → `examples/api_output.txt`. Setiap `// Output:` di README diverifikasi dari file ini.

---

## 9. kitmap — Embedded Document Store (.kitmap)

**Package:** `kitmap` | **File:** `library/kitmap/src/` | **Tests:** 134 unit + 1 ignored + 11 doctest

Embedded document store single-file untuk JSON documents — query pakai `json!{}` macro (serupa MongoDB). **Format V3 (hybrid)**: index B+Tree fixed 4KB ditulis **pwrite in-place** (`FileExt::write_at`, handle persisten, fsync opsional di mode durable); data page yang penuh di-`seal` → dikompres **zstd level 3** → di-append sebagai blok variable-length di **cold region** (`[magic "KMB1"][data_id][len][kind][crc32][zstd(payload)]`, di-cache di `block_index` RAM); blok ber-kind `KIND_SNAPPY` (file V3 lama) tetap terbaca. Satu data page aktif (hot slot 4KB uncompressed) di ujung file. Index dipisah cold region oleh **slack reserve ~3MB**; saat index mendekatinya, insert memicu **auto-compact** (`index_space_exhausted`). Target 1GB, single-process, `parking_lot::RwLock` per collection. **Schema opsional**: `open_with_schema<T>` membuat semua API write mengikuti struct `T`; file tidak sesuai otomatis dimigrasi ke `{path}.old`. **Auto-recreate**: bila file dihapus saat runtime, operasi berikutnya yang menyentuh disk membuat ulang file di path yang sama dari state RAM (header + cache). *Batasan: page lazy-load, recreate hanya mempertahankan page yang ter-cache — baca `query().collect()` sekali di awal sesi agar cache penuh.* **Bounded RAM cache** (LRU) via `KitmapOptions { cache_limit_bytes }`; **cross-process lock** sidecar `{path}.kitlock` (fs4). **Secondary index**: `create_index(field)`/`drop_index(field)`/`indexes()` + `KitmapOptions { indexes }` (builder `with_index(field)`) — index di-open-time di-build dari dokumen yang ada; pada varian create (`create_opt`/`create_with_schema_opt`) field `indexes` di-**pre-register** sebagai index kosong di catalog sejak file dibuat. B+Tree sekunder persisten dengan key `Vec<u8>` sortable (Eq/In/range dipercepat; query lain fallback full-scan yang tetap benar). **Info store**: `info()` → `StoreInfo` (Serialize): semua field header V3 (`HeaderInfo`), ukuran file, daftar index aktif (`IndexInfo`), dan opsi buka (cache/lock).

### Modul

| Modul | Fitur |
|-------|-------|
| `error.rs` | `KitmapError` (10 variant, termasuk `Schema`), `KitmapResult<T>`, `From<std::io::Error>` + `From<VeloxError>` |
| `format.rs` | `Header` (magic `KMAP`, **128B** V3: `doc_count`, `root_page_id`, `free_page_id`, `next_page_id`, `schema_fingerprint` byte 44..52, `active_data_page`, `next_data_page_id`, `cold_start_offset`, `hot_slot_offset`), `ColdBlockMeta` (`COLD_MAGIC "KMB1"`, `BLOCK_HEADER_SIZE=24`, `KIND_SNAPPY=0` legacy, `KIND_ZSTD=1` default, `DEFAULT_ZSTD_LEVEL=3`) + `encode_cold_block`/`decode_cold_block` (zstd default / snappy legacy + crc32), `DocRecord` (id/deleted/json_bytes/checksum), `PageId`, `PAGE_SIZE=4096`, `SLACK_SIZE=3MB`, `INDEX_SPACE_THRESHOLD` |
| `storage.rs` | `Storage::open` (buat baru bila belum ada + root page), **V3 hybrid**: `block_index` (direktori blok cold offset+len; **cache menyimpan page mentah hasil dekompres** — dekompres zstd + crc hanya saat cache-miss), `hot_slot` (page data aktif 4KB uncompressed), `append_hot`/`seal_hot`/`append_cold_block` (kompresi zstd), `read_data_page` (hot dari RAM / cold via cache page mentah), `index_space_exhausted` (pemicu auto-compact), `allocate_page` (index), `read_page`/`write_page_buffered`/`write_page_fast` (pwrite in-place, fsync bila buffered), `mark_record_deleted`, `flush_header`, `reload` (compact, reopen handle), **auto-recreate** (file hilang saat runtime → dibuat ulang otomatis dari state RAM di path yang sama, tanpa reset data), **bounded cache LRU** (`StorageOptions { cache_limit_bytes }`, lazy load + eviction byte-based), **cross-process lock** (`{path}.kitlock` via `fs4`, `lock: bool`), free-list |
| `btree.rs` | `BTree` — B+Tree on-disk untuk primary key: `insert` (split otomatis), `search`, `range_scan`, `delete` (hapus key + tandai record deleted); internal = separator keys + child pages, leaf = keys + doc offsets + `next_leaf` chain |
| `sindex.rs` | `SIndex` — B+Tree sekunder persisten (secondary index): key `Vec<u8>` **sortable** (`encode_key` kind null/bool/num/str + `sortable_f64`), leaf/internal split (SPLIT_BYTES), `range` (persis/prefiks/rentang, dedup), **catalog page type 2** (`catalog_all/fields/map/set/remove`, root di header `secondary_root` 84..92), zero-page = leaf kosong |
| `query.rs` | `parse_where(json!{})` → `Filter` AST: equality, operator objek (`>`, `<`, `>=`, `<=`, `!=`, `in`, `not_in`), `$or`; nested field `"address.city"`; `QueryBuilder` (`which/sort/sort_desc/limit/matches`); **query planner secondary index** `candidate_offsets` (Eq/In/range pada konjungsi AND memakai index; Or/Ne/NotIn/non-encodable → fallback full-scan) |
| `api.rs` | `Kitmap` (open/open_opt/open_with_schema/create/create_with_schema/**create_opt**/**create_with_schema_opt**/clone_ref/insert/insert_fast/get_by_id/update_by_id/update_by_filter/update/delete_by_id/delete_by_filter/delete/query/count/**info**/compact/flush/**create_index**/**drop_index**/**indexes**), `KitmapOptions` (cache_limit_bytes/lock/indexes + builder `with_index(field)`/`with_cache_limit_bytes(bytes)`/`with_lock(bool)`), `StoreInfo`/`HeaderInfo`/`IndexInfo` (hasil `info()` — header V3 + ukuran file + index aktif + opsi buka, `Serialize`), `QueryHandle`, `UpdateHandle`, `DeleteHandle`, `Document` |

### Pemakaian

```rust
use kitmap::prelude::*;
use serde_json::json;

let db = Kitmap::open("data/users.kitmap")?;
db.insert(json!({"id": 1, "name": "ali", "age": 30}))?;
db.insert_fast(json!({"id": 2, "name": "budi", "age": 25}))?;

let users = db.query()
    .which(json!({"age": {">": 25, "<=": 35}}))
    .unwrap()          // which return Result (parse filter)
    .sort("age")
    .collect()?;       // KitmapResult<Vec<Document>>
```

### Catatan Desain

- **Root page** (empty leaf) ditulis saat file baru dibuat (`next_page_id` mulai dari 1) — `search` pertama di insert (cek duplicate) tidak boleh gagal baca page 0.
- **Separator key internal = key dokumen nyata** → `search` exact-match separator turun ke `children[idx+1]`.
- **Delete leaf** menghapus `keys[idx]` DAN `data_offsets[idx]` bersamaan.
- **Compact**: tulis file baru (state RAM: header + index + blok cold + hot slot) → rename → `Storage::reload()` (clear cache + re-read header); juga dipicu **otomatis** saat index mendekati cold region (`index_space_exhausted`).
- **Secondary index**: B+Tree sekunder persisten per field ter-index — key `Vec<u8>` sortable, duplicate key diizinkan; maintenance otomatis di insert/delete/compact; query planner memakai index hanya utk Eq/In/range pada konjungsi `AND`, selainnya fallback full-scan (hasil tetap benar).

### Dokumentasi Lengkap

- Panduan lengkap (ID): `library/kitmap/src/documentation/README_id.md`
- Complete guide (EN): `library/kitmap/src/documentation/README_en.md`

---

## 10. ttime

**Package:** `ttime` | **File:** `library/ttime/src/lib.rs` | **Tests:** 15 unit + 5 doctest

Utilitas waktu untuk Rust — parsing otomatis, formatting, aritmatika calendar-correct, durasi, rentang, perbandingan, business day, umur, dan humanize (EN/ID). Dibungkus `DateTime<Local>` (`chrono 0.4`).

### Fitur Utama

| Fitur | Deskripsi |
|-------|-----------|
| `Time::from_str` | Parsing otomatis 15+ format (ISO 8601, RFC 3339/2822, `YYYY-MM-DD`, `DD/MM/YYYY HH:mm`, `HH:mm:ss`, relatif `"2 hours ago"`, dst.) |
| `Time::format` | 25+ token (`YYYY`, `MMMM`, `dddd`, `D`, `HH`, `mm`, `ss`, `X`, `A`, `Z`, `Q`, dst.) — tokenizer satu-pass **greedy longest-match** (sejak 2026-08-09): nilai hasil tidak pernah di-scan ulang, jadi `"dddd, D MMMM YYYY"` → `"Saturday, 7 June 2025"` |
| `Time::strftime` | Format bebas teks ala C (workaround untuk huruf token di literal) |
| Aritmatika | `add_years/months/days`, calendar-correct (clamp `Jan 31 + 1M` → `Feb 28/29`) |
| `TimeDuration` | `of_*`, `total_*`, `humanize()` EN/ID |
| `TimeRange` | Iterable, `intersect`, `union`, `contains` |
| Business day & umur | `business_days_between`, `is_weekday`, `age` |
| Relatif/humanize | `time_ago`, `time_until`, `DurationObject` |
| Legacy | `get_time`, `format_time` (alias) |
| Modul-level | `min_time`, `max_time`, `min_of`, `max_of`, `sort_times`, `each_unit`, `range`, `duration`, `parse`, `is_valid` |
| `TimeError` | Error enum + `From<chrono::ParseError>` |

### Contoh

```rust
use ttime::Time;

let t = Time::from_str("2025-06-07 14:30:45").unwrap();
assert_eq!(t.format("YYYY-MM-DD HH:mm:ss"), "2025-06-07 14:30:45");
assert_eq!(t.format("dddd, D MMMM YYYY"), "Saturday, 7 June 2025");
assert_eq!(t.to_utc_string(), "2025-06-07T07:30:45Z"); // asumsi +07:00
```

### Kapan Pakai

- **Format/parse tanggal** dengan banyak format input
- **Aritmatika tanggal** yang calendar-correct (akhir bulan, tahun kabisat)
- **Durasi/rentang** dan selisih dalam satuan yang nyaman
- **Humanize** (EN/ID) untuk teks UI
- **Business day** & umur

### Kapan Tidak Pakai

- Kebutuhan timezone ekstensif (DST calendar) — `Time` berbasis lokal
- Parsing ekspresi durasi kompleks (`P1Y2M3DT4H`) — gunakan `chrono::Duration`/kustom
- Timestamp log level rendah — cukup `SystemTime::now()` / `chrono::Utc`

### Dokumentasi

- Panduan lengkap (ID): `library/ttime/src/documentation/README_id.md`
- Complete guide (EN): `library/ttime/src/documentation/README_en.md`

---

## Dependency Graph

```
octopus (binary)
├── cos        — macros
├── extcp      — TCP networking
├── hash_g     — hashing/crypto
├── elephant   — thread-safe state
├── owl        — task scheduler
├── compux     — hardware info
├── shift      — string & array manipulation
├── velox      — fast, safe, lock-free file I/O
├── kitmap     — embedded document store (.kitmap)
└── ttime      — time utility

elephant:
├── parking_lot (wajib)
└── serde + serde_json (optional, feature "serde")

extcp:
├── tokio, serde, serde_json, bincode, bytes
├── zstd (compression)
├── ahash, parking_lot, socket2, ctrlc
└── libc + monoio (Linux only)

compux:
├── sysinfo, serde, serde_json
└── libc (unix only)

velox:
└── memmap2 (optional, feature "mmap")
    (tokio optional, feature "async"; detect zero-dep, tanpa feature)

cos:
├── serde_json, regex

owl:
├── tokio, parking_lot

shift:
├── regex (optional)

hash_g:
├── aes-gcm, chacha20poly1305, base64, hex
├── sha1, sha2, sha3, md-5, ripemd, blake2
├── hmac, pbkdf2, scrypt, argon2
├── rand, rand_core, subtle, digest
└── serde, serde_json

kitmap:
├── velox (read/map + pwrite in-place per page via std fs)
├── serde, serde_json, bincode
└── parking_lot, uuid, crc32fast

ttime:
└── chrono (DateTime<Local>)
```

---

## Cara Menggunakan di octopus (main.rs)

Semua library sudah terdaftar di workspace `Cargo.toml` dan siap digunakan:

```rust
use cos::*;                    // macros
use extcp::{TcpServer, Router}; // TCP networking
use hash_g::{sha256, cram};    // hashing
use elephant::ElepVec;          // shared state
use owl::Owl;                   // task scheduler
use compux::{cpu, memory};      // hardware info
use shift::Shift;               // string & array manipulation
use velox::prelude::*;          // fast, safe, lock-free file I/O
use kitmap::prelude::*;         // embedded document store
use ttime::Time;                // time utility (parsing, formatting, durasi)
```
