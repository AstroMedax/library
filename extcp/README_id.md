# extcp

Library jaringan TCP async berkinerja tinggi untuk Rust. Dibangun untuk sistem berskala internasional yang menangani jutaan request per detik.

## Daftar Isi

- [Fitur](#fitur)
- [Instalasi](#instalasi)
- [Mulai Cepat](#mulai-cepat)
- [Ikhtisar Module](#ikhtisar-module)
- [Protokol](#protokol)
- [Router](#router)
- [Middleware](#middleware)
- [Server](#server)
- [Thread-Per-Core](#thread-per-core)
- [Linux TCP Socket Options](#linux-tcp-socket-options)
- [io_uring Backend](#io_uring-backend)
- [Chunked Streaming Compression](#chunked-streaming-compression)
- [Client](#client)
- [Connection Pool](#connection-pool)
- [Broadcast](#broadcast)
- [Handler](#handler)
- [Error Handling](#error-handling)
- [Kode Status HTTP](#kode-status-http)
- [Arsitektur Modular](#arsitektur-modular)
- [Arsitektur Biasa (Monolitik)](#arsitektur-biasa-monolitik)
- [Perbandingan Mode](#perbandingan-mode)
- [Performance](#performance)
- [Konsep & Arsitektur](#konsep--arsitektur)
- [Tutorial Step-by-Step](#tutorial-step-by-step)
- [Contoh Lengkap](#contoh-lengkap)
- [API Reference Lengkap](#api-reference-lengkap)
- [Common Patterns (Pola Umum)](#common-patterns-pola-umum)
- [Troubleshooting (Masalah Umum & Solusi)](#troubleshooting-masalah-umum--solusi)
- [Glossary (Glossarium)](#glossary-glossarium)
- [FAQ (Pertanyaan yang Sering Ditanyakan)](#faq-pertanyaan-yang-sering-ditanyakan)
- [Lisensi](#lisensi)

---

## Fitur

- **Protokol biner dengan length prefix** — frame 4-byte LE u32, serialisasi bincode v2
- **Kompresi zstd** — kompresi/dekompresi otomatis untuk payload besar, chunked streaming untuk payload >128KB
- **Chain middleware async** — pola `next()` ala Koa, middleware global + per-route (scoped)
- **Router** — dispatch route berbasis string, mounting sub-router
- **Connection pool** — pengembalian RAII ke pool via `Drop`, kontrol konkurensi berbasis semaphore
- **Broadcast** — messaging pub/sub dengan pembersihan dead-connection
- **Graceful shutdown** — sinyal shutdown berbasis `tokio::sync::watch`
- **Thread-per-core** — mode server dengan 1 thread per CPU core, zero synchronization
- **Linux TCP socket options** — TCP_CORK, TCP_QUICKACK, SO_BUSY_POLL, TCP_FASTOPEN, TCP_DEFER_ACCEPT (cfg-gated Linux)
- **io_uring backend** — monoio runtime, completion-based I/O, auto-detected saat compile di Linux
- **Mode ekstrem** — `TCP_NODELAY`, counter `AtomicU64`, `write_vectored`, `BufWriter`, zero-copy `BytesMut` pool

---

## Instalasi

### Sebagai dependency langsung

```toml
[dependencies]
extcp = { path = "library/extcp" }
```

### Dependencies yang dibutuhkan extcp

```toml
tokio = "1"           # async runtime
serde = "1"           # serialisasi
serde_json = "1"      # JSON
bincode = "2"         # biner serihal
bytes = "1"           # buffer
zstd = "0.13"         # kompresi
ahash = "0.8"         # hash map cepat
parking_lot = "0.12"  # mutex/rwlock
socket2 = "0.5"       # SO_REUSEPORT
ctrlc = "3"           # shutdown handler
libc = "0.2"          # Linux TCP socket options (Linux only)
monoio = "0.2"        # io_uring runtime (Linux only)
```

---

## Mulai Cepat

### Server Minimal

```rust
use extcp::{Router, TcpServer, Response};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### Client Minimal

```rust
use extcp::{TcpClient, Request};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = TcpClient::connect("127.0.0.1:7878").await?;

    let res = client.request(Request::builder("ping").build()).await?;
    println!("status: {}, data: {}", res.status, res.data);

    Ok(())
}
```

---

## Ikhtisar Module

| Module | Fungsi |
|--------|--------|
| `protocol` | Tipe Request/Response, frame reading/writing, kompresi, bincode v2 |
| `router` | Dispatch route, chain middleware, mounting sub-router |
| `server` | Server TCP, manajemen koneksi, graceful shutdown, thread-per-core |
| `client` | Client TCP, auto-reconnect, request/response, BufWriter + FrameReader |
| `pool` | Pooling koneksi dengan pengembalian RAII |
| `broadcast` | Messaging pub/sub |
| `middleware` | Tipe middleware dan middleware bawaan |
| `handler` | Type alias handler dan helper |
| `error` | Tipe error |
| `status` | Konstanta kode status HTTP (57 kode) |

### Export langsung dari crate root

```rust
use extcp::{
    // Protocol
    Request, Response, RequestBuilder, ResponseBuilder,

    // Router
    Router,

    // Server
    TcpServer, ServerConfig, ConnectionInfo,

    // Client
    TcpClient, ClientConfig,

    // Pool
    ConnectionPool, PooledClient,

    // Broadcast
    Broadcast,

    // Middleware
    MiddlewareFn, Next,
    block, simple, custom,
    logging_middleware, auth_middleware, timeout_middleware,

    // Handler
    Handler, handler,

    // Error
    ExtcpError, ExtcpResult,
};
```

---

## Protokol

### Format Wire

```
[4 bytes: length LE u32] [1 byte: flag] [payload]
```

| Flag | Arti |
|------|------|
| `0x00` | Mentah (tanpa kompresi) |
| `0x01` | Dikompresi zstd (single frame) |
| `0x02` | Dikompresi zstd chunked (streaming) |

**Chunked compression** (payload >128KB) memecah data jadi chunk 64KB, compress per-chunk:
```
[4B frame_len] [1B FLAG_CHUNKED] [4B chunk_count]
[4B chunk0_len] [1B FLAG_ZSTD] [compressed_chunk0]
[4B chunk1_len] [1B FLAG_ZSTD] [compressed_chunk1]
...
```
Peak memory: 64KB konstan (vs 2x payload pada single-frame).

Payload adalah `Request` atau `Response` yang di-serialisasi dengan bincode v2.

### Serialisasi

```rust
use extcp::{Request, Response};

// Request dikirim ke server
let req = Request::builder("insert")
    .data(b"hello world")
    .header("auth", "token123")
    .file(file_bytes)
    .build();

// Response dikirim ke client
let res = Response::ok(serde_json::json!({"status": "ok"}))
    .header("cache-control", "no-cache")
    .build();
```

### Request

```rust
use extcp::Request;

// Builder pattern
let req = Request::builder("insert")
    .data(b"hello world")
    .header("auth", "token123")
    .file(file_bytes)
    .build();

// Akses langsung
println!("route: {}", req.route);
println!("data: {:?}", req.data);
println!("files: {} lampiran", req.files.len());
println!("headers: {:?}", req.headers);
```

**Field Request:**

| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `id` | `u64` | ID unik (auto-generated) |
| `route` | `Arc<str>` | Nama route |
| `data` | `Vec<u8>` | Payload utama |
| `headers` | `Vec<(Arc<str>, Arc<str>)>` | Header key-value pairs |
| `files` | `Vec<Vec<u8>>` | Lampiran file |

### Response

```rust
use extcp::Response;

// Builder convenience
let res = Response::ok(serde_json::json!({"status": "ok"})).build();
let res = Response::created(data).build();
let res = Response::bad_request("missing 'key'").build();
let res = Response::unauthorized("no token").build();
let res = Response::forbidden("denied").build();
let res = Response::not_found("route").build();
let res = Response::internal_error("panic").build();
let res = Response::service_unavailable("down").build();

// Status custom
let res = Response::error(418, "I'm a teapot").build();

// Dengan header
let res = Response::ok(data)
    .header("content-type", "application/json")
    .build();
```

**Method Response:**

| Method | Return |
|--------|--------|
| `is_ok()` | `true` jika status 200-299 |
| `is_error()` | `true` jika status >= 400 |
| `get_header(key)` | `Option<&str>` |

---

## Router

### Route Dasar

```rust
use extcp::{Router, Request, Response};

let mut router = Router::new();

router.on("ping", |_req| async {
    Response::ok(serde_json::json!("pong")).build()
});

router.on("echo", |req| async move {
    Response::ok(
        serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)
    ).build()
});

router.on("insert", |req| async move {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);
    // proses data...
    Response::ok(serde_json::json!({"inserted": true})).build()
});
```

### Cek Jumlah Route

```rust
println!("total route: {}", router.route_count());
for route in router.routes() {
    println!("  - {route}");
}
```

### Global Middleware

Berlaku untuk **semua route**.

```rust
use extcp::{Router, logging_middleware, block, timeout_middleware};
use std::time::Duration;

let mut router = Router::new();

// Log semua request
router.middleware(logging_middleware());

// Block semua request (maintenance mode)
router.middleware(block("server sedang maintenance"));

// Timeout 5 detik untuk semua request
router.middleware(timeout_middleware(Duration::from_secs(5)));
```

### Scoped Middleware (Per-Route)

Hanya berlaku untuk route tertentu. Route lain **di-skip**.

```rust
use extcp::{Router, custom, Response};

let mut router = Router::new();

// Auth hanya untuk route admin
router.middleware_scope(
    &["admin", "delete", "settings"],
    vec![custom(|req, next| async move {
        match req.get_header("authorization") {
            Some(_) => next(req).await,
            None => Response::unauthorized("token tidak valid").build(),
        }
    })]
);

// Route "admin" → kena auth
// Route "public" → tidak kena auth
router.on("admin", |_req| async { Response::ok(data).build() });
router.on("public", |_req| async { Response::ok(data).build() });
```

**Contoh: Multi-middleware per route**

```rust
router.middleware_scope(
    &["admin", "settings"],
    vec![
        logging_middleware(),
        auth_middleware(vec!["admin", "settings"]),
        timeout_middleware(Duration::from_secs(10)),
    ]
);
```

### Sub-Router (Mount)

```rust
use extcp::{Router, Response, logging_middleware};

// API router dengan middleware sendiri
let mut api = Router::new();
api.on("users", |_req| async { Response::ok(data).build() });
api.on("posts", |_req| async { Response::ok(data).build() });
api.middleware(logging_middleware());

// Root router
let mut root = Router::new();
root.on("health", |_req| async { Response::ok(data).build() });
root.mount("/api", api);

// Hasil:
// "health"       → root handler (tanpa logging)
// "/api/users"   → api handler + api middleware (logging)
// "/api/posts"   → api handler + api middleware (logging)
```

### Scoped Middleware + Mount

```rust
let mut admin = Router::new();
admin.on("users", |_req| async { Response::ok(data).build() });
admin.on("settings", |_req| async { Response::ok(data).build() });

// Scoped middleware hanya untuk "users" di sub-router
admin.middleware_scope(&["users"], vec![auth_check()]);

let mut root = Router::new();
root.mount("admin", admin);

// Hasil:
// "admin/users"     → kena auth_check
// "admin/settings"  → tidak kena auth_check
```

---

## Middleware

### Tipe

```rust
// Signature middleware function
type MiddlewareFn = Arc<dyn Fn(Request, Next) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;

// Callback next (teruskan ke handler berikutnya)
type Next = Arc<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;
```

### Middleware Bawaan

| Fungsi | Fungsi | Contoh |
|--------|--------|--------|
| `block(msg)` | Block semua request, return 403 | `block("maintenance")` |
| `simple(f)` | Middleware sinkron: `Fn(Request) -> Response` | `simple(\|req\| Response::ok(data).build())` |
| `custom(f)` | Full control: `async Fn(Request, Next) -> Response` | Lihat di bawah |
| `logging_middleware()` | Log route + data ke stdout | `logging_middleware()` |
| `auth_middleware(routes)` | Cek header `authorization` untuk route tertentu | `auth_middleware(vec!["admin"])` |
| `timeout_middleware(dur)` | Timeout per request | `timeout_middleware(Duration::from_secs(5))` |

### Custom Middleware

```rust
use extcp::{custom, MiddlewareFn, Response};

// Rate limiter
fn rate_limit(max_requests: usize) -> MiddlewareFn {
    let count = std::sync::Arc::new(parking_lot::Mutex::new(0));
    custom(move |req, next| {
        let count = count.clone();
        async move {
            let mut c = count.lock();
            *c += 1;
            if *c > max_requests {
                return Response::error(429, "too many requests").build();
            }
            drop(c);
            next(req).await
        }
    })
}

// CORS
fn cors_middleware() -> MiddlewareFn {
    custom(|req, next| async move {
        let mut res = next(req).await;
        res.headers.insert(
            std::sync::Arc::from("access-control-allow-origin"),
            std::sync::Arc::from("*"),
        );
        res
    })
}
```

### Urutan Chain Middleware

```
Request
  → mw1 (paling luar, registrasi pertama)
    → mw2
      → mw3 (paling dalam, registrasi terakhir)
        → handler
```

---

## Server

### Dasar

```rust
use extcp::{TcpServer, ServerConfig, Router};

let router = build_router();

// Default config
let server = TcpServer::new(router);
server.run("0.0.0.0:7878").await?;
```

### ServerConfig

```rust
use extcp::ServerConfig;

// Default
let config = ServerConfig::default();
//   max_connections: None
//   request_timeout: None
//   max_frame_size: 64MB
//   compress_threshold: 1KB
//   tcp_nodelay: true
//   max_pipeline: 1
//   thread_per_core: None
//   linux_tcp: LinuxTcpOptions::auto()

// Extreme mode (tanpa timeout, tanpa kompresi)
let config = ServerConfig::extreme();
//   compress_threshold: usize::MAX (skip kompresi)
//   max_pipeline: 128

// Thread-per-core
let config = ServerConfig::thread_per_core(4);

// Extreme thread-per-core
let config = ServerConfig::extreme_thread_per_core(4);

// Custom config
let config = ServerConfig {
    max_connections: Some(1000),
    request_timeout: Some(Duration::from_secs(30)),
    compress_threshold: 2048,
    thread_per_core: Some(4),
    ..ServerConfig::extreme()
};
```

**Field ServerConfig:**

| Field | Tipe | Default | Deskripsi |
|-------|------|---------|-----------|
| `max_connections` | `Option<usize>` | `None` | Batas maksimum koneksi (0 = unlimited) |
| `request_timeout` | `Option<Duration>` | `None` | Timeout per request |
| `max_frame_size` | `usize` | `64MB` | Ukuran maksimum frame |
| `compress_threshold` | `usize` | `1KB` | Threshold kompresi (payload > threshold → kompres) |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY (zero-delay ACK) |
| `max_pipeline` | `usize` | `1` | Pipeline parallel (1 = sequential, >1 = parallel) |
| `on_connect` | `Option<OnEvent>` | `None` | Callback saat koneksi baru |
| `on_disconnect` | `Option<OnEvent>` | `None` | Callback saat koneksi putus |
| `thread_per_core` | `Option<usize>` | `None` | Jumlah core untuk thread-per-core (0 = auto-detect) |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Opsi TCP Linux (cfg-gated) |

### Graceful Shutdown

```rust
use tokio::sync::watch;
use extcp::{TcpServer, Router};

let router = build_router();
let server = TcpServer::new(router);

let (shutdown_tx, shutdown_rx) = watch::channel(false);

// Jalankan server di background
let server_handle = tokio::spawn({
    let server = server.clone();
    async move {
        server.run_with_graceful("0.0.0.0:7878", shutdown_rx).await.unwrap();
    }
});

// ... lakukan sesuatu ...

// Shutdown server
shutdown_tx.send(true).unwrap();
server_handle.await.unwrap();
```

### Info Koneksi

```rust
let server = TcpServer::new(router);

// Jumlah koneksi aktif
println!("koneksi: {}", server.active_connections());

// Detail setiap koneksi
for conn in server.connection_list() {
    println!("{} terhubung di {:?}, {} request",
        conn.addr, conn.connected_at, conn.requests_handled);
}
```

### Pipeline Parallel

```rust
use extcp::{TcpServer, ServerConfig, Router};

let config = ServerConfig {
    max_pipeline: 128, // proses 128 request paralel per koneksi
    ..ServerConfig::extreme()
};

let server = TcpServer::with_config(router, config);
server.run("0.0.0.0:7878").await?;
```

- `max_pipeline: 1` → Sequential (request berurutan)
- `max_pipeline: 128` → Parallel (request diproses bersamaan, response di-reorder)

---

## Thread-Per-Core

Mode di mana tiap CPU core mendapat thread + tokio runtime sendiri. Tidak ada work-stealing, tidak ada synchronization.

### Konfigurasi

```rust
use extcp::{TcpServer, ServerConfig, Router};

let router = build_router();

// Auto-detect jumlah core
let cores = std::thread::available_parallelism()
    .map(|n| n.get())
    .unwrap_or(4);

let config = ServerConfig {
    thread_per_core: Some(cores),
    ..ServerConfig::extreme()
};

let server = TcpServer::with_config(router, config);
server.run_thread_per_core("0.0.0.0:7878").unwrap(); // blocking!
```

### Dengan Graceful Shutdown

```rust
let config = ServerConfig {
    thread_per_core: Some(4),
    ..ServerConfig::extreme()
};

let server = TcpServer::with_config(router, config);

// Mengembalikan shutdown sender
let shutdown_tx = server.run_thread_per_core_with_shutdown("0.0.0.0:7878")?;

// Shutdown
shutdown_tx.send(true)?;
```

### Cara Kerja

```
                    OS / Kernel
                         │
          ┌──────────────┼──────────────┐
          ▼              ▼              ▼
    ┌──────────┐   ┌──────────┐   ┌──────────┐
    │ Core 0   │   │ Core 1   │   │ Core 2   │
    │ Thread 0 │   │ Thread 1 │   │ Thread 2 │
    │ Runtime  │   │ Runtime  │   │ Runtime  │
    │          │   │          │   │          │
    │ [Conn A] │   │ [Conn C] │   │ [Conn E] │
    │ [Conn B] │   │ [Conn D] │   │ [Conn F] │
    └──────────┘   └──────────┘   └──────────┘

- Tiap thread punya TcpListener sendiri (SO_REUSEPORT)
- Kernel mendistribusi koneksi ke tiap listener
- Setiap koneksi "pinned" ke 1 core (tidak pernah pindah)
- 0 synchronization, 0 mutex
```

### Kapan Pakai Thread-Per-Core

| Skenario | Rekomendasi |
|----------|-------------|
| High throughput, banyak core | Thread-per-core |
| Banyak concurrent connections | Thread-per-core |
| Load balancing mudah diprediksi | Thread-per-core |
| Single core / embedded | Work-stealing |
| Load imbalance tidak seimbang | Work-stealing |

---

## Linux TCP Socket Options

Opsi TCP khusus Linux untuk optimasi performa. Di-gate dengan `#[cfg(target_os = "linux")]` — tidak ada efek di Windows/macOS.

### LinuxTcpOptions

```rust
use extcp::LinuxTcpOptions;

// Default — semua options non-aktif
let opts = LinuxTcpOptions::new();

// Auto-detect — aktifkan sesuai platform
let opts = LinuxTcpOptions::auto();
// Linux: tcp_quickack=true, tcp_fastopen=true
// Windows/macOS: semua off

// Ultra low latency — untuk real-time, gaming
let opts = LinuxTcpOptions::ultra_low_latency();
// tcp_quickack=true, so_busy_poll=Some(50), tcp_fastopen=true

// High throughput — untuk bulk transfer
let opts = LinuxTcpOptions::high_throughput();
// tcp_cork=true, tcp_fastopen=true, tcp_defer_accept=true
```

### Field LinuxTcpOptions

| Field | Tipe | Default (auto) | Deskripsi |
|-------|------|----------------|-----------|
| `tcp_cork` | `bool` | `false` | Buffer data sampai MTU sebelum kirim (throughput) |
| `tcp_quickack` | `bool` | `true` | Langsung ACK tanpa delay (latency) |
| `so_busy_poll` | `Option<u32>` | `None` | Busy-poll microseconds (latency, CPU trade-off) |
| `tcp_fastopen` | `bool` | `true` | Kirim data di SYN (kurangi 1 RTT) |
| `tcp_defer_accept` | `bool` | `false` | Tunda accept sampai ada data (throughput) |

### Pakai dengan Server

```rust
use extcp::{TcpServer, ServerConfig, LinuxTcpOptions, Router};

let config = ServerConfig {
    linux_tcp: LinuxTcpOptions::ultra_low_latency(),
    ..ServerConfig::default()
};

let server = TcpServer::with_config(router, config);
server.run("0.0.0.0:7878").await?;
```

### Pakai dengan Client

```rust
use extcp::{TcpClient, ClientConfig, LinuxTcpOptions};

let config = ClientConfig {
    linux_tcp: LinuxTcpOptions::ultra_low_latency(),
    ..ClientConfig::default()
};

let mut client = TcpClient::connect_with_config("127.0.0.1:7878", config).await?;
```

### Detail Teknis

| Opsi | Level | Kapan Diapply | Tool |
|------|-------|---------------|------|
| `tcp_cork` | Connection | Setelah accept/connect | `libc::setsockopt` |
| `tcp_quickack` | Connection | Setelah accept/connect + setelah recv | `libc::setsockopt` |
| `so_busy_poll` | Connection | Setelah accept/connect | `libc::setsockopt` |
| `tcp_fastopen` | Listener | Sebelum `listen()` | `libc::setsockopt` |
| `tcp_defer_accept` | Listener | Sebelum `listen()` | `libc::setsockopt` |

---

## io_uring Backend

Backend I/O alternatif menggunakan `monoio` (ByteDance) dengan completion-based I/O via io_uring. Otomatis aktif saat compile di Linux.

### Fitur

- **Auto-detection** — monoio langsung aktif saat compile di Linux, tidak perlu feature flag
- **Wire-compatible** — frame protocol sama (bincode v2, length-prefixed) dengan tokio version
- **Thread-per-core** — monoio menggunakan thread-per-core model (1 thread per CPU core)
- **Zero-copy** — ownership-transfer buffer model (bukan reference passing)

### Kapan Pakai io_uring

| Skenario | Rekomendasi |
|----------|-------------|
| Linux production server | io_uring (auto-detected) |
| Windows/macOS development | Tokio (default) |
| High throughput, low latency | io_uring |
| Compatibility dengan ekosistem Tokio | Tokio |

### Arsitektur

```
                    ┌──────────────────────┐
                    │     Application      │
                    └──────────┬───────────┘
                               │
               ┌───────────────┴───────────────┐
               │                               │
        ┌──────┴──────┐                ┌───────┴──────┐
        │   Tokio     │                │    monoio    │
        │ (epoll/kqueue)│              │ (io_uring)   │
        └─────────────┘                └──────────────┘
               │                               │
        ┌──────┴──────┐                ┌───────┴──────┐
        │ Work-stealing│                │ Thread-per-  │
        │ multi-thread │                │ core         │
        └─────────────┘                └──────────────┘
```

### Module

| Module | Deskripsi |
|--------|-----------|
| `uring_protocol` | Frame protocol untuk monoio (ownership-transfer buffers) |
| `uring_server` | `UringServer` dengan `monoio::RuntimeBuilder::<IoUringDriver>` |
| `uring_client` | `UringClient` untuk monoio runtime context |

### Contoh (Linux)

Server dengan io_uring:

```rust
use extcp::{UringServer, Router};

let mut router = Router::new();
router.on("ping", |_req| async {
    Response::ok(serde_json::json!("pong")).build()
});

// monoio runtime — otomatis pakai io_uring di Linux
let server = UringServer::new(router);
server.run("127.0.0.1:7878").unwrap(); // blocking!
```

### Build

```bash
# Linux — io_uring auto-detected
cargo build --release

# Docker (Linux)
docker build -t octopus .
```

### Dependencies

| Crate | Target | Deskripsi |
|-------|--------|-----------|
| `monoio` | Linux only | io_uring runtime (ByteDance) |

---

## Chunked Streaming Compression

Kompresi zstd streaming untuk payload besar (>128KB). Memecah data jadi chunk 64KB dan compress per-chunk.

### Masalah

`zstd::encode_all()` butuh buffer penuh di memori. Untuk payload 100MB → peak memory ~200MB (buffer + compressed).

### Solusi

Chunked streaming compress per-chunk 64KB → peak memory 64KB konstan.

### Wire Format

```
Outer frame:
  [4B frame_len] [1B FLAG_CHUNKED = 0x02] [4B chunk_count]

Sub-frames (per chunk):
  [4B chunk_len] [1B FLAG_ZSTD = 0x01] [compressed_chunk]
```

### Threshold

```rust
// write_frame_auto() memilih strategy secara otomatis:
if payload.len() > 128 * 1024 {  // > 2 * CHUNK_SIZE
    write_frame_chunked(writer, payload).await?;  // chunked
} else if payload.len() > compress_threshold {
    // single zstd frame
} else {
    // raw (no compression)
}
```

### Perbandingan

| Strategy | Peak Memory | Best For |
|----------|-------------|----------|
| Raw (no compression) | Payload size | Payload kecil (<1KB) |
| Single zstd frame | 2x payload size | Payload 1KB - 128KB |
| Chunked streaming | 64KB konstan | Payload >128KB |

### Compatibility

- Tokio `FrameReader` — support FLAG_CHUNKED (dual decode path)
- JS client — perlu deteksi flag byte `0x02` (1 byte flag)
- io_uring `FrameReader` — support FLAG_CHUNKED

---

## Client

### Dasar

```rust
use extcp::{TcpClient, Request};

let mut client = TcpClient::connect("127.0.0.1:7878").await?;

// Request = Response
let res = client.request(Request::builder("ping").build()).await?;
println!("status: {}, data: {}", res.status, res.data);
```

### ClientConfig

```rust
use extcp::{TcpClient, ClientConfig};
use std::time::Duration;

// Default
let config = ClientConfig::default();
//   connect_timeout: 5s
//   request_timeout: 30s
//   auto_reconnect: true
//   max_frame_size: 64MB
//   compress_threshold: 1KB
//   tcp_nodelay: true
//   linux_tcp: LinuxTcpOptions::auto()

// Extreme mode
let config = ClientConfig::extreme();
//   compress_threshold: usize::MAX (skip kompresi)

// Custom
let config = ClientConfig {
    connect_timeout: Duration::from_secs(10),
    request_timeout: Duration::from_secs(60),
    ..ClientConfig::default()
};

let mut client = TcpClient::connect_with_config("127.0.0.1:7878", config).await?;
```

**Field ClientConfig:**

| Field | Tipe | Default | Deskripsi |
|-------|------|---------|-----------|
| `connect_timeout` | `Duration` | 5s | Timeout saat koneksi |
| `request_timeout` | `Duration` | 30s | Timeout per request |
| `auto_reconnect` | `bool` | `true` | Auto reconnect saat koneksi putus |
| `max_frame_size` | `usize` | 64MB | Ukuran maksimum frame |
| `compress_threshold` | `usize` | 1KB | Threshold kompresi |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Opsi TCP Linux (cfg-gated) |

### Kirim + Terima (Manual)

```rust
use extcp::{TcpClient, Request};

let mut client = TcpClient::connect(addr).await?;

// Kirim request
client.send(Request::builder("insert").data(b"hello").build()).await?;

// Terima response
let res = client.recv().await?;
```

### Upload File

```rust
let file_bytes = std::fs::read("photo.jpg")?;

let req = Request::builder("upload")
    .data(serde_json::json!({"name": "photo.jpg"}).to_string().as_bytes())
    .file(file_bytes)
    .build();

let res = client.request(req).await?;
```

### Auto-Reconnect

```rust
use extcp::{TcpClient, ClientConfig};

let config = ClientConfig {
    auto_reconnect: true,  // default: true
    ..Default::default()
};

let mut client = TcpClient::connect_with_config(addr, config).await?;

// Jika koneksi putus, request berikutnya otomatis reconnect
let res = client.request(req).await?;  // auto-reconnect jika perlu
```

### Method Client

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `connect(addr)` | `ExtcpResult<TcpClient>` | Koneksi ke server |
| `connect_with_config(addr, config)` | `ExtcpResult<TcpClient>` | Koneksi dengan config custom |
| `request(req)` | `ExtcpResult<Response>` | Kirim + terima (auto-reconnect) |
| `send(req)` | `ExtcpResult<()>` | Kirim request saja |
| `recv()` | `ExtcpResult<Response>` | Terima response saja |
| `is_connected()` | `bool` | Status koneksi |
| `disconnect()` | `()` | Putuskan koneksi |
| `addr()` | `&str` | Alamat server |

---

## Connection Pool

```rust
use extcp::{ConnectionPool, ClientConfig, Request};

let pool = ConnectionPool::new(
    "127.0.0.1:7878",
    10, // max koneksi
    ClientConfig::default(),
);

// Ambil client dari pool
let mut client = pool.get().await?;
let res = client.client().request(req).await?;

// Client otomatis dikembalikan ke pool saat drop
// Atau ambil secara permanen
let owned_client = client.take();
```

### Method Pool

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `get()` | `ExtcpResult<PooledClient>` | Ambil client dari pool |
| `idle_count()` | `usize` | Jumlah client idle |
| `total_permits()` | `usize` | Total permit tersedia |

### PooledClient

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `client()` | `&mut TcpClient` | Akses client |
| `take()` | `TcpClient` | Ambil client permanen (keluar dari pool) |

---

## Broadcast

```rust
use extcp::Broadcast;

let broadcast = Broadcast::new();

// Subscribe
let (id, mut rx) = broadcast.subscribe();

// Kirim ke semua subscriber
broadcast.send(b"hello everyone").await;

// Kirim ke subscriber tertentu
broadcast.send_to(id, b"hello you");

// Unsubscribe
broadcast.unsubscribe(id);

// Jumlah subscriber
println!("subscribers: {}", broadcast.subscriber_count());
```

### Method Broadcast

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `subscribe()` | `(u64, Receiver)` | Subscribe, return ID + receiver |
| `unsubscribe(id)` | `()` | Unsubscribe |
| `send(data)` | `()` | Kirim ke semua subscriber |
| `send_to(id, data)` | `bool` | Kirim ke subscriber tertentu |
| `subscriber_count()` | `usize` | Jumlah subscriber aktif |

---

## Handler

### Type Alias

```rust
use extcp::{Request, Response, Handler, handler};

// Handler type
type Handler = Box<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;

// Helper function
let h: Handler = handler(|req| async move {
    Response::ok(serde_json::json!("handled")).build()
});
```

### Dua Cara Membuat Handler

#### 1. Async fn langsung (Zero-cost)

```rust
use extcp::{Request, Response};

pub async fn list_users(_req: Request) -> Response {
    Response::ok(serde_json::json!([
        {"id": 1, "name": "John"},
        {"id": 2, "name": "Jane"}
    ])).build()
}

pub async fn health(_req: Request) -> Response {
    Response::ok(serde_json::json!({"status": "ok"})).build()
}

// Registrasi
router.on("list_users", list_users);
router.on("health", health);
```

#### 2. `handler()` — Boxed trait object (Fleksibel)

```rust
use extcp::{Request, Response, Handler, handler};
use std::sync::Arc;
use dashmap::DashMap;

type Store = DashMap<String, serde_json::Value>;

// Handler yang butuh shared state — tidak bisa jadi async fn biasa
// karena Arc<Store> harus di-clone ke dalam closure
fn dump_handler(store: Arc<Store>) -> Handler {
    handler(move |_: Request| {
        let store = store.clone(); // clone Arc ke dalam closure
        async move {
            let map: serde_json::Map<String, serde_json::Value> = store
                .iter()
                .map(|e| (e.key().clone(), e.value().clone()))
                .collect();
            Response::ok(serde_json::json!({
                "count": map.len(),
                "data": map
            })).build()
        }
    })
}

// Registrasi
let store = Arc::new(Store::new());
router.on("dump", dump_handler(store.clone()));
router.on("insert", insert_handler(store.clone()));
```

### Perbandingan

| Aspek | `handler()` (boxed) | Async fn langsung |
|-------|---------------------|-------------------|
| **Allocation** | Heap alloc (Box + Pin) | Zero alloc |
| **Performance** | Sedikit lebih lambat (vtable indirection) | Lebih cepat (inlinable) |
| **Flexibility** | Bisa disimpan, dipass, di-return | Hanya bisa dipanggil langsung |
| **Type erasure** | Ya (semua jadi `Handler`) | Tidak (type-specific) |
| **Closure capture** | Bisa capture apa saja | Bisa capture apa saja |
| **Compile-time check** | Lebih longgar (dynamic) | Lebih ketat (generic) |

### Kapan Pakai Mana

```
Tidak ada state?         → async fn biasa
Ada shared state (Arc)?  → handler()
Dynamic dispatch?        → handler()
Composable/chainable?    → handler()
Performance kritis?      → async fn biasa
```

### Studi Kasus

**Kasus 1: Handler butuh shared state (Pakai `handler()`)**

```rust
fn insert_handler(store: Arc<Store>) -> Handler {
    handler(move |req: Request| {
        let store = store.clone();
        async move {
            let data: serde_json::Value = serde_json::from_slice(&req.data)
                .unwrap_or(serde_json::Value::Null);
            let key = data.get("key").and_then(|k| k.as_str()).unwrap_or("");
            let value = data.get("value").cloned().unwrap_or(serde_json::Value::Null);
            store.insert(key.to_string(), value);
            Response::ok(serde_json::json!({"inserted": true})).build()
        }
    })
}

fn get_handler(store: Arc<Store>) -> Handler {
    handler(move |req: Request| {
        let store = store.clone();
        async move {
            let data: serde_json::Value = serde_json::from_slice(&req.data)
                .unwrap_or(serde_json::Value::Null);
            let key = data.get("key").and_then(|k| k.as_str()).unwrap_or("");
            match store.get(key) {
                Some(val) => Response::ok(serde_json::json!({"key": key, "value": val})).build(),
                None => Response::not_found("key").build(),
            }
        }
    })
}

// Registrasi dari vector (dynamic dispatch)
let store = Arc::new(Store::new());
let handlers: Vec<(&str, Handler)> = vec![
    ("dump", dump_handler(store.clone())),
    ("insert", insert_handler(store.clone())),
    ("get", get_handler(store.clone())),
];

for (name, h) in handlers {
    router.on(name, h);
}
```

**Kasus 2: Handler tanpa state (Pakai async fn langsung)**

```rust
pub async fn health(_req: Request) -> Response {
    Response::ok(serde_json::json!({"status": "ok"})).build()
}

pub async fn version(_req: Request) -> Response {
    Response::ok(serde_json::json!({"version": "1.0.0"})).build()
}

pub async fn not_found(_req: Request) -> Response {
    Response::not_found("route").build()
}

// Registrasi — zero-cost, compiler inline
router.on("health", health);
router.on("version", version);
router.on("404", not_found);
```

**Kasus 3: Dynamic handler selection (Pakai `handler()`)**

```rust
fn get_handler(mode: &str) -> Handler {
    match mode {
        "verbose" => handler(|req: Request| async move {
            Response::ok(serde_json::json!({
                "mode": "verbose",
                "data": format!("{:?}", req.data)
            })).build()
        }),
        "minimal" => handler(|_req: Request| async move {
            Response::ok(serde_json::json!({"status": "ok"})).build()
        }),
        _ => handler(|_req: Request| async move {
            Response::error(400, "unknown mode").build()
        }),
    }
}

// Pilihan handler ditentukan runtime
let mode = std::env::var("MODE").unwrap_or("minimal".into());
router.on("status", get_handler(&mode));
```

**Kasus 4: Middleware + Handler gabungan**

```rust
use extcp::{Handler, handler, custom, MiddlewareFn, Request, Response};
use std::time::Instant;

// Handler yang log waktu eksekusi
fn timed_handler(handler: Handler) -> Handler {
    handler(move |req: Request| {
        let start = Instant::now();
        let handler = handler.clone();
        async move {
            let res = handler(req).await;
            println!("elapsed: {:?}", start.elapsed());
            res
        }
    })
}

// Atau pakai middleware (lebih clean)
fn timing_middleware() -> MiddlewareFn {
    custom(|req, next| async move {
        let start = Instant::now();
        let res = next(req).await;
        println!("elapsed: {:?}", start.elapsed());
        res
    })
}
```

---

## Error Handling

```rust
use extcp::{ExtcpError, ExtcpResult};

match client.request(req).await {
    Ok(res) => {
        if res.is_ok() {
            // proses response
        } else {
            eprintln!("server error: {}", res.status);
        }
    }
    Err(ExtcpError::Io(e)) => {
        eprintln!("koneksi error: {}", e);
    }
    Err(ExtcpError::Timeout) => {
        eprintln!("request timeout");
    }
    Err(ExtcpError::RouteNotFound(route)) => {
        eprintln!("route '{}' tidak ada", route);
    }
    Err(ExtcpError::ConnectionClosed) => {
        eprintln!("koneksi ditutup");
    }
    Err(ExtcpError::PoolExhausted) => {
        eprintln!("pool habis");
    }
    Err(ExtcpError::MaxFrameSizeExceeded { size, max }) => {
        eprintln!("frame {} terlalu besar (max: {})", size, max);
    }
    Err(e) => {
        eprintln!("error lain: {}", e);
    }
}

// Cek apakah error berkaitan dengan koneksi
if err.is_connection_error() {
    // retry atau reconnect
}
```

### Variansi Error

| Variansi | Deskripsi |
|----------|-----------|
| `Io(io::Error)` | Error TCP/IO |
| `Serialize(String)` | Gagal serialisasi |
| `Deserialize(String)` | Gagal deserialisasi |
| `Compression(String)` | Error kompresi zstd |
| `RouteNotFound(String)` | Route tidak terdaftar |
| `Timeout` | Request timeout |
| `ConnectionClosed` | Koneksi ditutup oleh peer |
| `PoolExhausted` | Semua koneksi pool sedang dipakai |
| `MaxFrameSizeExceeded { size, max }` | Frame melebihi batas maksimum |
| `Custom(String)` | Error custom |

---

## Kode Status HTTP

```rust
use extcp::status;

assert_eq!(status::OK, 200);
assert_eq!(status::CREATED, 201);
assert_eq!(status::BAD_REQUEST, 400);
assert_eq!(status::UNAUTHORIZED, 401);
assert_eq!(status::NOT_FOUND, 404);
assert_eq!(status::INTERNAL_SERVER_ERROR, 500);
assert_eq!(status::TOO_MANY_REQUESTS, 429);
```

57 kode status tersedia dari 1xx sampai 5xx.

---

## Arsitektur Modular

Arsitektur di mana tiap feature dipisah ke module terpisah. Cocok untuk proyek besar atau microservice.

### Struktur

```
src/
├── main.rs
├── routes/
│   ├── mod.rs
│   ├── auth.rs
│   ├── users.rs
│   └── posts.rs
├── middleware/
│   ├── mod.rs
│   ├── auth.rs
│   └── logging.rs
└── handlers/
    ├── mod.rs
    └── helpers.rs
```

### Contoh: Modular Server

**src/routes/auth.rs**

```rust
use extcp::{Request, Response};

pub async fn login(req: Request) -> Response {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);

    match data.get("username").and_then(|u| u.as_str()) {
        Some("admin") => Response::ok(serde_json::json!({"token": "abc123"})).build(),
        _ => Response::unauthorized("invalid credentials").build(),
    }
}

pub async fn register(req: Request) -> Response {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);

    // proses registrasi...
    Response::created(serde_json::json!({"user_id": 1})).build()
}
```

**src/routes/users.rs**

```rust
use extcp::{Request, Response};

pub async fn get_user(req: Request) -> Response {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);

    let user_id = data.get("id").and_then(|i| i.as_u64()).unwrap_or(0);

    Response::ok(serde_json::json!({
        "id": user_id,
        "name": "John Doe"
    })).build()
}

pub async fn list_users(_req: Request) -> Response {
    Response::ok(serde_json::json!([
        {"id": 1, "name": "John"},
        {"id": 2, "name": "Jane"}
    ])).build()
}
```

**src/routes/mod.rs**

```rust
pub mod auth;
pub mod users;
pub mod posts;

use extcp::{Router, logging_middleware, auth_middleware};

pub fn build() -> Router {
    let mut router = Router::new();

    // Global middleware
    router.middleware(logging_middleware());

    // Auth routes (tanpa auth check)
    router.on("login", auth::login);
    router.on("register", auth::register);

    // User routes (dengan auth check)
    router.on("get_user", users::get_user);
    router.on("list_users", users::list_users);

    // Post routes
    router.on("get_post", posts::get_post);
    router.on("create_post", posts::create_post);

    // Scoped auth untuk admin routes
    router.middleware_scope(
        &["delete_user", "settings"],
        vec![auth_middleware(vec!["delete_user", "settings"])]
    );

    router.on("delete_user", users::delete_user);
    router.on("settings", users::settings);

    router
}
```

**src/main.rs**

```rust
mod routes;

use extcp::{TcpServer, ServerConfig};

#[tokio::main]
async fn main() {
    let router = routes::build();
    let server = TcpServer::with_config(router, ServerConfig::extreme());
    server.run("0.0.0.0:7878").await.unwrap();
}
```

### Contoh: Sub-Router Modular

**src/routes/api.rs**

```rust
use extcp::{Router, Response, logging_middleware};

pub fn api_router() -> Router {
    let mut api = Router::new();

    api.on("health", |_req| async {
        Response::ok(serde_json::json!({"status": "ok"})).build()
    });

    api.on("version", |_req| async {
        Response::ok(serde_json::json!({"version": "1.0.0"})).build()
    });

    api
}

pub fn users_router() -> Router {
    let mut users = Router::new();

    users.on("list", |_req| async {
        Response::ok(serde_json::json!([{"id": 1}])).build()
    });

    users.on("detail", |req| async move {
        Response::ok(serde_json::json!({"id": 1, "name": "John"})).build()
    });

    users
}
```

**src/main.rs**

```rust
mod routes::api;

use extcp::{TcpServer, ServerConfig, Router};

#[tokio::main]
async fn main() {
    let mut root = Router::new();

    // Mount sub-routers
    root.mount("/api", api::api_router());
    root.mount("/api/users", api::users_router());

    let server = TcpServer::with_config(root, ServerConfig::extreme());
    server.run("0.0.0.0:7878").await.unwrap();
}
```

**Hasil route:**

```
/api/health       → api health handler
/api/version      → api version handler
/api/users/list   → users list handler
/api/users/detail → users detail handler
```

---

## Arsitektur Biasa (Monolitik)

Arsitektur di mana semua route dan handler ada di 1 file. Cocok untuk proyek kecil atau prototype.

### Struktur

```
src/
├── main.rs
└── routes.rs
```

### Contoh: Monolitik Server

**src/routes.rs**

```rust
use extcp::{Router, Response, Request, logging_middleware};

pub fn build() -> Router {
    let mut router = Router::new();

    router.middleware(logging_middleware());

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    router.on("echo", |req| async move {
        Response::ok(
            serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)
        ).build()
    });

    router.on("insert", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(serde_json::json!({"inserted": true})).build()
    });

    router.on("get", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        let key = data.get("key").and_then(|k| k.as_str()).unwrap_or("");
        Response::ok(serde_json::json!({"key": key, "value": "data"})).build()
    });

    router.on("delete", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(serde_json::json!({"deleted": true})).build()
    });

    router
}
```

**src/main.rs**

```rust
mod routes;

use extcp::{TcpServer, ServerConfig};

#[tokio::main]
async fn main() {
    let router = routes::build();
    let server = TcpServer::with_config(router, ServerConfig::extreme());
    server.run("0.0.0.0:7878").await.unwrap();
}
```

---

## Perbandingan Mode

| Aspek | Modular | Monolitik |
|-------|---------|-----------|
| **Cocok untuk** | Proyek besar, tim banyak | Proyek kecil, prototype |
| **Skalabilitas** | Tinggi (tambah module) | Terbatas (1 file) |
| **Maintainability** | Mudah (split responsibility) | Sulit (semua di 1 tempat) |
| **Testing** | Mudah (test per module) | Sedang (test gabungan) |
| **Kecepatan dev** | Lambat (struktur lebih) | Cepat (langsung tulis) |
| **Reuse** | Mudah (pindah module) | Sulit (copy-paste) |
| **Middleware** | Per-module scope | Global atau manual scope |

### Kapan Pakai Mana

| Skenario | Rekomendasi |
|----------|-------------|
| Prototype / MVP | Monolitik |
| Solo developer, < 20 route | Monolitik |
| Tim > 2 orang | Modular |
| Route > 50 | Modular |
| Microservice | Modular |
| Library / framework | Modular |
| Hackathon / demo | Monolitik |

---

## Performance

### Optimasi yang Sudah Ada

| Optimasi | Deskripsi |
|----------|-----------|
| `TCP_NODELAY` | Zero-delay ACK, kurangi latency |
| `BufWriter` | Buffer write, kurangi syscall |
| `FrameReader` + BytesMut pool | Reuse buffer, zero alloc per frame |
| `write_vectored` | Multi-buffer write dalam 1 syscall |
| `AtomicU64` counter | Lock-free request counter |
| `AHashMap` | O(1) route lookup, lebih cepat dari HashMap |
| `Arc<str>` | Zero-clone untuk route dan headers |
| `bincode v2` | Serialisasi biner cepat |
| `zstd` | Kompresi cepat untuk payload besar |
| `serde_bytes` | Optimasi JSON → bincode |
| `LinuxTcpOptions` | TCP_CORK, TCP_QUICKACK, SO_BUSY_POLL, TCP_FASTOPEN, TCP_DEFER_ACCEPT |
| `io_uring` (Linux) | Completion-based I/O via monoio runtime |
| Chunked streaming | zstd per-chunk, peak memory 64KB konstan |

### Benchmark

```
Work-stealing (default):
  ~50k-100k req/s (tergantung handler)

Thread-per-core:
  ~150k-300k req/s (2-3x lebih cepat)
```

### Tips Performance

1. **Pakai `compress_threshold: usize::MAX`** untuk skip kompresi (payload kecil)
2. **Pakai `max_pipeline: 128`** untuk parallel request processing
3. **Pakai thread-per-core** untuk high throughput
4. **Pakai `AHashMap`** untuk custom state storage
5. **Minimalisasi `req.data` size** — serialize dengan bincode, bukan JSON string

---

## Konsep & Arsitektur

### Apa itu extcp?

**extcp** (Extensible TCP) adalah library jaringan TCP async untuk Rust yang menyediakan cara mudah membuat server dan client TCP berkinerja tinggi. Bayangkan extcp seperti "kerangka kerja" untuk berkomunikasi lewat jaringan TCP — Anda tidak perlu menulis kode rendah-level tentang cara membaca/menulis data dari socket. Cukup definisikan **route** (nama akses) dan **handler** (fungsi yang menangani request), dan extcp akan menangani sisanya: koneksi, serialisasi data, kompresi, middleware, hingga manajemen banyak koneksi secara bersamaan.

**Siapa yang cocok pakai extcp?**
- Developer yang ingin membuat TCP server/client tanpa kerumitan protokol rendah-level
- Proyek yang butuh kinerja tinggi (ribuan hingga jutaan request per detik)
- Sistem microservice yang butuh komunikasi antar-layanan
- Aplikasi chat, real-time notification, atau game server

### Arsitektur TCP

```
┌──────────┐         ┌──────────┐         ┌──────────┐
│  Client  │ ──TCP── │  Server  │ ──dispatch── │  Router  │
│ (TcpClient)│        │(TcpServer)│        │          │
└──────────┘         └──────────┘         └────┬─────┘
                                                │
                                        ┌───────▼───────┐
                                        │   Middleware   │
                                        │ chain (global │
                                        │ + scoped)     │
                                        └───────┬───────┘
                                                │
                                        ┌───────▼───────┐
                                        │    Handler     │
                                        │ (fungsi async) │
                                        └───────────────┘
```

**Penjelasan alur:**

1. **Client** mengirim request biner (via `TcpClient::request()`)
2. **Server** menerima koneksi TCP dan membaca frame dari socket
3. **Router** mencari handler berdasarkan nama route dalam request
4. **Middleware** dijalankan berurutan dari yang paling luar ke dalam (pol洋葱 layer)
5. **Handler** memproses request dan mengembalikan `Response`

### Alur Request-Response Step by Step

```
CLIENT                          SERVER
  │                               │
  │ 1. connect(addr)              │
  │──────────────────────────────>│  TcpListener::accept()
  │                               │  → handle_connection()
  │                               │
  │ 2. send Request               │
  │  [4B len][flag][bincode data] │
  │──────────────────────────────>│  FrameReader::recv_request_auto()
  │                               │  → decompress (jika zstd)
  │                               │  → bincode decode → Request struct
  │                               │
  │                               │ 3. Router::handle(req)
  │                               │    → cari handler berdasarkan route
  │                               │    → build middleware chain
  │                               │    → jalankan mw1 → mw2 → ... → handler
  │                               │
  │                               │ 4. Handler kembalikan Response
  │                               │    → Response::ok(data).build()
  │                               │
  │ 5. receive Response           │
  │  [4B len][flag][bincode data] │
  │<──────────────────────────────│  send_response_auto()
  │                               │  → bincode encode → compress (jika > threshold)
  │ 6. client.request() return    │
  │  Ok(Response { status, data })│
  │                               │
```

### Format Frame (Wire Protocol)

Setiap data yang dikirim lewat TCP dibungkus dalam "frame" dengan format:

```
┌─────────────────────┬────────────┬──────────────────────────────┐
│ Length (4 bytes LE)  │ Flag (1 B) │ Payload (bincode + optional) │
│ u32: total byte     │ 0x00=raw   │ Request atau Response        │
│ setelahnya          │ 0x01=zstd  │ yang di-serialize bincode v2 │
└─────────────────────┴────────────┴──────────────────────────────┘
```

**Contoh:**

```
Request "ping" (tanpa kompresi):
  [09 00 00 00] [00] [bincode(Req{id:1, route:"ping", data:[]})]
  ↑ len=9 bytes   ↑ raw ↑ payload

Response besar (dikompresi zstd):
  [xx xx xx xx] [01] [zstd( bincode(Res{status:200, data:...}) )]
  ↑ len=...     ↑ zstd ↑ compressed payload
```

**Mengapa length prefix?**
- TCP adalah stream, tidak ada batas pesan alami
- Length prefix memungkinkan pembaca tahu persis berapa byte yang harus dibaca
- Mencegah half-read dan framing error

### Middleware Chain

Middleware dijalankan seperti lapisan bawang (onion model):

```
Request masuk
      │
      ▼
┌─────────────────┐
│ logging_middleware│  ← registrasi pertama = paling luar
│ "Log route+data" │
└────────┬────────┘
         │ next(req)
         ▼
┌─────────────────┐
│ auth_middleware   │  ← registrasi kedua
│ "Cek header auth"│
└────────┬────────┘
         │ next(req)
         ▼
┌─────────────────┐
│timeout_middleware │  ← registrasi ketiga = paling dalam
│ "Timeout 5 detik"│
└────────┬────────┘
         │ next(req)
         ▼
┌─────────────────┐
│    HANDLER       │  ← fungsi yang menangani request
│  Response::ok()  │
└────────┬────────┘
         │
         ▼
Response keluar melewati middleware berurutan (reverse)
```

**Catatan penting:**
- Middleware registrasi **pertama** = paling **luar** (dijalankan pertama)
- Middleware registrasi **terakhir** = paling **dalam** (dijalankan terakhir)
- Setiap middleware **harus** memanggil `next(req).await` untuk meneruskan ke layer berikutnya
- Jika middleware **tidak** memanggil `next()`, request akan **diblokir**

### Connection Pool

```
┌─────────────────────────────────────────┐
│             ConnectionPool               │
│                                          │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐ │
│  │ Client 1│  │ Client 2│  │ Client 3│ │
│  │ (idle)  │  │ (idle)  │  │(dipakai)│ │
│  └─────────┘  └─────────┘  └─────────┘ │
│                                          │
│  Semaphore: 3/3 permits tersedia         │
│  Idle queue: [Client 1, Client 2]        │
└──────────┬──────────────────────────────┘
           │
           │ pool.get()
           ▼
    ┌──────────────┐
    │ PooledClient  │  ← wrapper di atas TcpClient
    │ .client()     │  ← akses &mut TcpClient
    │ .take()       │  ← ambil permanen dari pool
    └──────┬───────┘
           │ drop(PooledClient)
           ▼
    Client otomatis kembali ke pool
    (jika masih connected)
```

**Cara kerja:**
1. `pool.get()` → cek idle queue dulu
2. Jika ada idle client → ambil dari queue (cepat, tanpa buat koneksi baru)
3. Jika tidak ada → buat koneksi baru (tunggu semaphore permit)
4. `PooledClient` di-drop → client otomatis dikembalikan ke pool
5. `PooledClient::take()` → ambil client permanen (tidak kembali ke pool)

### Broadcast (Pub/Sub)

```
┌──────────────────────────────────────────────┐
│                Broadcast                      │
│                                               │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
│  │Sub 1     │  │Sub 2     │  │Sub 3     │   │
│  │(id: 1)   │  │(id: 2)   │  │(id: 3)   │   │
│  │mpsc::tx  │  │mpsc::tx  │  │mpsc::tx  │   │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘   │
│       │              │              │         │
│  ┌────▼─────┐  ┌────▼─────┐  ┌────▼─────┐   │
│  │mpsc::rx  │  │mpsc::rx  │  │mpsc::rx  │   │
│  └──────────┘  └──────────┘  └──────────┘   │
└──────────────────────────────────────────────┘

broadcast.send(b"hello") → kirim ke SEMUA subscriber
broadcast.send_to(1, b"private") → kirim ke subscriber 1 saja
```

**Fitur:**
- `subscribe()` → daftar, dapat ID + channel receiver
- `send()` → broadcast ke semua subscriber (otomatis buang dead connection)
- `send_to(id)` → unicast ke subscriber tertentu
- `unsubscribe(id)` → lepas subscriber

### Thread-Per-Core vs Work-Stealing

```
WORK-STEALING (Default Tokio)          THREAD-PER-CORE (extcp)
─────────────────────────────          ─────────────────────────

     ┌───────┐                              ┌──────────────┐
     │ OS    │                              │     OS       │
     └───┬───┘                              └──────┬───────┘
         │                                         │
    ┌────┼────┐                          ┌────────┼────────┐
    ▼    ▼    ▼                          ▼        ▼        ▼
┌──────┐┌──────┐┌──────┐           ┌──────────┐┌──────────┐┌──────────┐
│Thrd 0││Thrd 1││Thrd 2│           │ Core 0   ││ Core 1   ││ Core 2   │
│      ││      ││      │           │ Thread 0 ││ Thread 1 ││ Thread 2 │
│[A][C]││[B][D]││[E][F]│           │ Runtime  ││ Runtime  ││ Runtime  │
│shared││shared││shared│           │          ││          ││          │
│queue ││queue ││queue │           │ [A][B]   ││ [C][D]   ││ [E][F]   │
└──────┘└──────┘└──────┘           └──────────┘└──────────┘└──────────┘
  Mutex!   Mutex!   Mutex!           0 sync     0 sync     0 sync

Koneksi bisa berpindah thread        Koneksi "pinned" ke 1 core
Ada konteks: work stealing overhead  Tidak ada overhead synchronization
```

| Aspek | Work-Stealing | Thread-Per-Core |
|-------|---------------|-----------------|
| **Scheduling** | OS + tokio scheduler | 1 thread = 1 core |
| **Synchronization** | Mutex, Atomic (ada overhead) | Zero synchronization |
| **Load balancing** | Otomatis (work stealing) | Kernel via SO_REUSEPORT |
| **Throughput** | ~50k-100k req/s | ~150k-300k req/s |
| **Cocok untuk** | Umum, prototype | High-performance production |
| **Portabilitas** | Semua OS | Linux/macOS (SO_REUSEPORT) |

---

## Tutorial Step-by-Step

### Langkah 1: Buat Project Baru

```bash
cargo new my-extcp-server
cd my-extcp-server
```

### Langkah 2: Tambah Dependency

Edit `Cargo.toml`:

```toml
[package]
name = "my-extcp-server"
version = "0.1.0"
edition = "2024"

[dependencies]
extcp = { path = "../library/extcp" }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### Langkah 3: Buat Server Pertama (Minimal Ping/Pong)

Edit `src/main.rs`:

```rust
use extcp::{Router, TcpServer, Response};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Route "ping" → response "pong"
    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    println!("Server berjalan di 127.0.0.1:7878");

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### Langkah 4: Jalankan Server

```bash
cargo run
```

Server akan berjalan dan mendengarkan di `127.0.0.1:7878`. Anda akan melihat:

```
Server berjalan di 127.0.0.1:7878
```

Tekan `Ctrl+C` untuk menghentikan.

### Langkah 5: Buat Client (File Terpisah)

Buat file baru `src/bin/client.rs`:

```rust
use extcp::{TcpClient, Request};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = TcpClient::connect("127.0.0.1:7878").await?;

    // Kirim request "ping"
    let res = client.request(Request::builder("ping").build()).await?;

    println!("Status: {}", res.status);
    println!("Data: {}", res.data);

    Ok(())
}
```

### Langkah 6: Jalankan Client

```bash
# Terminal 1: Jalankan server
cargo run

# Terminal 2: Jalankan client
cargo run --bin client
```

Output client:

```
Status: 200
Data: "pong"
```

### Langkah 7: Tambah Route Lain

```rust
use extcp::{Router, TcpServer, Response, Request};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Ping/Pong
    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    // Echo — kembalikan data yang dikirim
    router.on("echo", |req: Request| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(data).build()
    });

    // Create user — buat user baru dari data JSON
    router.on("create_user", |req: Request| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);

        let name = data.get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("Unknown");

        Response::created(serde_json::json!({
            "id": 1,
            "name": name,
            "created": true
        })).build()
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### Langkah 8: Tambah Middleware

```rust
use extcp::{Router, TcpServer, Response, Request, logging_middleware, timeout_middleware};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Global middleware — berlaku untuk semua route
    router.middleware(logging_middleware());
    router.middleware(timeout_middleware(Duration::from_secs(10)));

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    router.on("echo", |req: Request| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(data).build()
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### Langkah 9: Tambah Shared State (DashMap + handler())

```rust
use extcp::{Router, TcpServer, Response, Request, Handler, handler, logging_middleware};
use std::sync::Arc;
use dashmap::DashMap;

type Store = DashMap<String, serde_json::Value>;

fn insert_handler(store: Arc<Store>) -> Handler {
    handler(move |req: Request| {
        let store = store.clone();
        async move {
            let data: serde_json::Value = serde_json::from_slice(&req.data)
                .unwrap_or(serde_json::Value::Null);
            let key = data.get("key")
                .and_then(|k| k.as_str())
                .unwrap_or("")
                .to_string();
            let value = data.get("value")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            store.insert(key.clone(), value.clone());
            Response::ok(serde_json::json!({
                "inserted": true,
                "key": key
            })).build()
        }
    })
}

fn get_handler(store: Arc<Store>) -> Handler {
    handler(move |req: Request| {
        let store = store.clone();
        async move {
            let data: serde_json::Value = serde_json::from_slice(&req.data)
                .unwrap_or(serde_json::Value::Null);
            let key = data.get("key")
                .and_then(|k| k.as_str())
                .unwrap_or("");
            match store.get(key) {
                Some(val) => Response::ok(serde_json::json!({
                    "key": key,
                    "value": val
                })).build(),
                None => Response::not_found(key).build(),
            }
        }
    })
}

fn dump_handler(store: Arc<Store>) -> Handler {
    handler(move |_: Request| {
        let store = store.clone();
        async move {
            let map: serde_json::Map<String, serde_json::Value> = store
                .iter()
                .map(|e| (e.key().clone(), e.value().clone()))
                .collect();
            Response::ok(serde_json::json!({
                "count": map.len(),
                "data": map
            })).build()
        }
    })
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store::new());
    let mut router = Router::new();

    router.middleware(logging_middleware());

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    router.on("insert", insert_handler(store.clone()));
    router.on("get", get_handler(store.clone()));
    router.on("dump", dump_handler(store.clone()));

    println!("Server dengan shared state berjalan di 127.0.0.1:7878");

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

---

## Contoh Lengkap

### 1. Server dengan Graceful Shutdown

```rust
use extcp::{TcpServer, ServerConfig, Router, Response};
use tokio::sync::watch;

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    let config = ServerConfig::extreme();
    let server = TcpServer::with_config(router, config);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server_handle = tokio::spawn({
        let server = server.clone();
        async move {
            server.run_with_graceful("0.0.0.0:7878", shutdown_rx)
                .await
                .unwrap();
        }
    });

    println!("Server berjalan. Tekan Ctrl+C untuk shutdown.");

    // Tunggu sinyal Ctrl+C
    let _ = ctrlc::set_handler(move || {
        println!("\nShutdown diterima...");
        let _ = shutdown_tx.send(true);
    });

    // Block sampai shutdown
    server_handle.await.unwrap();
    println!("Server dihentikan dengan graceful.");
}
```

### 2. Client dengan Reconnect Loop

```rust
use extcp::{TcpClient, Request, ClientConfig};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:7878";

    let config = ClientConfig {
        connect_timeout: Duration::from_secs(5),
        request_timeout: Duration::from_secs(10),
        auto_reconnect: true,
        ..ClientConfig::default()
    };

    let mut client = match TcpClient::connect_with_config(addr, config).await {
        Ok(c) => {
            println!("Terhubung ke {}", addr);
            c
        }
        Err(e) => {
            eprintln!("Gagal koneksi: {}. Retry dalam 3 detik...", e);
            tokio::time::sleep(Duration::from_secs(3)).await;
            TcpClient::connect_with_config(addr, config).await.unwrap()
        }
    };

    // Kirim beberapa request dengan auto-reconnect
    for i in 0..5 {
        let req = Request::builder("ping")
            .data(serde_json::json!({"seq": i}).to_string().as_bytes())
            .build();

        match client.request(req).await {
            Ok(res) => {
                println!("[{}] Status: {}, Data: {}", i, res.status, res.data);
            }
            Err(e) => {
                eprintln!("[{}] Error: {} — reconnecting...", i, e);
                // Client otomatis reconnect karena auto_reconnect: true
            }
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    client.disconnect().await;
    println!("Selesai.");
}
```

### 3. Connection Pool Usage

```rust
use extcp::{ConnectionPool, ClientConfig, Request};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = ConnectionPool::new(
        "127.0.0.1:7878",
        5, // max 5 koneksi simultan
        ClientConfig::default(),
    );

    println!("Pool dibuat. Idle: {}, Total permits: {}",
        pool.idle_count(), pool.total_permits());

    // Ambil client dari pool
    {
        let mut client = pool.get().await?;
        let res = client.client().request(
            Request::builder("ping").build()
        ).await?;
        println!("Response: {}", res.status);
        // client dikembalikan ke pool otomatis saat drop
    }

    println!("Setelah use - Idle: {}", pool.idle_count());

    // Ambil 3 client sekaligus
    let mut c1 = pool.get().await?;
    let mut c2 = pool.get().await?;
    let mut c3 = pool.get().await?;

    // Kirim request paralel
    let (r1, r2, r3) = tokio::join!(
        c1.client().request(Request::builder("ping").build()),
        c2.client().request(Request::builder("ping").build()),
        c3.client().request(Request::builder("ping").build()),
    );

    println!("R1: {}, R2: {}, R3: {}",
        r1?.status, r2?.status, r3?.status);

    // Ambil client permanen (keluar dari pool)
    let mut permanent_client = pool.get().await?;
    let owned = permanent_client.take();
    println!("Client permanen terambil. Idle: {}", pool.idle_count());

    Ok(())
}
```

### 4. Broadcast Chat

```rust
use extcp::{Router, TcpServer, Response, Request, Broadcast};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let broadcast = Arc::new(Broadcast::new());
    let mut router = Router::new();

    // Subscribe — klien baru mendapat channel
    {
        let bc = broadcast.clone();
        router.on("subscribe", move |_req: Request| {
            let bc = bc.clone();
            async move {
                let (id, _rx) = bc.subscribe();
                Response::ok(serde_json::json!({
                    "subscriber_id": id
                })).build()
            }
        });
    }

    // Send message — broadcast ke semua subscriber
    {
        let bc = broadcast.clone();
        router.on("send", move |req: Request| {
            let bc = bc.clone();
            async move {
                let data: serde_json::Value = serde_json::from_slice(&req.data)
                    .unwrap_or(serde_json::Value::Null);
                let msg = data.get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("");
                bc.send(msg.as_bytes()).await;
                Response::ok(serde_json::json!({"sent": true})).build()
            }
        });
    }

    // Unsubscribe
    {
        let bc = broadcast.clone();
        router.on("unsubscribe", move |req: Request| {
            let bc = bc.clone();
            async move {
                let data: serde_json::Value = serde_json::from_slice(&req.data)
                    .unwrap_or(serde_json::Value::Null);
                let id = data.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
                bc.unsubscribe(id);
                Response::ok(serde_json::json!({"unsubscribed": true})).build()
            }
        });
    }

    // Subscriber count
    {
        let bc = broadcast.clone();
        router.on("count", move |_req: Request| {
            let bc = bc.clone();
            async move {
                Response::ok(serde_json::json!({
                    "subscribers": bc.subscriber_count()
                })).build()
            }
        });
    }

    let server = TcpServer::new(router);
    server.run("0.0.0.0:7878").await.unwrap();
}
```

### 5. Server dengan Scoped Middleware

```rust
use extcp::{
    Router, TcpServer, Response, Request,
    logging_middleware, auth_middleware, timeout_middleware, custom,
};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Global: logging untuk semua route
    router.middleware(logging_middleware());

    // Route publik — tanpa auth
    router.on("health", |_req| async {
        Response::ok(serde_json::json!({"status": "ok"})).build()
    });

    router.on("public_data", |_req| async {
        Response::ok(serde_json::json!({"data": "public"})).build()
    });

    // Route admin — butuh auth + timeout
    router.middleware_scope(
        &["admin", "delete_user", "settings"],
        vec![
            auth_middleware(vec!["admin", "delete_user", "settings"]),
            timeout_middleware(Duration::from_secs(30)),
        ]
    );

    router.on("admin", |_req| async {
        Response::ok(serde_json::json!({"admin_panel": true})).build()
    });

    router.on("delete_user", |req: Request| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(serde_json::json!({
            "deleted": data.get("user_id")
        })).build()
    });

    router.on("settings", |_req| async {
        Response::ok(serde_json::json!({"theme": "dark"})).build()
    });

    // Route kritis — block semua request (maintenance)
    router.middleware_scope(
        &["maintenance_endpoint"],
        vec![block("Server dalam mode maintenance")]
    );

    router.on("maintenance_endpoint", |_req| async {
        Response::ok(serde_json::json!({"maintenance": true})).build()
    });

    println!("Server berjalan di 0.0.0.0:7878");
    println!("Routes: health, public_data, admin, delete_user, settings, maintenance_endpoint");

    let server = TcpServer::new(router);
    server.run("0.0.0.0:7878").await.unwrap();
}
```

### 6. File Upload

```rust
use extcp::{Router, TcpServer, Response, Request};
use std::fs;

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Upload file
    router.on("upload", |req: Request| async move {
        // Metadata dari data field
        let metadata: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);

        let filename = metadata.get("filename")
            .and_then(|f| f.as_str())
            .unwrap_or("unknown.bin");

        // File bytes dari files field
        if req.files.is_empty() {
            return Response::bad_request("tidak ada file yang dikirim").build();
        }

        let file_bytes = &req.files[0];

        // Simpan file (contoh: ke direktori uploads)
        let upload_dir = "uploads";
        fs::create_dir_all(upload_dir).ok();
        let path = format!("{}/{}", upload_dir, filename);

        match fs::write(&path, file_bytes) {
            Ok(()) => Response::ok(serde_json::json!({
                "uploaded": true,
                "filename": filename,
                "size": file_bytes.len(),
                "path": path
            })).build(),
            Err(e) => Response::internal_error(&format!("gagal simpan: {}", e)).build(),
        }
    });

    // Download file
    router.on("download", |req: Request| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);

        let filename = data.get("filename")
            .and_then(|f| f.as_str())
            .unwrap_or("");

        let path = format!("uploads/{}", filename);

        match fs::read(&path) {
            Ok(bytes) => {
                let mut res = Response::ok(serde_json::json!({
                    "filename": filename,
                    "size": bytes.len()
                })).build();
                // File dikirim sebagai bagian dari response
                // (dalam extcp, file bisa dikirim via req.files)
                res
            }
            Err(_) => Response::not_found(filename).build(),
        }
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

---

## API Reference Lengkap

### TcpServer

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `new` | `fn new(router: Router) -> Self` | Buat server dengan config default |
| `with_config` | `fn with_config(router: Router, config: ServerConfig) -> Self` | Buat server dengan config custom |
| `run` | `async fn run(&self, addr: &str) -> ExtcpResult<()>` | Jalankan server (blocking async loop) |
| `run_with_graceful` | `async fn run_with_graceful(&self, addr: &str, shutdown: watch::Receiver<bool>) -> ExtcpResult<()>` | Jalankan dengan graceful shutdown |
| `run_thread_per_core` | `fn run_thread_per_core(&self, addr: &str) -> ExtcpResult<()>` | Jalankan mode thread-per-core (blocking, 1 thread per core) |
| `run_thread_per_core_with_shutdown` | `fn run_thread_per_core_with_shutdown(&self, addr: &str) -> ExtcpResult<watch::Sender<bool>>` | Thread-per-core + return shutdown sender |
| `active_connections` | `fn active_connections(&self) -> usize` | Jumlah koneksi aktif saat ini |
| `connection_list` | `fn connection_list(&self) -> Vec<ConnectionInfo>` | Detail semua koneksi aktif |

### ServerConfig

| Field | Tipe | Default | Deskripsi |
|-------|------|---------|-----------|
| `max_connections` | `Option<usize>` | `None` | Batas koneksi (None = unlimited) |
| `request_timeout` | `Option<Duration>` | `None` | Timeout per request |
| `max_frame_size` | `usize` | `64 * 1024 * 1024` | Ukuran max frame (64MB) |
| `compress_threshold` | `usize` | `1024` | Threshold kompresi zstd (1KB) |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY |
| `max_pipeline` | `usize` | `1` | Pipeline parallel (1 = sequential) |
| `on_connect` | `Option<OnEvent>` | `None` | Callback koneksi baru |
| `on_disconnect` | `Option<OnEvent>` | `None` | Callback koneksi putus |
| `thread_per_core` | `Option<usize>` | `None` | Jumlah core untuk thread-per-core |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Opsi TCP Linux (cfg-gated) |

**Konstruktor:**

| Konstruktor | Deskripsi |
|-------------|-----------|
| `ServerConfig::default()` | Default config (pipeline sequential, kompresi 1KB) |
| `ServerConfig::extreme()` | Tanpa kompresi, pipeline 128, no timeout |
| `ServerConfig::thread_per_core(n)` | Thread-per-core dengan n core |
| `ServerConfig::extreme_thread_per_core(n)` | Extreme + thread-per-core |

### ConnectionInfo

| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `addr` | `SocketAddr` | Alamat klien |
| `connected_at` | `Instant` | Waktu koneksi dibuat |
| `requests_handled` | `u64` | Jumlah request yang telah ditangani |

### TcpClient

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `connect` | `async fn connect(addr: &str) -> ExtcpResult<Self>` | Koneksi dengan config default |
| `connect_with_config` | `async fn connect_with_config(addr: &str, config: ClientConfig) -> ExtcpResult<Self>` | Koneksi dengan config custom |
| `request` | `async fn request(&mut self, req: Request) -> ExtcpResult<Response>` | Kirim request + terima response (auto-reconnect) |
| `send` | `async fn send(&mut self, req: Request) -> ExtcpResult<()>` | Kirim request saja |
| `recv` | `async fn recv(&mut self) -> ExtcpResult<Response>` | Terima response saja |
| `is_connected` | `fn is_connected(&self) -> bool` | Cek status koneksi |
| `disconnect` | `async fn disconnect(&mut self)` | Putuskan koneksi |
| `addr` | `fn addr(&self) -> &str` | Alamat server |

### ClientConfig

| Field | Tipe | Default | Deskripsi |
|-------|------|---------|-----------|
| `connect_timeout` | `Duration` | 5s | Timeout koneksi |
| `request_timeout` | `Duration` | 30s | Timeout request |
| `auto_reconnect` | `bool` | `true` | Auto reconnect saat putus |
| `max_frame_size` | `usize` | 64MB | Ukuran max frame |
| `compress_threshold` | `usize` | 1KB | Threshold kompresi |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Opsi TCP Linux (cfg-gated) |

**Konstruktor:**

| Konstruktor | Deskripsi |
|-------------|-----------|
| `ClientConfig::default()` | Default config |
| `ClientConfig::extreme()` | Tanpa kompresi |

### Request

| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `id` | `u64` | ID unik (auto-generated dari counter global) |
| `route` | `Arc<str>` | Nama route |
| `data` | `Vec<u8>` | Payload utama |
| `headers` | `Vec<(Arc<str>, Arc<str>)>` | Header key-value pairs |
| `files` | `Vec<Vec<u8>>` | Lampiran file |

**Method:**

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `builder(route)` | `RequestBuilder` | Mulai builder pattern |
| `header(key, value)` | `Self` | Tambah header (chaining) |
| `get_header(key)` | `Option<&str>` | Ambil nilai header |

### RequestBuilder

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `data(data)` | `Self` | Set payload utama |
| `header(key, value)` | `Self` | Tambah header |
| `file(data)` | `Self` | Tambah lampiran file |
| `build()` | `Request` | Bangun Request final |

### Response

| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `status` | `u16` | Kode status HTTP |
| `id` | `u64` | ID (diisi server sesuai request id) |
| `data` | `JsonData` | Payload response (wrapper serde_json::Value) |
| `headers` | `AHashMap<Arc<str>, Arc<str>>` | Header response |

**Konstruktor (static convenience):**

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `ok(data)` | `ResponseBuilder` | Status 200 |
| `created(data)` | `ResponseBuilder` | Status 201 |
| `bad_request(msg)` | `ResponseBuilder` | Status 400 |
| `unauthorized(msg)` | `ResponseBuilder` | Status 401 |
| `forbidden(msg)` | `ResponseBuilder` | Status 403 |
| `not_found(route)` | `ResponseBuilder` | Status 404 |
| `internal_error(msg)` | `ResponseBuilder` | Status 500 |
| `service_unavailable(msg)` | `ResponseBuilder` | Status 503 |
| `send(data)` | `ResponseBuilder` | Status 200 (alias ok) |
| `error(status, msg)` | `ResponseBuilder` | Status custom |

**Method:**

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `is_ok()` | `bool` | `true` jika 200-299 |
| `is_error()` | `bool` | `true` jika >= 400 |
| `get_header(key)` | `Option<&str>` | Ambil header |

### ResponseBuilder

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `status(status)` | `Self` | Override status code |
| `id(id)` | `Self` | Set response ID |
| `header(key, value)` | `Self` | Tambah/override header |
| `build()` | `Response` | Bangun Response final |

### Router

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `new` | `fn new() -> Self` | Buat router kosong |
| `on` | `fn on<F, Fut>(&mut self, route: &str, handler: F) -> &mut Self` | Daftarkan route + handler |
| `middleware` | `fn middleware(&mut self, mw: MiddlewareFn) -> &mut Self` | Tambah global middleware |
| `middleware_scope` | `fn middleware_scope(&mut self, routes: &[&str], middlewares: Vec<MiddlewareFn>) -> &mut Self` | Middleware untuk route tertentu |
| `mount` | `fn mount(&mut self, prefix: &str, sub: &Router)` | Mount sub-router dengan prefix |
| `handle` | `fn handle(&self, req: Request) -> Pin<Box<dyn Future<Output = Response> + Send + 'static>>` | Dispatch request ke handler |
| `routes` | `fn routes(&self) -> impl Iterator<Item = &str>` | Iterator semua nama route |
| `route_count` | `fn route_count(&self) -> usize` | Jumlah route terdaftar |

### ConnectionPool

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `new` | `fn new(addr: &str, max_size: usize, config: ClientConfig) -> Self` | Buat pool baru |
| `get` | `async fn get(&self) -> ExtcpResult<PooledClient>` | Ambil client dari pool |
| `idle_count` | `fn idle_count(&self) -> usize` | Jumlah client idle |
| `total_permits` | `fn total_permits(&self) -> usize` | Total permit tersedia |

### PooledClient

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `client` | `fn client(&mut self) -> &mut TcpClient` | Akses mutable ke client |
| `take` | `fn take(self) -> TcpClient` | Ambil client permanen dari pool |

> Saat `PooledClient` di-drop, client otomatis dikembalikan ke pool (jika masih connected).

### Broadcast

| Method | Signature | Deskripsi |
|--------|-----------|-----------|
| `new` | `fn new() -> Self` | Buat broadcast baru |
| `subscribe` | `fn subscribe(&self) -> (u64, Receiver<Vec<u8>>)` | Daftar sebagai subscriber |
| `unsubscribe` | `fn unsubscribe(&self, id: u64)` | Lepas subscriber |
| `send` | `async fn send(&self, data: &[u8])` | Kirim ke semua subscriber |
| `send_to` | `fn send_to(&self, id: u64, data: &[u8]) -> bool` | Kirim ke subscriber tertentu |
| `subscriber_count` | `fn subscriber_count(&self) -> usize` | Jumlah subscriber aktif |

### Middleware

**Tipe:**

```rust
type MiddlewareFn = Arc<dyn Fn(Request, Next) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;
type Next = Arc<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;
```

**Fungsi bawaan:**

| Fungsi | Signature | Deskripsi |
|--------|-----------|-----------|
| `block(msg)` | `fn block(msg: &str) -> MiddlewareFn` | Block semua request, return 403 |
| `simple(f)` | `fn simple(f: impl Fn(Request) -> Response + Send + Sync + 'static) -> MiddlewareFn` | Middleware sinkron |
| `custom(f)` | `fn custom<F, Fut>(f: F) -> MiddlewareFn` | Full control (async) |
| `logging_middleware()` | `fn logging_middleware() -> MiddlewareFn` | Log route + data ke stdout |
| `auth_middleware(routes)` | `fn auth_middleware(allowed_routes: Vec<&str>) -> MiddlewareFn` | Cek header `authorization` |
| `timeout_middleware(dur)` | `fn timeout_middleware(duration: Duration) -> MiddlewareFn` | Timeout per request |

### Handler

**Tipe:**

```rust
type Handler = Box<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;
```

**Fungsi:**

| Fungsi | Signature | Deskripsi |
|--------|-----------|-----------|
| `handler(f)` | `fn handler<F, Fut>(f: F) -> Handler` | Buat boxed handler dari closure |

### ExtcpError

| Variansi | Deskripsi |
|----------|-----------|
| `Io(io::Error)` | Error TCP/IO |
| `Serialize(String)` | Gagal serialisasi bincode/JSON |
| `Deserialize(String)` | Gagal deserialisasi bincode/JSON |
| `Compression(String)` | Error kompresi/dekompresi zstd |
| `RouteNotFound(String)` | Route tidak terdaftar di router |
| `Timeout` | Request timeout (server atau client) |
| `ConnectionClosed` | Koneksi ditutup oleh peer |
| `PoolExhausted` | Semua koneksi pool sedang dipakai |
| `MaxFrameSizeExceeded { size, max }` | Frame melebihi batas `max_frame_size` |
| `Custom(String)` | Error custom (string bebas) |

**Method:**

| Method | Return | Deskripsi |
|--------|--------|-----------|
| `is_connection_error()` | `bool` | `true` untuk error koneksi (Io(ConnectionReset, ConnectionAborted, BrokenPipe, UnexpectedEof, ConnectionRefused), ConnectionClosed, Timeout) |

**Implementasi:**

| Trait | Deskripsi |
|-------|-----------|
| `std::fmt::Display` | Tampilan error untuk manusia |
| `std::error::Error` | Bisa digunakan sebagai trait object |
| `From<io::Error>` | Auto-convert dari IO error |
| `From<bincode::error::EncodeError>` | Auto-convert dari bincode encode error |
| `From<bincode::error::DecodeError>` | Auto-convert dari bincode decode error |
| `From<serde_json::Error>` | Auto-convert dari JSON error |
| `From<String>` | Auto-convert dari String ke Custom |
| `From<&str>` | Auto-convert dari &str ke Custom |

### status

57 konstanta kode status HTTP tersedia:

**1xx Informational:**

| Konstanta | Nilai |
|-----------|-------|
| `CONTINUE` | 100 |
| `SWITCHING_PROTOCOLS` | 101 |
| `PROCESSING` | 102 |
| `EARLY_HINTS` | 103 |

**2xx Success:**

| Konstanta | Nilai |
|-----------|-------|
| `OK` | 200 |
| `CREATED` | 201 |
| `ACCEPTED` | 202 |
| `NON_AUTHORITATIVE_INFORMATION` | 203 |
| `NO_CONTENT` | 204 |
| `RESET_CONTENT` | 205 |
| `PARTIAL_CONTENT` | 206 |
| `MULTI_STATUS` | 207 |
| `ALREADY_REPORTED` | 208 |
| `IM_USED` | 226 |

**3xx Redirection:**

| Konstanta | Nilai |
|-----------|-------|
| `MULTIPLE_CHOICES` | 300 |
| `MOVED_PERMANENTLY` | 301 |
| `FOUND` | 302 |
| `SEE_OTHER` | 303 |
| `NOT_MODIFIED` | 304 |
| `USE_PROXY` | 305 |
| `TEMPORARY_REDIRECT` | 307 |
| `PERMANENT_REDIRECT` | 308 |

**4xx Client Error:**

| Konstanta | Nilai |
|-----------|-------|
| `BAD_REQUEST` | 400 |
| `UNAUTHORIZED` | 401 |
| `PAYMENT_REQUIRED` | 402 |
| `FORBIDDEN` | 403 |
| `NOT_FOUND` | 404 |
| `METHOD_NOT_ALLOWED` | 405 |
| `NOT_ACCEPTABLE` | 406 |
| `PROXY_AUTHENTICATION_REQUIRED` | 407 |
| `REQUEST_TIMEOUT` | 408 |
| `CONFLICT` | 409 |
| `GONE` | 410 |
| `LENGTH_REQUIRED` | 411 |
| `PRECONDITION_FAILED` | 412 |
| `PAYLOAD_TOO_LARGE` | 413 |
| `URI_TOO_LONG` | 414 |
| `UNSUPPORTED_MEDIA_TYPE` | 415 |
| `RANGE_NOT_SATISFIABLE` | 416 |
| `EXPECTATION_FAILED` | 417 |
| `IM_A_TEAPOT` | 418 |
| `MISDIRECTED_REQUEST` | 421 |
| `UNPROCESSABLE_ENTITY` | 422 |
| `LOCKED` | 423 |
| `FAILED_DEPENDENCY` | 424 |
| `TOO_EARLY` | 425 |
| `UPGRADE_REQUIRED` | 426 |
| `PRECONDITION_REQUIRED` | 428 |
| `TOO_MANY_REQUESTS` | 429 |
| `REQUEST_HEADER_FIELDS_TOO_LARGE` | 431 |
| `UNAVAILABLE_FOR_LEGAL_REASONS` | 451 |

**5xx Server Error:**

| Konstanta | Nilai |
|-----------|-------|
| `INTERNAL_SERVER_ERROR` | 500 |
| `NOT_IMPLEMENTED` | 501 |
| `BAD_GATEWAY` | 502 |
| `SERVICE_UNAVAILABLE` | 503 |
| `GATEWAY_TIMEOUT` | 504 |
| `HTTP_VERSION_NOT_SUPPORTED` | 505 |
| `VARIANT_ALSO_NEGOTIATES` | 506 |
| `INSUFFICIENT_STORAGE` | 507 |
| `LOOP_DETECTED` | 508 |
| `NOT_EXTENDED` | 510 |
| `NETWORK_AUTHENTICATION_REQUIRED` | 511 |

---

## Common Patterns (Pola Umum)

### 1. Request-Response Pattern

Pola paling dasar: client kirim request, server kirim response.

```rust
// Server
router.on("get_time", |_req| async {
    Response::ok(serde_json::json!({
        "time": chrono::Utc::now().to_rfc3339()
    })).build()
});

// Client
let res = client.request(Request::builder("get_time").build()).await?;
let time = res.data.get("time").and_then(|t| t.as_str()).unwrap();
```

### 2. Shared State Pattern (DashMap)

Gunakan `DashMap` + `handler()` untuk state yang diakses banyak handler.

```rust
use std::sync::Arc;
use dashmap::DashMap;
use extcp::{Handler, handler, Request, Response};

type Store = DashMap<String, String>;

fn make_handlers(store: Arc<Store>) -> Vec<(&'static str, Handler)> {
    vec![
        ("set", handler(move |req: Request| {
            let store = store.clone();
            async move {
                let data: serde_json::Value = serde_json::from_slice(&req.data)
                    .unwrap_or(serde_json::Value::Null);
                let k = data.get("key").and_then(|k| k.as_str()).unwrap_or("").to_string();
                let v = data.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string();
                store.insert(k, v);
                Response::ok(serde_json::json!({"ok": true})).build()
            }
        })),
        ("get", handler(move |req: Request| {
            let store = store.clone();
            async move {
                let data: serde_json::Value = serde_json::from_slice(&req.data)
                    .unwrap_or(serde_json::Value::Null);
                let k = data.get("key").and_then(|k| k.as_str()).unwrap_or("");
                match store.get(k) {
                    Some(v) => Response::ok(serde_json::json!({"value": v.value()})).build(),
                    None => Response::not_found(k).build(),
                }
            }
        })),
    ]
}
```

### 3. Middleware Composition Pattern

Gabungkan beberapa middleware untuk pola yang reusable.

```rust
use extcp::{Router, logging_middleware, auth_middleware, timeout_middleware};
use std::time::Duration;

fn apply_default_middlewares(router: &mut Router) {
    router.middleware(logging_middleware());
    router.middleware(timeout_middleware(Duration::from_secs(10)));
}

fn apply_admin_middlewares(router: &mut Router, routes: &[&str]) {
    router.middleware_scope(
        routes,
        vec![
            auth_middleware(routes.to_vec()),
            timeout_middleware(Duration::from_secs(30)),
        ]
    );
}

// Penggunaan
let mut router = Router::new();
apply_default_middlewares(&mut router);
apply_admin_middlewares(&mut router, &["admin", "settings"]);
```

### 4. Dynamic Handler Pattern

Pilih handler berdasarkan kondisi runtime.

```rust
use extcp::{Handler, handler, Request, Response};

fn feature_flag_handler(feature: &str, enabled: bool) -> Handler {
    if enabled {
        match feature {
            "v2" => handler(|_req: Request| async move {
                Response::ok(serde_json::json!({"version": "v2"})).build()
            }),
            _ => handler(|_req: Request| async move {
                Response::ok(serde_json::json!({"version": "v1"})).build()
            }),
        }
    } else {
        handler(|_req: Request| async move {
            Response::error(503, "feature disabled").build()
        })
    }
}

// Registrasi
router.on("api", feature_flag_handler("v2", true));
```

### 5. Error Recovery Pattern

Tangani error dengan strategi retry/graceful degradation.

```rust
use extcp::{ExtcpError, TcpClient, Request};

async fn resilient_request(
    client: &mut TcpClient,
    req: Request,
    max_retries: u32,
) -> Result<extcp::Response, ExtcpError> {
    let mut last_err = None;

    for attempt in 0..max_retries {
        match client.request(req.clone()).await {
            Ok(res) if res.is_ok() => return Ok(res),
            Ok(res) => {
                // Response error dari server — jangan retry
                return Ok(res);
            }
            Err(e) if e.is_connection_error() => {
                eprintln!("Attempt {} failed: {}", attempt + 1, e);
                last_err = Some(e);
                tokio::time::sleep(std::time::Duration::from_millis(
                    100 * 2u64.pow(attempt)
                )).await;
            }
            Err(e) => return Err(e), // Non-connection error, langsung return
        }
    }

    Err(last_err.unwrap_or(ExtcpError::Custom("max retries reached".into())))
}
```

### 6. Rate Limiting Pattern

Batasi jumlah request per waktu.

```rust
use extcp::{custom, MiddlewareFn, Response};
use std::sync::Arc;
use parking_lot::Mutex;

fn rate_limit_middleware(max_per_second: usize) -> MiddlewareFn {
    let count = Arc::new(Mutex::new(0u64));
    let last_reset = Arc::new(Mutex::new(std::time::Instant::now()));

    custom(move |req, next| {
        let count = count.clone();
        let last_reset = last_reset.clone();
        async move {
            let mut c = count.lock();
            let mut lr = last_reset.lock();

            if lr.elapsed() > std::time::Duration::from_secs(1) {
                *c = 0;
                *lr = std::time::Instant::now();
            }

            *c += 1;
            if *c > max_per_second as u64 {
                return Response::error(429, "rate limit exceeded").build();
            }

            drop(c);
            drop(lr);
            next(req).await
        }
    })
}

// Penggunaan
router.middleware(rate_limit_middleware(100));
```

### 7. Authentication Pattern

Middleware autentikasi dengan role-based access.

```rust
use extcp::{custom, MiddlewareFn, Request, Response, Next};
use std::sync::Arc;

fn role_middleware(allowed_roles: Vec<&str>) -> MiddlewareFn {
    let roles: Vec<String> = allowed_roles.into_iter().map(String::from).collect();

    custom(move |req: Request, next: Next| {
        let roles = roles.clone();
        async move {
            // Cek token dari header
            let token = match req.get_header("authorization") {
                Some(t) => t,
                None => return Response::unauthorized("missing token").build(),
            };

            // Simulasi: decode role dari token
            let user_role = if token.starts_with("admin-") {
                "admin"
            } else if token.starts_with("user-") {
                "user"
            } else {
                return Response::unauthorized("invalid token").build();
            };

            // Cek apakah role diizinkan
            if roles.iter().any(|r| r == user_role) {
                next(req).await
            } else {
                Response::forbidden("insufficient permissions").build()
            }
        }
    })
}

// Penggunaan
router.middleware_scope(
    &["admin_panel", "delete_user"],
    vec![role_middleware(vec!["admin"])]
);
```

### 8. File Upload Pattern

Kirim file sebagai lampiran request.

```rust
use extcp::{Request, Response};

// Client: upload file
let file_bytes = std::fs::read("photo.jpg")?;
let metadata = serde_json::json!({"name": "photo.jpg", "size": file_bytes.len()});

let req = Request::builder("upload")
    .data(metadata.to_string().as_bytes())
    .file(file_bytes)
    .header("content-type", "image/jpeg")
    .build();

let res = client.request(req).await?;

// Server: terima file
router.on("upload", |req: Request| async move {
    // Metadata di data field
    let meta: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);
    let name = meta.get("name").and_then(|n| n.as_str()).unwrap_or("file");

    // File bytes di files field
    if req.files.is_empty() {
        return Response::bad_request("no file attached").build();
    }

    let file = &req.files[0];
    std::fs::write(format!("uploads/{}", name), file).ok();

    Response::ok(serde_json::json!({
        "uploaded": name,
        "size": file.len()
    })).build()
});
```

---

## Troubleshooting (Masalah Umum & Solusi)

### 1. Connection Refused

```
Error: io: Connection refused (os error 10061)
```

**Penyebab:** Server belum berjalan atau alamat/port salah.

**Solusi:**
- Pastikan server sudah `cargo run` dan listening
- Cek alamat dan port: `127.0.0.1:7878` vs `0.0.0.0:7878`
- Cek firewall: port 7878 mungkin diblokir
- Cek apakah process lain sudah menggunakan port: `netstat -ano | findstr 7878`

### 2. Connection Reset

```
Error: io: Connection reset by peer (os error 10054)
```

**Penyebab:** Server menutup koneksi secara tiba-tiba.

**Solusi:**
- Aktifkan `auto_reconnect: true` di `ClientConfig`
- Tangani error di handler server (jangan panic)
- Cek apakah server mengalami crash
- Gunakan `is_connection_error()` untuk retry logic

### 3. Request Timeout

```
Error: timeout
```

**Penyebab:** Request memakan waktu lebih lama dari `request_timeout`.

**Solusi:**
- Tingkatkan timeout: `request_timeout: Duration::from_secs(60)`
- Optimasi handler (kurangi blocking operation)
- Gunakan `tokio::spawn` untuk operasi berat
- Cek apakah server sedang overload

### 4. Route Not Found

```
Error: route 'xxx' not found
```

**Penyebab:** Route belum didaftarkan di Router.

**Solusi:**
- Cek `router.route_count()` dan `router.routes()` untuk list semua route
- Pastikan nama route **persis sama** (case-sensitive)
- Jika pakai `mount()`, pastikan prefix sudah benar (contoh: `/api/users` bukan `api/users`)
- Route tidak ditemukan otomatis return `Response::not_found(route)`

### 5. Pool Exhausted

```
Error: connection pool exhausted
```

**Penyebab:** Semua koneksi di pool sedang dipakai.

**Solusi:**
- Tingkatkan `max_size` di `ConnectionPool::new()`
- Pastikan `PooledClient` di-drop setelah selesai (otomatis kembali ke pool)
- Jangan `take()` client dari pool tanpa perlu
- Tambah error handling untuk skenario pool habis
- Gunakan `semaphore.available_permits()` untuk monitoring

### 6. Frame Too Large

```
Error: frame size 134217728 exceeds maximum 67108864
```

**Penyebab:** Payload melebihi `max_frame_size`.

**Solusi:**
- Tingkatkan `max_frame_size`: `max_frame_size: 256 * 1024 * 1024` (256MB)
- Kompress data sebelum dikirim (atau turunkan `compress_threshold`)
- Bagi data besar menjadi beberapa chunk/request
- Gunakan file upload pattern untuk file besar

### 7. Serialization Error

```
Error: serialize: ...
```

**Penyebab:** Gagal encode/decode data dengan bincode.

**Solusi:**
- Pastikan data bisa di-serialize (implements `Serialize`/`Deserialize`)
- Cek tipe data: `serde_json::Value` harus valid JSON
- Pastikan versi bincode kompatible
- Gunakan `bincode::serde::encode_to_vec()` untuk debug

### 8. Compression Error

```
Error: compression: ...
```

**Penyebab:** Gagal kompresi/dekompresi dengan zstd.

**Solusi:**
- Untuk skip kompresi: `compress_threshold: usize::MAX`
- Cek integritas data (rusak/corrupt)
- Pastikan client dan server menggunakan setting kompresi yang sama
- Turunkan `compress_threshold` untuk data yang lebih kecil

### 9. Address Already in Use

```
Error: io: Only one usage of each socket address is permitted (os error 10048)
```

**Penyebab:** Port sudah digunakan process lain.

**Solusi:**
- Cek process yang menggunakan port: `netstat -ano | findstr 7878`
- Matikan process lain yang menggunakan port yang sama
- Gunakan port berbeda
- Aktifkan `SO_REUSEADDR` (sudah aktif default di extcp)
- Tunggu beberapa detik (OS biasanya melepaskan port setelah TIME_WAIT)

### 10. Permission Denied

```
Error: io: Permission denied (os error 10013)
```

**Penyebab:** Port di bawah 1024 butuh hak akses root/admin.

**Solusi:**
- Gunakan port di atas 1024 (contoh: 7878)
- Jalankan server dengan hak admin/root (tidak direkomendasikan)
- Di Linux: `setcap` atau `sysctl net.ipv4.ip_unprivileged_port_start=0`
- Di Windows: jalankan terminal sebagai Administrator

---

## Glossary (Glossarium)

| Istilah | Definisi |
|---------|----------|
| **extcp** | Singkatan dari "Extensible TCP" — library jaringan TCP async untuk Rust |
| **Async** | Model pemrograman di mana operasi I/O berjalan tanpa memblokir thread utama |
| **TCP** | Transmission Control Protocol — protokol jaringan yang andal dan terorientasi koneksi |
| **Frame** | Satuan data yang dikirim lewat TCP, terdiri dari length prefix + flag + payload |
| **Length prefix** | Teknik framing di mana 4 byte pertama berisi panjang payload |
| **Payload** | Data yang diangkut dalam frame (Request atau Response yang sudah di-serialize) |
| **Bincode** | Format serialisasi biner yang cepat dan efisien untuk Rust |
| **zstd** | Zstandard — algoritma kompresi yang cepat dengan rasio kompresi tinggi |
| **Middleware** | Fungsi perantara yang dijalankan sebelum/sesudah handler untuk memproses request |
| **Handler** | Fungsi async yang menangani request dan mengembalikan response |
| **Router** | Komponen yang mencocokkan nama route ke handler yang sesuai |
| **Route** | Nama identifier untuk endpoint (contoh: "ping", "insert", "get_user") |
| **Scoped middleware** | Middleware yang hanya berlaku untuk route tertentu, bukan semua route |
| **Mount** | Proses menggabungkan sub-router ke parent router dengan prefix |
| **Connection pool** | Mekanisme reuse koneksi TCP untuk menghindari overhead buat koneksi baru |
| **PooledClient** | Wrapper di atas TcpClient yang otomatis mengembalikan koneksi ke pool saat drop |
| **RAII** | Resource Acquisition Is Initialization — pola di mana resource dikelola oleh lifetime |
| **Semaphore** | Struktur data untuk mengontrol akses ke jumlah koneksi terbatas |
| **Broadcast** | Sistem messaging pub/sub di mana satu pesan dikirim ke banyak subscriber |
| **Graceful shutdown** | Proses menghentikan server secara perlahan, menunggu request yang sedang berjalan selesai |
| **Thread-per-core** | Mode di mana tiap CPU core mendapat thread dan tokio runtime sendiri |
| **Work-stealing** | Scheduling model Tokio di mana thread yang idle mengambil tugas dari thread yang sibuk |
| **SO_REUSEPORT** | Socket option yang memungkinkan beberapa thread mendengarkan port yang sama |
| **TCP_NODELAY** | Socket option yang menonaktifkan Nagle's algorithm untuk mengurangi latency |
| **BufWriter** | Wrapper yang meng-buffer write operations untuk mengurangi jumlah syscall |
| **write_vectored** | Operasi write yang mengirimkan multiple buffer dalam satu syscall |
| **AHashMap** | HashMap berbasis AHash yang lebih cepat dari std HashMap |
| **Arc** | Atomic Reference Counted — smart pointer thread-safe untuk data yang di-share |
| **Arc\<str\>** | String yang di-share antar thread tanpa clone (zero-copy) |
| **AtomicU64** | Integer 64-bit yang thread-safe tanpa mutex |
| **DashMap** | HashMap concurrent yang thread-safe untuk shared state |
| **Drop** | Trait Rust yang dijalankan saat value keluar scope (otomatis cleanup) |
| **Pin** | Mencegah value dipindahkan di memori (penting untuk async) |
| **Box** | Smart pointer heap-allocated (digunakan untuk trait objects) |
| **Watch channel** | Channel tokio untuk broadcast value terbaru (untuk sinyal shutdown) |
| **Pipeline** | Jumlah request yang diproses paralel dalam satu koneksi |
| **Status code** | Kode numerik yang menunjukkan hasil operasi (200=OK, 404=Not Found, dll) |
| **Header** | Pasangan key-value tambahan yang disertakan dalam request/response |
| **Endpoint** | Titik akhir komunikasi (sama dengan route dalam konteks extcp) |
| **Serialization** | Proses mengubah struct Rust menjadi bytes untuk dikirim lewat jaringan |
| **Deserialization** | Proses mengubah bytes kembali menjadi struct Rust |
| **Socket** | Titik akhir komunikasi jaringan (address + port) |
| **Latency** | Waktu tunda antara pengiriman dan penerimaan data |
| **Throughput** | Jumlah data/permintaan yang bisa diproses per satuan waktu |
| **Concurrency** | Kemampuan menjalankan banyak tugas secara bersamaan |
| **Zero-copy** | Teknik transfer data tanpa mengopy bytes (hemat memori) |

---

## FAQ (Pertanyaan yang Sering Ditanyakan)

### 1. Apa beda extcp dengan HTTP framework seperti Actix/Axum?

extcp menggunakan **protokol TCP mentah** dengan format biner (bincode), bukan HTTP/1.1 atau HTTP/2. Keuntungannya: lebih cepat (tanpa overhead parsing HTTP), lebih ringan, dan lebih fleksibel untuk protokol custom. Kekurangannya: tidak kompatibel dengan browser HTTP, perlu client khusus.

### 2. Bisakah extcp digunakan untuk web server (HTTP)?

Secara teknis bisa, tapi extcp dirancang untuk protokol TCP custom. Jika butuh HTTP, gunakan Axum, Actix, atau Rocket. extcp cocok untuk: microservice internal, game server, chat server, atau sistem real-time yang tidak butuh kompatibilitas HTTP.

### 3. Bagaimana cara menangani error?

Gunakan pattern match pada `ExtcpError`:

```rust
match client.request(req).await {
    Ok(res) => { /* proses response */ }
    Err(ExtcpError::Timeout) => { /* retry */ }
    Err(ExtcpError::ConnectionClosed) => { /* reconnect */ }
    Err(e) => { /* handle error lain */ }
}
```

Gunakan `is_connection_error()` untuk cek apakah error berkaitan dengan koneksi (cocok untuk retry logic).

### 4. Bagaimana cara sharing state antar handler?

Gunakan `DashMap` + `Arc` + `handler()`:

```rust
use std::sync::Arc;
use dashmap::DashMap;
use extcp::{Handler, handler};

type Store = DashMap<String, serde_json::Value>;
let store = Arc::new(Store::new());

router.on("set", handler(move |req| {
    let store = store.clone();
    async move { /* ... */ }
}));
```

### 5. Bagaimana cara upload file?

Gunakan `RequestBuilder::file()`:

```rust
let file = std::fs::read("photo.jpg")?;
let req = Request::builder("upload")
    .data(b"metadata")
    .file(file)
    .build();
```

Di server, akses file dari `req.files[0]`.

### 6. Bagaimana cara melakukan graceful shutdown?

Gunakan `watch::channel`:

```rust
let (shutdown_tx, shutdown_rx) = watch::channel(false);
let server_handle = tokio::spawn(async move {
    server.run_with_graceful(addr, shutdown_rx).await
});
// ... nanti ...
shutdown_tx.send(true).unwrap();
```

Untuk thread-per-core, gunakan `run_thread_per_core_with_shutdown()`.

### 7. Bagaimana cara mengatur timeout?

Di server:

```rust
let config = ServerConfig {
    request_timeout: Some(Duration::from_secs(30)),
    ..ServerConfig::default()
};
```

Di client:

```rust
let config = ClientConfig {
    request_timeout: Duration::from_secs(30),
    ..ClientConfig::default()
};
```

Atau gunakan middleware `timeout_middleware()`.

### 8. Bagaimana cara melakukan kompresi data?

extcp sudah otomatis kompresi menggunakan zstd. Threshold default adalah 1KB. Untuk menonaktifkan:

```rust
// Server
let config = ServerConfig { compress_threshold: usize::MAX, .. };

// Client
let config = ClientConfig { compress_threshold: usize::MAX, .. };
```

### 9. Apakah extcp thread-safe?

Ya. `TcpServer`, `Router`, `ConnectionPool`, dan `Broadcast` bisa di-share antar thread. `TcpClient` tidak thread-safe (harus dipakai dari 1 task). Gunakan pool jika butuh concurrent access ke banyak client.

### 10. Bagaimana cara menambah middleware?

**Global** (semua route):

```rust
router.middleware(logging_middleware());
```

**Scoped** (route tertentu):

```rust
router.middleware_scope(&["admin"], vec![auth_middleware(vec!["admin"])]);
```

**Custom:**

```rust
use extcp::custom;

router.middleware(custom(|req, next| async move {
    println!("before: {}", req.route);
    let res = next(req).await;
    println!("after");
    res
}));
```

### 11. Bagaimana cara memantau jumlah koneksi aktif?

```rust
// Di server
println!("koneksi aktif: {}", server.active_connections());

for conn in server.connection_list() {
    println!("{} - {} request", conn.addr, conn.requests_handled);
}
```

### 12. Apakah extcp mendukung TLS/SSL?

Tidak. extcp menggunakan TCP mentah tanpa enkripsi. Untuk TLS, gunakan `tokio-rustls` atau `tokio-native-tls` sebagai layer di atas extcp, atau gunakan SSH tunnel untuk enkripsi.

### 13. Bagaimana cara melakukan load testing?

Gunakan multiple client dari connection pool:

```rust
let pool = ConnectionPool::new(addr, 100, ClientConfig::extreme());
let start = Instant::now();
let mut handles = vec![];

for _ in 0..1000 {
    let pool = pool.clone();
    handles.push(tokio::spawn(async move {
        let mut client = pool.get().await.unwrap();
        client.client().request(Request::builder("ping").build()).await
    }));
}

for h in handles { let _ = h.await; }
println!("{:.2} req/s", 1000.0 / start.elapsed().as_secs_f64());
```

### 14. Bagaimana cara menangani banyak request paralel dalam satu koneksi?

Gunakan `max_pipeline`:

```rust
let config = ServerConfig {
    max_pipeline: 128, // proses 128 request paralel
    ..ServerConfig::extreme()
};
```

Response akan di-reorder secara otomatis sesuai urutan request.

---

## Lisensi

Untuk penggunaan internal.
