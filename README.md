# 📚 Library Workspace — octopus

> Cargo workspace with **10 library crates**. Total ~207+ tests (elephant) + ~110 tests (extcp) + ~85 tests (compux) + ~436 tests (shift) + ~62 tests (cos) + ~50 tests (owl) + 118+1 tests (velox) + 134+1 tests (kitmap) + 15+5 tests (ttime) = **1217+ tests**.

---

## Table of Contents

| # | Library | Version | Description |
|---|---------|---------|-------------|
| 1 | [cos](#1-cos) | 0.1.0 | 141 utility macros |
| 2 | [extcp](#2-extcp) | 0.1.0 | Async TCP networking library |
| 3 | [hash_g](#3-hash_g) | 0.1.0 | Hash, encrypt, token library |
| 4 | [elephant](#4-elephant) | 0.1.0 | Thread-safe shared state (17 types) |
| 5 | [owl](#5-owl) | 0.4.0 | Async task scheduler |
| 6 | [compux](#6-compux) | 0.1.0 | Cross-platform hardware info |
| 7 | [shift](#7-shift) | 0.1.0 | Utility library — `Shift::string` + `Shift::array` (~300+ methods) |
| 8 | [velox](#8-velox) | 0.1.0 | Fast, safe, lock-free file I/O — `std::fs` replacement |
| 9 | [kitmap](#9-kitmap) | 0.1.0 | Embedded document store (.kitmap, `json!{}` query) |
| 10 | [ttime](#10-ttime) | 0.2.0 | Time utility — parsing, formatting, duration, range, business day, humanize EN/ID |

---

## 1. cos

**Package:** `cos` | **File:** `library/cos/src/index.rs` | **Tests:** ~62

Utility macro library — 141 macros in a single file. Each macro uses `#[macro_export]`, callable via `cos::macro_name!(...)`.

### Macro Categories

| Category | Count | Examples |
|----------|-------|----------|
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

### When to Use

- **Need a shorthand** for standard Rust operations (hashmap literal, clamp, etc.)
- **Want shorter code** without helper functions
- **Environment variables** with safe defaults
- **Quick string manipulation** (case conversion, regex)
- **Quick debugging** (dump variable, trace)

---

## 2. extcp

**Package:** `extcp` | **File:** `library/extcp/src/` | **Tests:** ~110 (39 async + 71 sync, plus 48 pre-existing)

Async TCP networking library. Protocol: length-prefixed frames (4-byte LE u32), bincode-serialized Request/Response, zstd compression support.

### Module Structure

| Module | Pub Items | Description |
|--------|-----------|-------------|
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

### Key Features

| Feature | Status | Description |
|---------|--------|-------------|
| BufWriter + FrameReader | ✅ | I/O buffering optimization |
| Arc\<str\> + AHashMap | ✅ | Memory optimization |
| write_vectored | ✅ | Vectored I/O write |
| bincode v2 serde | ✅ | Compact binary serialization |
| Thread-per-core | ✅ | Core isolation |
| Linux TCP optimization | ✅ | 3 presets (low_latency, throughput, balanced) |
| io_uring backend | ✅ (Linux) | Monoio-based async I/O |
| Streaming compression | ✅ | FLAG_CHUNKED, 64KB chunks |

### When to Use

- **Building a TCP server/client** from scratch with binary protocol
- **Need routing** with middleware chain (Express.js-like)
- **Connection pooling** for efficiency
- **Broadcast pattern** (publish to many connections)
- **High-performance TCP** with io_uring on Linux
- **Compression** for bandwidth-sensitive applications

### When NOT to Use

- HTTP/HTTPS — use `axum`/`actix-web`/`hyper`
- WebSocket — use `tokio-tungstenite`
- gRPC — use `tonic`

---

## 3. hash_g

**Package:** `hash_g` | **File:** `library/hash_g/src/lib.rs` | **Tests:** ~19+ (lib.rs)

Hash, encryption, token, and cryptography library — ported from Go `hashG`.

### Features

| Category | Pub Functions/Structs | Description |
|----------|----------------------|-------------|
| **Hash functions** | `md5`, `sha1`, `sha224`, `sha256`, `sha384`, `sha512`, `sha3_224/256/384/512`, `ripemd160`, `blake2b512`, `blake2s256`, `hsm` | 12+ hash algorithms |
| **Base64** | `base64_encode`, `base64_decode` | Encode/decode Base64 |
| **Encryption** | `stir`, `separate` | Multi-layer AES-GCM + XChaCha20-Poly1305 |
| **Random** | `random(length, chars)` | Random string generator |
| **Password** | `aps_lock`, `aps_unlock` | Argon2id-based encryption |
| **Token** | `generate_token`, `open_token` | Token generation/verification |
| **CRAM** | `cram`, `cram_fast`, `cram_auth`, `cram_heavy`, `CramOptions`, `CramAlgo`, `CramStretch` | Deterministic key derivation (4-step) |
| **TioToken** | `tio_token`, `tio_verification`, `tio_token_meta`, `tio_token_is_expired`, `tio_token_ttl`, `tio_token_remaining_string`, `TioTokenInput`, `TioVerifyInput`, `VerifyResult`, `TioHeader` | JSON token signed with CRAM |
| **Utility** | `now_unix`, `AnyValue`, `ExpireType`, `HashGError` | Helper types |

### Key Types

| Type | Description |
|------|-------------|
| `HashGError` | Error enum (5 variants: InvalidInput, Encode, Decode, Crypto, Expired) |
| `AnyValue` | Union type: String, Int, Float, Bool, JSON |
| `CramOptions` | CRAM configuration (algo, stretch, pepper, length) |
| `CramAlgo` | Sha256, Sha512, Blake2b, Blake2s |
| `CramStretch` | None, Light, Standard, Heavy |
| `TioTokenInput` | Input for tio_token (payload, private_key, expire_type, ttl, metadata) |
| `TioHeader` | TioToken header (version, algo, expire_type) |
| `VerifyResult` | Verification result (valid, payload, metadata) |

### When to Use

- **Hash** data (password, checksum, integrity verification)
- **Encryption/decryption** with AES-GCM / XChaCha20-Poly1305
- **Token generation** with CRAM signature
- **Password hashing** with Argon2id
- **Random** string/token generation
- **Stir/Separate** — multi-layer encryption (Go port)

---

## 4. elephant

**Package:** `elephant` | **File:** `library/elephant/src/` | **Tests:** 207+ (91 new + 100 old)

Thread-safe shared state library. All types use `Arc<parking_lot::RwLock<...>>` + **typestate pattern** (ElepRead / ElepReadWrite / ElepAdmin).

### Feature Flags

| Feature | Default | Effect |
|---------|---------|--------|
| `serde` | ❌ | Enable `ElepValue` (serde_json::Value) |

### 17 Data Types

| # | Type | Structure | READ | WRITE | ADMIN | Tests |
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

| Marker | Read | Write | Admin |
|--------|------|-------|-------|
| `ElepRead` | ✅ | ❌ | ❌ |
| `ElepReadWrite` | ✅ | ✅ | ❌ |
| `ElepAdmin` | ✅ | ✅ | ✅ |

### Shared Pattern

All types share:
- **`clone_ref()`** — create new handle (Arc::clone, not data clone). All handles share the same data.
- **`readonly()`** — constructor for ElepRead
- **`readwrite()`** — constructor for ElepReadWrite
- **Stats tracking** — `stats_reads()`, `stats_writes()`, `stats_errors()`
- **Audit log** — `ElepSecurityConfig` with `with_audit(n)` for operation logging
- **Timeout** — `*_timeout()` methods for bounded lock acquisition

### When to Use elephant (General)

- **Data sharing between threads** — replace manual `Arc<RwLock<Vec/HashMap/String>>`
- **Compile-time access control** — distinguish read-only vs read-write threads in the type system
- **Stats & audit** — need operation tracking without manual setup
- **17 ready-to-use types** — queue, stack, cache, pub/sub, throttle, etc.

### Dependencies

| Dep | Required | Purpose |
|-----|----------|---------|
| `parking_lot 0.12` | ✅ | RwLock (never poisons, fair, fast) |
| `serde 1` | ❌ (feature) | ElepValue serialization |
| `serde_json 1` | ❌ (feature) | ElepValue JSON handling |

---

## 5. owl

**Package:** `owl` | **File:** `library/owl/src/` | **Tests:** 50 (v0.4.0)

Async task scheduler — set tasks, run automatically, forget. Supports sync (`Blocking`) AND async closures via `MaybeAsync` trait.

### Modules

| Module | Pub Items | Description |
|--------|-----------|-------------|
| **owl** | `Owl`, `OwlBuilder`, `TaskBuilder` | Core scheduler + builders |
| **task** | `MaybeAsync` trait, `Blocking<F>` | Task abstraction (sync + async) |
| **scheduler** | (internal) | Task execution engine |
| **cron** | `CronExpr` | Cron expression parser |
| **group** | `GroupManager` | Task group management |
| **priority** | `Priority` | Task priority levels |
| **registry** | `TaskInfo`, `TaskKind`, `TaskStatus` | Task metadata tracking |
| **history** | `HistoryEntry`, `HistoryLog` | Execution history |
| **error** | `OwlError`, `OwlResult` | Error handling |

### Features

| Feature | Description |
|---------|-------------|
| `Owl::new()` | Create scheduler |
| `OwlBuilder` | Builder pattern config |
| `TaskBuilder` | Fluent API for task creation |
| `set_once(task)` | Run task once (sync or async) |
| `set_interval(task, duration)` | Run repeatedly with interval |
| `set_cron(task, expr)` | Run on cron schedule |
| `Blocking<F>` | Wrap sync closure for use in Owl |
| `MaybeAsync` trait | Single generic for both sync and async |
| `Priority` | Task prioritization |
| `GroupManager` | Organize tasks into groups |
| `HistoryLog` | Track execution history |
| `TaskStatus` | Monitor task state |
| Cron expression | Parse standard cron syntax |
| Graceful shutdown | Cancel all tasks on drop |
| **Implements Clone** | Cheap via Arc fields |

### When to Use

- **Periodic task** — cleanup, sync, heartbeat, health check
- **Scheduled job** — backup at 02:00 every day
- **Delayed execution** — run task after a delay
- **Task grouping** — start/stop/cancel groups of tasks
- **Mixed sync/async** — use `Blocking` for sync code in async scheduler

### When NOT to Use

- Simple one-shot task — just use `tokio::spawn`
- Complex workflow — use temporal.io / `tokio-rs/loom`
- Distributed scheduling — use `celery` / `rq` (Python) or `bull` (JS)

---

## 6. compux

**Package:** `compux` | **File:** `library/compux/src/` | **Tests:** 85

Cross-platform hardware information library. Supports Windows, Linux, macOS.

### Modules

| Module | Description |
|--------|-------------|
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

### Key Features

| Feature | Platform | Detail |
|---------|----------|--------|
| Disk I/O per PID | Linux/Win/Mac | `/proc/{pid}/io`, `GetProcessIoCounters`, `proc_pidinfo` |
| Process Detail (17 fields) | All | RAM, virtual, CPU, exe path, cwd, parent PID, user, env, runtime |
| Kill with protection | All | `ElepError::ProtectedProcess` for system-critical processes |
| GPU info | Win via PS | `Win32_VideoController` via PowerShell |
| Sensor (temp/fan/volt) | Win via PS | `MSAcpi_ThermalZoneTemperature`, `Win32_Fan` |
| Battery | Win via PS | `Win32_Battery` via PowerShell |
| Zero heavy deps | Win32 FFI raw | `OpenProcess`, `TerminateProcess`, `GetProcessIoCounters` via raw `extern "system"` (no `windows` crate) |

### Dependencies

| Dep | Required | Purpose |
|-----|----------|---------|
| `sysinfo 0.35` | ✅ | Core hardware info |
| `serde 1` | ✅ | Serialization |
| `serde_json 1` | ✅ | JSON handling |
| `libc 0.2` | ❌ unix-only | Unix FFI |

### When to Use

- **System monitoring** — need CPU, RAM, disk, network info
- **Process management** — list, kill, process details
- **Dashboard** — hardware stats for admin panel (via `server_info` handler)
- **Cross-platform** — single API for Windows, Linux, macOS
- **Disk I/O monitoring** — track read/write per process

### When NOT to Use

- Near real-time info — `sysinfo` already provides polling
- GPU/sensor details — limited by platform support. NVIDIA/AMD GPU details → dedicated library
- Embedded/no-std — `sysinfo` requires std

---

## 7. shift

**Package:** `shift` | **File:** `library/shift/src/` | **Tests:** 436

Utility library with two namespaces: `Shift::string(...)` (string manipulation, builder pattern) and `Shift::array(...)` (array manipulation). ~300+ methods.

### Key Features

- **`Shift::string`** — builder pattern, all transform methods chainable
- **`Shift::array`** — ~155 methods for array operations (construct, stats, frequency, set, search, position, random, string_vec)
- **Cow\<str\>** — zero-cost for read-only chains, auto-owned on mutation
- **~200+ string methods** — 21 categories: case, replace, trim, padding, split, find, matching, count, transform, extract, validate, escape, mask, similarity, wrap, path, random, encode, format, surround
- **Optional regex** — behind `regex` feature flag
- **Glob/wildcard** — no external dependency (own recursive algorithm)
- **Zero runtime deps** for default feature set

### Method Categories

| Category | Methods | Examples |
|----------|---------|----------|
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

### Example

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
| `stats.rs` | 29 statistics |
| `frequency.rs` | 11 frequency/rank |
| `set.rs` | 18 set operations |
| `search.rs` | 21 search/sort |
| `position.rs` | 10 position/index |
| `random.rs` | 13 random sampling |
| `string_vec.rs` | 28 string list |

### Dependencies

| Crate | Description |
|-------|-------------|
| `regex` (optional) | Regex pattern |

Zero runtime dependencies for default feature set.

Documentation: `library/shift/src/documentation/README_en.md`

---

## 8. velox — Fast, Safe, Lock-Free File I/O

**Package:** `velox` | **File:** `library/velox/src/` | **Tests:** 118 unit + 1 doctest

Safe-by-default and efficient-by-design `std::fs` replacement: atomic writes, mmap for large files, parallel copy, batch processing with error isolation — **no global lock**.

### Modules

| Module | Features |
|-------|-------|
| `error.rs` | `VeloxError` (11 variants), `VeloxResult<T>`, `From<std::io::Error>`, `Send + Sync` |
| `path.rs` | `sanitize_name`, `is_traversal`, `ensure_within`, `safe_join` (anti-traversal), `pretty_path` + `PathStyle` (path separator normalization: `Unix`, `Windows`, `UnixDouble`, `WindowsDouble`, `JsonEscaped`, `JsonWindows`) |
| `meta.rs` | `exists`, `is_file`, `is_dir`, `size`, `create_dir_all` (recursive, idempotent), `remove` (file or recursive dir) |
| `read.rs` | `read`, `read_string`, `ChunkReader<R>`, `chunks`, `chunks_range`, `skip_bytes`, `position`, `copy_to` |
| `atomic.rs` | `replace_file`, `AtomicWriter`, `Durability` (Durable/Buffered) |
| `write.rs` | `write` (atomic), `write_buffered` (no fsync — high RPS), `write_fast`, `append`, `ChunkWriter` |
| `copy.rs` | `copy`, `copy_parallel`, `copy_batch` → `BatchReport`, `move_file` |
| `shared.rs` | `SharedFile` — read files being written by other processes |
| `mmap.rs` | `MappedFile` — memory-mapped read-only zero-copy |
| `aio/` (feature `async`) | `AsyncFile` + `IoQueue` (bounded concurrency via Semaphore) |
| `detect.rs` | Type detection (130+ signatures, zero-dep): `detect`, `detect_file`, `validate_extension`, 9 categories |
| `binary.rs` | `is_binary`/`is_text`, hex, base64, endian read/write |

Docs: `src/documentation/README_en.md` (ID mirror: `README_id.md`) · Examples: `examples/api_demo.rs` → `examples/api_output.txt`

---

## 9. kitmap — Embedded Document Store (.kitmap)

**Package:** `kitmap` | **File:** `library/kitmap/src/` | **Tests:** 134 unit + 1 ignored + 11 doctest

Single-file embedded document store for JSON documents with `json!{}` macro query (MongoDB-like). **Format V3 (hybrid)**: fixed 4KB B+Tree index written **pwrite in-place** (`FileExt::write_at`, persistent handle, optional fsync in durable mode); full (sealed) data pages are **zstd level 3-compressed** and appended as variable-length blocks in the **cold region** (`[magic "KMB1"][data_id][len][kind][crc32][zstd(payload)]`, cached in the `block_index` RAM cache); blocks with kind `KIND_SNAPPY` (older V3 files) are still decoded. One active data page (4KB uncompressed hot slot) sits at the end of the file. The index is separated from the cold region by a **~3MB slack reserve**; when the index gets close, an insert triggers **auto-compact** (`index_space_exhausted`). 1GB target, single-process, `parking_lot::RwLock` per collection. **Optional schema**: `open_with_schema<T>` makes every write API follow struct `T`; non-conforming files are auto-migrated to `{path}.old`. **Auto-recreate**: if the file is deleted at runtime, the next operation that touches disk recreates it at the same path from RAM state (header + cache). *Limitation: pages load lazily, so recreate keeps only cached pages — call `query().collect()` once at session start for a full cache.* **Bounded RAM cache** (LRU) via `KitmapOptions { cache_limit_bytes }`; **cross-process lock** sidecar `{path}.kitlock` (fs4). **Secondary index**: `create_index(field)`/`drop_index(field)`/`indexes()` + `KitmapOptions { indexes }` (builder `with_index(field)`) — open-time indexes are built from existing documents; on the create variants (`create_opt`/`create_with_schema_opt`) the `indexes` fields are **pre-registered** as empty indexes in the catalog when the file is created. Persistent secondary B+Tree with sortable `Vec<u8>` keys (speeds up Eq/In/range; other queries fall back to a still-correct full scan). **Store info**: `info()` → `StoreInfo` (Serialize): all V3 header fields (`HeaderInfo`), file size, active index list (`IndexInfo`), and open options (cache/lock).

### Modules

| Module | Features |
|-------|-------|
| `error.rs` | `KitmapError` (10 variants, incl. `Schema`), `KitmapResult<T>` |
| `format.rs` | `Header` (magic `KMAP`, **128B** V3: `doc_count`, `root_page_id`, `free_page_id`, `next_page_id`, `schema_fingerprint` bytes 44..52, `active_data_page`, `next_data_page_id`, `cold_start_offset`, `hot_slot_offset`), `ColdBlockMeta` (`COLD_MAGIC "KMB1"`, `BLOCK_HEADER_SIZE=24`, `KIND_SNAPPY=0` legacy, `KIND_ZSTD=1` default, `DEFAULT_ZSTD_LEVEL=3`) + `encode_cold_block`/`decode_cold_block` (zstd default / snappy legacy + crc32), `DocRecord`, `PageId`, `PAGE_SIZE=4096`, `SLACK_SIZE=3MB`, `INDEX_SPACE_THRESHOLD` |
| `storage.rs` | `Storage::open`, **V3 hybrid**: `block_index` (cold-block directory offset+len; **cache stores decoded raw pages** — zstd decompress + crc only on cache miss), `hot_slot` (active 4KB uncompressed data page), `append_hot`/`seal_hot`/`append_cold_block` (zstd compression), `read_data_page` (hot from RAM / cold via raw-page cache), `index_space_exhausted` (auto-compact trigger), `allocate_page` (index), `read_page`/`write_page_buffered`/`fast` (pwrite in-place, fsync when buffered), `mark_record_deleted`, `flush_header`, `reload` (compact, reopen handle), **auto-recreate** (missing file at runtime → recreated from RAM state at same path, no reset), **bounded LRU cache** (`StorageOptions { cache_limit_bytes }`, lazy load + byte-based eviction), **cross-process lock** (`{path}.kitlock` via `fs4`, `lock: bool`), free-list |
| `btree.rs` | `BTree` — B+Tree for primary key: insert (auto split), search, range_scan, delete (remove key + mark record deleted) |
| `sindex.rs` | `SIndex` — persistent secondary B+Tree: **sortable** `Vec<u8>` keys (`encode_key` kind null/bool/num/str + `sortable_f64`), leaf/internal split (SPLIT_BYTES), `range` (exact/prefix/bounds, dedup), **catalog page type 2** (`catalog_all/fields/map/set/remove`, root in header `secondary_root` 84..92), zero-page = empty leaf |
| `query.rs` | `parse_where(json!{})` → `Filter` AST: `=`, `!=`, `>`, `<`, `>=`, `<=`, `in`, `not_in`, `$or`; nested fields (`"address.city"`); `QueryBuilder` (`which/sort/sort_desc/limit/matches`); **secondary-index query planner** `candidate_offsets` (Eq/In/range on AND conjunctions use the index; Or/Ne/NotIn/non-encodable → full-scan fallback) |
| `api.rs` | `Kitmap` (open/open_opt/open_with_schema/create/create_with_schema/**create_opt**/**create_with_schema_opt**/clone_ref/insert/insert_fast/get_by_id/update_by_id/update_by_filter/update/delete_by_id/delete_by_filter/delete/query/count/**info**/compact/flush/**create_index**/**drop_index**/**indexes**), `KitmapOptions` (cache_limit_bytes/lock/indexes + builder `with_index(field)`/`with_cache_limit_bytes(bytes)`/`with_lock(bool)`), `StoreInfo`/`HeaderInfo`/`IndexInfo` (`info()` result — V3 header + file size + active indexes + open options, `Serialize`), `QueryHandle`, `UpdateHandle`, `DeleteHandle`, `Document` |

### Usage

```rust
use kitmap::prelude::*;
use serde_json::json;

let db = Kitmap::open("data/users.kitmap")?;
db.insert(json!({"id": 1, "name": "ali", "age": 30}))?;
db.insert_fast(json!({"id": 2, "name": "budi", "age": 25}))?;

let users = db.query()
    .which(json!({"age": {">": 25, "<=": 35}}))
    .unwrap()          // which returns Result (filter parse)
    .sort("age")
    .collect()?;       // KitmapResult<Vec<Document>>
```

### Design Notes

- **Root page** (empty leaf) is written when a new file is created (`next_page_id` starts at 1) — first search in insert (duplicate check) must not fail reading page 0.
- **Internal separator keys are real document keys** → `search` on exact separator match descends to `children[idx+1]`.
- **Leaf delete** removes both `keys[idx]` and `data_offsets[idx]`.
- **Compact**: write a new file (RAM state: header + index + cold blocks + hot slot) → rename → `Storage::reload()` (clear caches + re-read header); also triggered **automatically** when the index approaches the cold region (`index_space_exhausted`).
- **Secondary index**: one persistent secondary B+Tree per indexed field — sortable `Vec<u8>` keys, duplicate keys allowed; maintenance is automatic on insert/delete/compact; the query planner only uses the index for Eq/In/range on `AND` conjunctions, otherwise it falls back to a full scan (results stay correct).

### Full Documentation

- Complete guide (EN): `library/kitmap/src/documentation/README_en.md`
- Panduan lengkap (ID): `library/kitmap/src/documentation/README_id.md`

---

## 10. ttime

**Package:** `ttime` | **File:** `library/ttime/src/lib.rs` | **Tests:** 15 unit + 5 doctest

Rust time utility library — automatic parsing, formatting, calendar-correct arithmetic, duration, range, comparison, business day, age, and humanize (EN/ID). Wraps `DateTime<Local>` (`chrono 0.4`).

### Key Features

| Feature | Description |
|---------|-------------|
| `Time::from_str` | Automatic parsing of 15+ formats (ISO 8601, RFC 3339/2822, `YYYY-MM-DD`, `DD/MM/YYYY HH:mm`, `HH:mm:ss`, relative `"2 hours ago"`, etc.) |
| `Time::format` | 25+ tokens (`YYYY`, `MMMM`, `dddd`, `D`, `HH`, `mm`, `ss`, `X`, `A`, `Z`, `Q`, etc.) — single-pass **greedy longest-match** tokenizer (since 2026-08-09): expanded values are never re-scanned, so `"dddd, D MMMM YYYY"` → `"Saturday, 7 June 2025"` |
| `Time::strftime` | Free-text C-style formatting (escape from single-letter tokens) |
| Arithmetic | `add_years/months/days`, calendar-correct (clamps `Jan 31 + 1M` → `Feb 28/29`) |
| `TimeDuration` | `of_*`, `total_*`, `humanize()` EN/ID |
| `TimeRange` | Iterable, `intersect`, `union`, `contains` |
| Business day & age | `business_days_between`, `is_weekday`, `age` |
| Relative/humanize | `time_ago`, `time_until`, `DurationObject` |
| Legacy | `get_time`, `format_time` (aliases) |
| Module-level | `min_time`, `max_time`, `min_of`, `max_of`, `sort_times`, `each_unit`, `range`, `duration`, `parse`, `is_valid` |
| `TimeError` | Error enum + `From<chrono::ParseError>` |

### Example

```rust
use ttime::Time;

let t = Time::from_str("2025-06-07 14:30:45").unwrap();
assert_eq!(t.format("YYYY-MM-DD HH:mm:ss"), "2025-06-07 14:30:45");
assert_eq!(t.format("dddd, D MMMM YYYY"), "Saturday, 7 June 2025");
assert_eq!(t.to_utc_string(), "2025-06-07T07:30:45Z"); // assuming +07:00
```

### When to Use

- **Format/parse dates** with many input formats
- **Date arithmetic** that is calendar-correct (month ends, leap years)
- **Duration/range** and human-friendly differences
- **Humanize** (EN/ID) for UI text
- **Business day** & age

### When NOT to Use

- Extensive timezone needs (DST calendar) — `Time` is local-based
- Parsing complex duration expressions (`P1Y2M3DT4H`) — use `chrono::Duration`/custom
- Low-level log timestamps — plain `SystemTime::now()` / `chrono::Utc`

### Documentation

- Complete guide (EN): `library/ttime/src/documentation/README_en.md`
- Panduan lengkap (ID): `library/ttime/src/documentation/README_id.md`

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
├── parking_lot (required)
└── serde + serde_json (optional, feature "serde")

extcp:
├── tokio, serde, serde_json, bincode, bytes
├── zstd (compression)
├── ahash, parking_lot, socket2, ctrlc
└── libc + monoio (Linux only)

compux:
├── sysinfo, serde, serde_json
└── libc (unix only)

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

## Usage in octopus (main.rs)

All libraries are registered in the workspace `Cargo.toml` and ready to use:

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
use ttime::Time;                // time utility (parsing, formatting, duration)
```
