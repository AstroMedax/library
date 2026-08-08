# extcp

High-performance async TCP networking library for Rust. Built for international-scale systems handling millions of requests per second.

## Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Module Overview](#module-overview)
- [Protocol](#protocol)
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
- [HTTP Status Codes](#http-status-codes)
- [Modular Architecture](#modular-architecture)
- [Monolithic Architecture](#monolithic-architecture)
- [Mode Comparison](#mode-comparison)
- [Performance](#performance)
- [Concepts & Architecture](#concepts--architecture)
- [Step-by-Step Tutorial](#step-by-step-tutorial)
- [Complete Examples](#complete-examples)
- [Complete API Reference](#complete-api-reference)
- [Common Patterns](#common-patterns)
- [Troubleshooting](#troubleshooting)
- [Glossary](#glossary)
- [FAQ](#faq)

---

## Features

- **Length-prefixed binary protocol** — 4-byte LE u32 frame, bincode v2 serialization
- **zstd compression** — automatic compression/decompression for large payloads, chunked streaming for payloads >128KB
- **Async middleware chain** — Koa-style `next()` pattern, global + per-route scoped middleware
- **Router** — string-based route dispatch, sub-router mounting
- **Connection pool** — RAII return-to-pool via `Drop`, semaphore-based concurrency control
- **Broadcast** — pub/sub messaging with dead-connection cleanup
- **Graceful shutdown** — `tokio::sync::watch` based shutdown signal
- **Thread-per-core** — server mode with 1 thread per CPU core, zero synchronization
- **Linux TCP socket options** — TCP_CORK, TCP_QUICKACK, SO_BUSY_POLL, TCP_FASTOPEN, TCP_DEFER_ACCEPT (cfg-gated Linux)
- **io_uring backend** — monoio runtime, completion-based I/O, auto-detected on Linux compile
- **Extreme mode** — `TCP_NODELAY`, `AtomicU64` counters, `write_vectored`, `BufWriter`, zero-copy `BytesMut` pool

---

## Installation

### As a direct dependency

```toml
[dependencies]
extcp = { path = "library/extcp" }
```

### Required dependencies

```toml
tokio = "1"           # async runtime
serde = "1"           # serialization
serde_json = "1"      # JSON
bincode = "2"         # binary serialization
bytes = "1"           # buffer
zstd = "0.13"         # compression
ahash = "0.8"         # fast hash map
parking_lot = "0.12"  # mutex/rwlock
socket2 = "0.5"       # SO_REUSEPORT
ctrlc = "3"           # shutdown handler
libc = "0.2"          # Linux TCP socket options (Linux only)
monoio = "0.2"        # io_uring runtime (Linux only)
```

---

## Quick Start

### Minimal Server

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

### Minimal Client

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

## Module Overview

| Module | Purpose |
|--------|---------|
| `protocol` | Request/Response types, frame reading/writing, compression, bincode v2 |
| `router` | Route dispatch, middleware chain, sub-router mounting |
| `server` | TCP server, connection management, graceful shutdown, thread-per-core |
| `client` | TCP client, auto-reconnect, request/response, BufWriter + FrameReader |
| `pool` | Connection pooling with RAII return |
| `broadcast` | Pub/sub messaging |
| `middleware` | Middleware types and built-in middleware |
| `handler` | Handler type alias and helper |
| `error` | Error types |
| `status` | HTTP status code constants (57 codes) |

### Direct exports from crate root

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

## Protocol

### Wire Format

```
[4 bytes: length LE u32] [1 byte: flag] [payload]
```

| Flag | Meaning |
|------|---------|
| `0x00` | Raw (no compression) |
| `0x01` | zstd compressed (single frame) |
| `0x02` | zstd compressed chunked (streaming) |

**Chunked compression** (payload >128KB) splits data into 64KB chunks, compresses each independently:
```
[4B frame_len] [1B FLAG_CHUNKED] [4B chunk_count]
[4B chunk0_len] [1B FLAG_ZSTD] [compressed_chunk0]
[4B chunk1_len] [1B FLAG_ZSTD] [compressed_chunk1]
...
```
Peak memory: 64KB constant (vs 2x payload for single-frame).

Payload is bincode v2 serialized `Request` or `Response`.

### Serialization

```rust
use extcp::{Request, Response};

// Request sent to server
let req = Request::builder("insert")
    .data(b"hello world")
    .header("auth", "token123")
    .file(file_bytes)
    .build();

// Response sent to client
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

// Direct access
println!("route: {}", req.route);
println!("data: {:?}", req.data);
println!("files: {} attachments", req.files.len());
println!("headers: {:?}", req.headers);
```

**Request Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `id` | `u64` | Unique ID (auto-generated) |
| `route` | `Arc<str>` | Route name |
| `data` | `Vec<u8>` | Main payload |
| `headers` | `Vec<(Arc<str>, Arc<str>)>` | Header key-value pairs |
| `files` | `Vec<Vec<u8>>` | File attachments |

### Response

```rust
use extcp::Response;

// Convenience builders
let res = Response::ok(serde_json::json!({"status": "ok"})).build();
let res = Response::created(data).build();
let res = Response::bad_request("missing 'key'").build();
let res = Response::unauthorized("no token").build();
let res = Response::forbidden("denied").build();
let res = Response::not_found("route").build();
let res = Response::internal_error("panic").build();
let res = Response::service_unavailable("down").build();

// Custom status
let res = Response::error(418, "I'm a teapot").build();

// With headers
let res = Response::ok(data)
    .header("content-type", "application/json")
    .build();
```

**Response Methods:**

| Method | Return |
|--------|--------|
| `is_ok()` | `true` if status 200-299 |
| `is_error()` | `true` if status >= 400 |
| `get_header(key)` | `Option<&str>` |

---

## Router

### Basic Routes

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
    // process data...
    Response::ok(serde_json::json!({"inserted": true})).build()
});
```

### Check Route Count

```rust
println!("total routes: {}", router.route_count());
for route in router.routes() {
    println!("  - {route}");
}
```

### Global Middleware

Applied to **all routes**.

```rust
use extcp::{Router, logging_middleware, block, timeout_middleware};
use std::time::Duration;

let mut router = Router::new();

// Log all requests
router.middleware(logging_middleware());

// Block all requests (maintenance mode)
router.middleware(block("server under maintenance"));

// 5 second timeout for all requests
router.middleware(timeout_middleware(Duration::from_secs(5)));
```

### Scoped Middleware (Per-Route)

Only applies to specific routes. Other routes are **skipped**.

```rust
use extcp::{Router, custom, Response};

let mut router = Router::new();

// Auth only for admin routes
router.middleware_scope(
    &["admin", "delete", "settings"],
    vec![custom(|req, next| async move {
        match req.get_header("authorization") {
            Some(_) => next(req).await,
            None => Response::unauthorized("invalid token").build(),
        }
    })]
);

// Route "admin" → auth applied
// Route "public" → no auth
router.on("admin", |_req| async { Response::ok(data).build() });
router.on("public", |_req| async { Response::ok(data).build() });
```

**Example: Multi-middleware per route**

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

// API router with its own middleware
let mut api = Router::new();
api.on("users", |_req| async { Response::ok(data).build() });
api.on("posts", |_req| async { Response::ok(data).build() });
api.middleware(logging_middleware());

// Root router
let mut root = Router::new();
root.on("health", |_req| async { Response::ok(data).build() });
root.mount("/api", api);

// Result:
// "health"       → root handler (no logging)
// "/api/users"   → api handler + api middleware (logging)
// "/api/posts"   → api handler + api middleware (logging)
```

### Scoped Middleware + Mount

```rust
let mut admin = Router::new();
admin.on("users", |_req| async { Response::ok(data).build() });
admin.on("settings", |_req| async { Response::ok(data).build() });

// Scoped middleware only for "users" in sub-router
admin.middleware_scope(&["users"], vec![auth_check()]);

let mut root = Router::new();
root.mount("admin", admin);

// Result:
// "admin/users"     → auth_check applied
// "admin/settings"  → no auth_check
```

---

## Middleware

### Types

```rust
// Middleware function signature
type MiddlewareFn = Arc<dyn Fn(Request, Next) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;

// Next callback (forward to next handler)
type Next = Arc<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync>;
```

### Built-in Middleware

| Function | Purpose | Example |
|----------|---------|---------|
| `block(msg)` | Block all requests, return 403 | `block("maintenance")` |
| `simple(f)` | Sync middleware: `Fn(Request) -> Response` | `simple(\|req\| Response::ok(data).build())` |
| `custom(f)` | Full control: `async Fn(Request, Next) -> Response` | See below |
| `logging_middleware()` | Log route + data to stdout | `logging_middleware()` |
| `auth_middleware(routes)` | Check `authorization` header for specific routes | `auth_middleware(vec!["admin"])` |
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

### Middleware Chain Order

```
Request
  → mw1 (outermost, registered first)
    → mw2
      → mw3 (innermost, registered last)
        → handler
```

---

## Server

### Basic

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

// Extreme mode (no timeout, no compression)
let config = ServerConfig::extreme();
//   compress_threshold: usize::MAX (skip compression)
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

**ServerConfig Fields:**

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `max_connections` | `Option<usize>` | `None` | Max connection limit (0 = unlimited) |
| `request_timeout` | `Option<Duration>` | `None` | Per-request timeout |
| `max_frame_size` | `usize` | `64MB` | Maximum frame size |
| `compress_threshold` | `usize` | `1KB` | Compression threshold (payload > threshold → compress) |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY (zero-delay ACK) |
| `max_pipeline` | `usize` | `1` | Pipeline parallel (1 = sequential, >1 = parallel) |
| `on_connect` | `Option<OnEvent>` | `None` | New connection callback |
| `on_disconnect` | `Option<OnEvent>` | `None` | Disconnection callback |
| `thread_per_core` | `Option<usize>` | `None` | Number of cores for thread-per-core (0 = auto-detect) |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Linux TCP options (cfg-gated) |

### Graceful Shutdown

```rust
use tokio::sync::watch;
use extcp::{TcpServer, Router};

let router = build_router();
let server = TcpServer::new(router);

let (shutdown_tx, shutdown_rx) = watch::channel(false);

// Run server in background
let server_handle = tokio::spawn({
    let server = server.clone();
    async move {
        server.run_with_graceful("0.0.0.0:7878", shutdown_rx).await.unwrap();
    }
});

// ... do something ...

// Shutdown server
shutdown_tx.send(true).unwrap();
server_handle.await.unwrap();
```

### Connection Info

```rust
let server = TcpServer::new(router);

// Active connection count
println!("connections: {}", server.active_connections());

// Detail per connection
for conn in server.connection_list() {
    println!("{} connected at {:?}, {} requests",
        conn.addr, conn.connected_at, conn.requests_handled);
}
```

### Pipeline Parallel

```rust
use extcp::{TcpServer, ServerConfig, Router};

let config = ServerConfig {
    max_pipeline: 128, // process 128 requests in parallel per connection
    ..ServerConfig::extreme()
};

let server = TcpServer::with_config(router, config);
server.run("0.0.0.0:7878").await?;
```

- `max_pipeline: 1` → Sequential (requests processed in order)
- `max_pipeline: 128` → Parallel (requests processed concurrently, responses reordered)

---

## Thread-Per-Core

Mode where each CPU core gets its own thread + tokio runtime. No work-stealing, no synchronization.

### Configuration

```rust
use extcp::{TcpServer, ServerConfig, Router};

let router = build_router();

// Auto-detect number of cores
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

### With Graceful Shutdown

```rust
let config = ServerConfig {
    thread_per_core: Some(4),
    ..ServerConfig::extreme()
};

let server = TcpServer::with_config(router, config);

// Returns shutdown sender
let shutdown_tx = server.run_thread_per_core_with_shutdown("0.0.0.0:7878")?;

// Shutdown
shutdown_tx.send(true)?;
```

### How It Works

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

- Each thread has its own TcpListener (SO_REUSEPORT)
- Kernel distributes connections to each listener
- Each connection is "pinned" to 1 core (never moves)
- 0 synchronization, 0 mutex
```

### When to Use Thread-Per-Core

| Scenario | Recommendation |
|----------|----------------|
| High throughput, many cores | Thread-per-core |
| Many concurrent connections | Thread-per-core |
| Predictable load balancing | Thread-per-core |
| Single core / embedded | Work-stealing |
| Unbalanced load | Work-stealing |

---

## Linux TCP Socket Options

Linux-specific TCP socket options for performance optimization. Gated with `#[cfg(target_os = "linux")]` — no effect on Windows/macOS.

### LinuxTcpOptions

```rust
use extcp::LinuxTcpOptions;

// Default — all options disabled
let opts = LinuxTcpOptions::new();

// Auto-detect — enable based on platform
let opts = LinuxTcpOptions::auto();
// Linux: tcp_quickack=true, tcp_fastopen=true
// Windows/macOS: all off

// Ultra low latency — for real-time, gaming
let opts = LinuxTcpOptions::ultra_low_latency();
// tcp_quickack=true, so_busy_poll=Some(50), tcp_fastopen=true

// High throughput — for bulk transfers
let opts = LinuxTcpOptions::high_throughput();
// tcp_cork=true, tcp_fastopen=true, tcp_defer_accept=true
```

### LinuxTcpOptions Fields

| Field | Type | Default (auto) | Description |
|-------|------|----------------|-------------|
| `tcp_cork` | `bool` | `false` | Buffer data until MTU before sending (throughput) |
| `tcp_quickack` | `bool` | `true` | ACK immediately without delay (latency) |
| `so_busy_poll` | `Option<u32>` | `None` | Busy-poll microseconds (latency, CPU trade-off) |
| `tcp_fastopen` | `bool` | `true` | Send data in SYN (saves 1 RTT) |
| `tcp_defer_accept` | `bool` | `false` | Defer accept until data arrives (throughput) |

### Use with Server

```rust
use extcp::{TcpServer, ServerConfig, LinuxTcpOptions, Router};

let config = ServerConfig {
    linux_tcp: LinuxTcpOptions::ultra_low_latency(),
    ..ServerConfig::default()
};

let server = TcpServer::with_config(router, config);
server.run("0.0.0.0:7878").await?;
```

### Use with Client

```rust
use extcp::{TcpClient, ClientConfig, LinuxTcpOptions};

let config = ClientConfig {
    linux_tcp: LinuxTcpOptions::ultra_low_latency(),
    ..ClientConfig::default()
};

let mut client = TcpClient::connect_with_config("127.0.0.1:7878", config).await?;
```

### Technical Details

| Option | Level | When Applied | Tool |
|--------|-------|--------------|------|
| `tcp_cork` | Connection | After accept/connect | `libc::setsockopt` |
| `tcp_quickack` | Connection | After accept/connect + after recv | `libc::setsockopt` |
| `so_busy_poll` | Connection | After accept/connect | `libc::setsockopt` |
| `tcp_fastopen` | Listener | Before `listen()` | `libc::setsockopt` |
| `tcp_defer_accept` | Listener | Before `listen()` | `libc::setsockopt` |

---

## io_uring Backend

Alternative I/O backend using `monoio` (ByteDance) with completion-based I/O via io_uring. Auto-detected when compiled on Linux.

### Features

- **Auto-detection** — monoio activates automatically on Linux, no feature flag needed
- **Wire-compatible** — same frame protocol (bincode v2, length-prefixed) as tokio version
- **Thread-per-core** — monoio uses thread-per-core model (1 thread per CPU core)
- **Zero-copy** — ownership-transfer buffer model (not reference passing)

### When to Use io_uring

| Scenario | Recommendation |
|----------|----------------|
| Linux production server | io_uring (auto-detected) |
| Windows/macOS development | Tokio (default) |
| High throughput, low latency | io_uring |
| Tokio ecosystem compatibility | Tokio |

### Architecture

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

### Modules

| Module | Description |
|--------|-------------|
| `uring_protocol` | Frame protocol for monoio (ownership-transfer buffers) |
| `uring_server` | `UringServer` with `monoio::RuntimeBuilder::<IoUringDriver>` |
| `uring_client` | `UringClient` for monoio runtime context |

### Example (Linux)

Server with io_uring:

```rust
use extcp::{UringServer, Router};

let mut router = Router::new();
router.on("ping", |_req| async {
    Response::ok(serde_json::json!("pong")).build()
});

// monoio runtime — automatically uses io_uring on Linux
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

| Crate | Target | Description |
|-------|--------|-------------|
| `monoio` | Linux only | io_uring runtime (ByteDance) |

---

## Chunked Streaming Compression

zstd streaming compression for large payloads (>128KB). Splits data into 64KB chunks and compresses each independently.

### Problem

`zstd::encode_all()` requires the full payload in memory. For 100MB payload → peak memory ~200MB (buffer + compressed).

### Solution

Chunked streaming compresses per 64KB chunk → peak memory 64KB constant.

### Wire Format

```
Outer frame:
  [4B frame_len] [1B FLAG_CHUNKED = 0x02] [4B chunk_count]

Sub-frames (per chunk):
  [4B chunk_len] [1B FLAG_ZSTD = 0x01] [compressed_chunk]
```

### Threshold

```rust
// write_frame_auto() selects strategy automatically:
if payload.len() > 128 * 1024 {  // > 2 * CHUNK_SIZE
    write_frame_chunked(writer, payload).await?;  // chunked
} else if payload.len() > compress_threshold {
    // single zstd frame
} else {
    // raw (no compression)
}
```

### Comparison

| Strategy | Peak Memory | Best For |
|----------|-------------|----------|
| Raw (no compression) | Payload size | Small payloads (<1KB) |
| Single zstd frame | 2x payload size | Payloads 1KB - 128KB |
| Chunked streaming | 64KB constant | Payloads >128KB |

### Compatibility

- Tokio `FrameReader` — supports FLAG_CHUNKED (dual decode path)
- JS client — needs to detect flag byte `0x02` (1-byte flag)
- io_uring `FrameReader` — supports FLAG_CHUNKED

---

## Client

### Basic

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
//   compress_threshold: usize::MAX (skip compression)

// Custom
let config = ClientConfig {
    connect_timeout: Duration::from_secs(10),
    request_timeout: Duration::from_secs(60),
    ..ClientConfig::default()
};

let mut client = TcpClient::connect_with_config("127.0.0.1:7878", config).await?;
```

**ClientConfig Fields:**

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `connect_timeout` | `Duration` | 5s | Connection timeout |
| `request_timeout` | `Duration` | 30s | Per-request timeout |
| `auto_reconnect` | `bool` | `true` | Auto reconnect on disconnect |
| `max_frame_size` | `usize` | 64MB | Maximum frame size |
| `compress_threshold` | `usize` | 1KB | Compression threshold |
| `tcp_nodelay` | `bool` | `true` | TCP_NODELAY |
| `linux_tcp` | `LinuxTcpOptions` | `LinuxTcpOptions::auto()` | Linux TCP options (cfg-gated) |

### Send + Receive (Manual)

```rust
use extcp::{TcpClient, Request};

let mut client = TcpClient::connect(addr).await?;

// Send request
client.send(Request::builder("insert").data(b"hello").build()).await?;

// Receive response
let res = client.recv().await?;
```

### File Upload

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

// If connection drops, next request auto-reconnects
let res = client.request(req).await?;  // auto-reconnect if needed
```

### Client Methods

| Method | Return | Description |
|--------|--------|-------------|
| `connect(addr)` | `ExtcpResult<TcpClient>` | Connect to server |
| `connect_with_config(addr, config)` | `ExtcpResult<TcpClient>` | Connect with custom config |
| `request(req)` | `ExtcpResult<Response>` | Send + receive (auto-reconnect) |
| `send(req)` | `ExtcpResult<()>` | Send request only |
| `recv()` | `ExtcpResult<Response>` | Receive response only |
| `is_connected()` | `bool` | Connection status |
| `disconnect()` | `()` | Disconnect |
| `addr()` | `&str` | Server address |

---

## Connection Pool

```rust
use extcp::{ConnectionPool, ClientConfig, Request};

let pool = ConnectionPool::new(
    "127.0.0.1:7878",
    10, // max connections
    ClientConfig::default(),
);

// Get client from pool
let mut client = pool.get().await?;
let res = client.client().request(req).await?;

// Client auto-returned to pool on drop
// Or take permanently
let owned_client = client.take();
```

### Pool Methods

| Method | Return | Description |
|--------|--------|-------------|
| `get()` | `ExtcpResult<PooledClient>` | Get client from pool |
| `idle_count()` | `usize` | Number of idle clients |
| `total_permits()` | `usize` | Total available permits |

### PooledClient

| Method | Return | Description |
|--------|--------|-------------|
| `client()` | `&mut TcpClient` | Access client |
| `take()` | `TcpClient` | Take client permanently (exit pool) |

---

## Broadcast

```rust
use extcp::Broadcast;

let broadcast = Broadcast::new();

// Subscribe
let (id, mut rx) = broadcast.subscribe();

// Send to all subscribers
broadcast.send(b"hello everyone").await;

// Send to specific subscriber
broadcast.send_to(id, b"hello you");

// Unsubscribe
broadcast.unsubscribe(id);

// Subscriber count
println!("subscribers: {}", broadcast.subscriber_count());
```

### Broadcast Methods

| Method | Return | Description |
|--------|--------|-------------|
| `subscribe()` | `(u64, Receiver)` | Subscribe, return ID + receiver |
| `unsubscribe(id)` | `()` | Unsubscribe |
| `send(data)` | `()` | Send to all subscribers |
| `send_to(id, data)` | `bool` | Send to specific subscriber |
| `subscriber_count()` | `usize` | Active subscriber count |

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

### Two Ways to Create Handlers

#### 1. Plain async fn (Zero-cost)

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

// Register
router.on("list_users", list_users);
router.on("health", health);
```

#### 2. `handler()` — Boxed trait object (Flexible)

```rust
use extcp::{Request, Response, Handler, handler};
use std::sync::Arc;
use dashmap::DashMap;

type Store = DashMap<String, serde_json::Value>;

// Handler that needs shared state — can't be plain async fn
// because Arc<Store> must be cloned into the closure
fn dump_handler(store: Arc<Store>) -> Handler {
    handler(move |_: Request| {
        let store = store.clone(); // clone Arc into closure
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

// Register
let store = Arc::new(Store::new());
router.on("dump", dump_handler(store.clone()));
router.on("insert", insert_handler(store.clone()));
```

### Comparison

| Aspect | `handler()` (boxed) | Plain async fn |
|--------|---------------------|----------------|
| **Allocation** | Heap alloc (Box + Pin) | Zero alloc |
| **Performance** | Slightly slower (vtable indirection) | Faster (inlinable) |
| **Flexibility** | Can be stored, passed, returned | Can only be called directly |
| **Type erasure** | Yes (all become `Handler`) | No (type-specific) |
| **Closure capture** | Can capture anything | Can capture anything |
| **Compile-time check** | More lenient (dynamic) | Stricter (generic) |

### When to Use What

```
No state?               → plain async fn
Has shared state (Arc)? → handler()
Dynamic dispatch?       → handler()
Composable/chainable?   → handler()
Performance critical?   → plain async fn
```

### Case Studies

**Case 1: Handler needs shared state (Use `handler()`)**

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

// Register from vector (dynamic dispatch)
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

**Case 2: Handler without state (Use plain async fn)**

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

// Register — zero-cost, compiler inlines
router.on("health", health);
router.on("version", version);
router.on("404", not_found);
```

**Case 3: Dynamic handler selection (Use `handler()`)**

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

// Handler choice determined at runtime
let mode = std::env::var("MODE").unwrap_or("minimal".into());
router.on("status", get_handler(&mode));
```

**Case 4: Middleware + Handler composition**

```rust
use extcp::{Handler, handler, custom, MiddlewareFn, Request, Response};
use std::time::Instant;

// Handler that logs execution time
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

// Or use middleware (cleaner)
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
            // process response
        } else {
            eprintln!("server error: {}", res.status);
        }
    }
    Err(ExtcpError::Io(e)) => {
        eprintln!("connection error: {}", e);
    }
    Err(ExtcpError::Timeout) => {
        eprintln!("request timeout");
    }
    Err(ExtcpError::RouteNotFound(route)) => {
        eprintln!("route '{}' not found", route);
    }
    Err(ExtcpError::ConnectionClosed) => {
        eprintln!("connection closed");
    }
    Err(ExtcpError::PoolExhausted) => {
        eprintln!("pool exhausted");
    }
    Err(ExtcpError::MaxFrameSizeExceeded { size, max }) => {
        eprintln!("frame {} too large (max: {})", size, max);
    }
    Err(e) => {
        eprintln!("other error: {}", e);
    }
}

// Check if error is connection-related
if err.is_connection_error() {
    // retry or reconnect
}
```

### Error Variants

| Variant | Description |
|---------|-------------|
| `Io(io::Error)` | TCP/IO error |
| `Serialize(String)` | Serialization failed |
| `Deserialize(String)` | Deserialization failed |
| `Compression(String)` | zstd compression error |
| `RouteNotFound(String)` | Route not registered |
| `Timeout` | Request timeout |
| `ConnectionClosed` | Connection closed by peer |
| `PoolExhausted` | All pool connections in use |
| `MaxFrameSizeExceeded { size, max }` | Frame exceeds max size |
| `Custom(String)` | Custom error |

---

## HTTP Status Codes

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

57 status codes available from 1xx to 5xx.

---

## Modular Architecture

Architecture where each feature is split into separate modules. Suitable for large projects or microservices.

### Structure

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

### Example: Modular Server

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

    // process registration...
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

    // Auth routes (no auth check)
    router.on("login", auth::login);
    router.on("register", auth::register);

    // User routes (with auth check)
    router.on("get_user", users::get_user);
    router.on("list_users", users::list_users);

    // Post routes
    router.on("get_post", posts::get_post);
    router.on("create_post", posts::create_post);

    // Scoped auth for admin routes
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

### Example: Sub-Router Modular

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

**Resulting routes:**

```
/api/health       → api health handler
/api/version      → api version handler
/api/users/list   → users list handler
/api/users/detail → users detail handler
```

---

## Monolithic Architecture

Architecture where all routes and handlers are in one file. Suitable for small projects or prototypes.

### Structure

```
src/
├── main.rs
└── routes.rs
```

### Example: Monolithic Server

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

## Mode Comparison

| Aspect | Modular | Monolithic |
|--------|---------|------------|
| **Best for** | Large projects, many devs | Small projects, prototypes |
| **Scalability** | High (add modules) | Limited (1 file) |
| **Maintainability** | Easy (split responsibility) | Hard (everything in one place) |
| **Testing** | Easy (test per module) | Medium (combined tests) |
| **Dev speed** | Slower (more structure) | Faster (write directly) |
| **Reuse** | Easy (move modules) | Hard (copy-paste) |
| **Middleware** | Per-module scope | Global or manual scope |

### When to Use What

| Scenario | Recommendation |
|----------|----------------|
| Prototype / MVP | Monolithic |
| Solo developer, < 20 routes | Monolithic |
| Team > 2 people | Modular |
| Route > 50 | Modular |
| Microservice | Modular |
| Library / framework | Modular |
| Hackathon / demo | Monolithic |

---

## Performance

### Optimizations Already Implemented

| Optimization | Description |
|--------------|-------------|
| `TCP_NODELAY` | Zero-delay ACK, reduce latency |
| `BufWriter` | Buffer writes, reduce syscall |
| `FrameReader` + BytesMut pool | Buffer reuse, zero alloc per frame |
| `write_vectored` | Multi-buffer write in 1 syscall |
| `AtomicU64` counter | Lock-free request counter |
| `AHashMap` | O(1) route lookup, faster than HashMap |
| `Arc<str>` | Zero-clone for route and headers |
| `bincode v2` | Fast binary serialization |
| `zstd` | Fast compression for large payloads |
| `serde_bytes` | JSON → bincode optimization |
| `LinuxTcpOptions` | TCP_CORK, TCP_QUICKACK, SO_BUSY_POLL, TCP_FASTOPEN, TCP_DEFER_ACCEPT |
| `io_uring` (Linux) | Completion-based I/O via monoio runtime |
| Chunked streaming | zstd per-chunk, constant 64KB peak memory |

### Benchmarks

```
Work-stealing (default):
  ~50k-100k req/s (depends on handler)

Thread-per-core:
  ~150k-300k req/s (2-3x faster)
```

### Performance Tips

1. **Use `compress_threshold: usize::MAX`** to skip compression (small payloads)
2. **Use `max_pipeline: 128`** for parallel request processing
3. **Use thread-per-core** for high throughput
4. **Use `AHashMap`** for custom state storage
5. **Minimize `req.data` size** — serialize with bincode, not JSON string

---

## Concepts & Architecture

### What is extcp?

extcp is an async TCP networking library for Rust. It provides a high-level abstraction over raw TCP sockets, letting you build client-server applications with features like:

- **Binary protocol** — binary serialization using bincode v2, not text-based like HTTP
- **Routing** — dispatch incoming requests to handler functions by route name
- **Middleware** — run code before/after handlers (logging, auth, rate limiting)
- **Connection pooling** — reuse TCP connections across multiple requests
- **Pub/sub broadcasting** — send messages to multiple subscribers in real-time
- **Compression** — automatic zstd compression for large payloads

Think of it as a **lightweight RPC framework** built on top of TCP. It does not use HTTP — it uses its own binary wire protocol for maximum performance.

### TCP Architecture

```
┌─────────┐         TCP          ┌──────────┐       dispatch        ┌─────────────┐
│         │ ───────────────────► │          │ ─────────────────────► │             │
│  Client │  Request (bincode)   │  Server  │   route: "insert"      │   Router    │
│         │ ◄─────────────────── │          │ ◄───────────────────── │             │
└─────────┘   Response (bincode) └──────────┘       Response         └──────┬──────┘
                                                                           │
                                          ┌────────────────────────────────┘
                                          │
                                          ▼
                                   ┌──────────────┐
                                   │  Middleware   │
                                   │  Chain       │
                                   │  ┌────────┐  │
                                   │  │ mw1    │──┼──► ┌─────────┐
                                   │  ├────────┤  │    │         │
                                   │  │ mw2    │──┼──► │ Handler │
                                   │  ├────────┤  │    │ fn(req) │
                                   │  │ mw3    │──┼──► │         │
                                   │  └────────┘  │    └─────────┘
                                   └──────────────┘
```

### Request-Response Flow

Step by step:

```
1. Client creates a Request
       Request::builder("ping")
           .data(b"hello")
           .build()

2. Request is serialized with bincode v2
       bincode::serde::encode_to_vec(&req)

3. Frame is written to TCP stream
       [4 bytes: length] [1 byte: flag] [bincode payload]

4. Server reads frame from TCP stream
       FrameReader::read_frame_auto()

5. Payload is decompressed (if zstd flag)
       zstd::decode_all()

6. Payload is deserialized into Request
       bincode::serde::decode_from_slice()

7. Router dispatches to handler by route name
       router.handle(req) → match route → call handler

8. Handler processes request, returns Response
       Response::ok(data).build()

9. Response is serialized, compressed, and sent back
       [4 bytes: length] [1 byte: flag] [bincode payload]

10. Client receives and deserializes Response
        client.request(req) → Response
```

### Frame Format (Wire Protocol)

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                        Length (LE u32)                         |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|     Flag      |                                               |
+-+-+-+-+-+-+-+-+                                               |
|                                                               |
|                      Payload (bincode v2)                     |
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+

Flag values:
  0x00 = Raw (no compression)
  0x01 = zstd compressed

Payload is bincode v2 serialized Request or Response struct.

Max frame size: configurable (default 64 MB)

Compression: payload > compress_threshold → zstd (flag 0x01)
             payload <= compress_threshold → raw  (flag 0x00)
```

### Middleware Chain

```
Request arrives
    │
    ▼
┌─────────────────────────────────────────────┐
│  middleware_scope (per-route)                │
│  ┌───────────────────────────────────────┐  │
│  │  global middleware                    │  │
│  │  ┌─────────────────────────────────┐  │  │
│  │  │  mw1 (logging)                  │  │  │
│  │  │  ┌───────────────────────────┐  │  │  │
│  │  │  │  mw2 (auth)               │  │  │  │
│  │  │  │  ┌─────────────────────┐  │  │  │  │
│  │  │  │  │  mw3 (timeout)      │  │  │  │  │
│  │  │  │  │  ┌───────────────┐  │  │  │  │  │
│  │  │  │  │  │  handler      │  │  │  │  │  │
│  │  │  │  │  └───────────────┘  │  │  │  │  │
│  │  │  │  └─────────────────────┘  │  │  │  │
│  │  │  └───────────────────────────┘  │  │  │
│  │  └─────────────────────────────────┘  │  │
│  └───────────────────────────────────────┘  │
└─────────────────────────────────────────────┘

Each middleware calls next(req) to continue the chain.
If a middleware does NOT call next, the chain stops.
```

### Connection Pool

```
┌─────────────────── ConnectionPool ───────────────────┐
│                                                       │
│   ┌──────────────┐    Semaphore (max 10)             │
│   │ idle: Vec<>  │    ┌──────────────────┐           │
│   │  [Client 1]  │    │ available: 8     │           │
│   │  [Client 2]  │    │ used: 2          │           │
│   └──────────────┘    └──────────────────┘           │
│                                                       │
│   pool.get() → try idle first → else acquire permit   │
│                → connect new → return PooledClient     │
│                                                       │
│   PooledClient drop → return to idle vec               │
│   PooledClient::take() → remove from pool permanently │
└───────────────────────────────────────────────────────┘

┌──────┐      ┌──────┐      ┌──────┐
│ App  │      │ App  │      │ App  │
│  A   │      │  B   │      │  C   │
└──┬───┘      └──┬───┘      └──┬───┘
   │              │              │
   ▼              ▼              ▼
┌──────┐      ┌──────┐      ┌──────┐
│Pool  │      │Pool  │      │Pool  │
│Client│      │Client│      │Client│  ← auto-returned on drop
└──┬───┘      └──┬───┘      └──┬───┘
   │              │              │
   └──────────────┼──────────────┘
                  ▼
          ┌──────────────┐
          │  Server      │
          │  127.0.0.1:  │
          │  7878        │
          └──────────────┘
```

### Broadcast (Pub/Sub)

```
┌──────────── Broadcast ─────────────┐
│                                     │
│  subscribers: Vec<Subscriber>       │
│                                     │
│  ┌───────────┐  ┌───────────┐      │
│  │ Sub 1     │  │ Sub 2     │      │
│  │ id: 1     │  │ id: 2     │      │
│  │ tx: ──────┼──┼──► rx 1   │      │
│  └───────────┘  │ tx: ──────┼──► rx 2 │
│                 └───────────┘      │
│                                     │
│  broadcast.send(b"hello")           │
│      │                              │
│      ├──── try_send ──► Sub 1 rx    │
│      └──── try_send ──► Sub 2 rx    │
│                                     │
│  Dead connection cleanup:           │
│  if try_send fails → remove sub     │
└─────────────────────────────────────┘
```

### Thread-Per-Core vs Work-Stealing

```
┌─────── Thread-Per-Core ────────────┐  ┌─────── Work-Stealing ───────────┐
│                                     │  │                                   │
│   ┌─────────┐  ┌─────────┐        │  │   ┌─────────────────────────┐    │
│   │ Thread 0 │  │ Thread 1 │        │  │   │      Single Runtime     │    │
│   │ Runtime  │  │ Runtime  │        │  │   │                         │    │
│   │          │  │          │        │  │   │  Task 1   Task 2        │    │
│   │ [Conn A] │  │ [Conn C] │        │  │   │     Task 3   Task 4     │    │
│   │ [Conn B] │  │ [Conn D] │        │  │   │  Task 5   Task 6        │    │
│   └─────────┘  └─────────┘        │  │   │     ┌───┐ ┌───┐ ┌───┐   │    │
│                                     │  │   │     │T0 │ │T1 │ │T2 │   │    │
│   - 0 synchronization              │  │   │     └───┘ └───┘ └───┘   │    │
│   - Each core isolated             │  │   │   (steal work from others)│    │
│   - Best for high throughput       │  │   └─────────────────────────┘    │
│   - Needs SO_REUSEPORT            │  │                                   │
│                                     │  │   - Uses mutex for task queues   │
│                                     │  │   - Good for variable loads      │
│                                     │  │   - Works on any OS              │
└─────────────────────────────────────┘  └───────────────────────────────────┘
```

---

## Step-by-Step Tutorial

### 1. Create New Project

```bash
cargo new my-tcp-app
cd my-tcp-app
```

### 2. Add Dependencies

Edit `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
extcp = { path = "path/to/library/extcp" }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 3. Create First Server (Minimal Ping/Pong)

Edit `src/main.rs`:

```rust
use extcp::{Router, TcpServer, Response};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    let server = TcpServer::new(router);
    println!("Server starting on 127.0.0.1:7878...");
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### 4. Run Server

```bash
cargo run
```

Output:

```
Server starting on 127.0.0.1:7878...
```

### 5. Create Client (Separate File)

Create `src/client.rs`:

```rust
use extcp::{TcpClient, Request};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = TcpClient::connect("127.0.0.1:7878").await?;
    println!("Connected to server");

    let res = client.request(Request::builder("ping").build()).await?;
    println!("status: {}, data: {:?}", res.status, res.data);

    client.disconnect().await;
    println!("Disconnected");

    Ok(())
}
```

### 6. Run Client

```bash
cargo run --bin client
```

Output:

```
Connected to server
status: 200, data: String("pong")
Disconnected
```

### 7. Add More Routes

```rust
use extcp::{Router, TcpServer, Response, Request};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    router.on("echo", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(serde_json::json!({"echo": data})).build()
    });

    router.on("create_user", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        let name = data.get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("unknown");

        Response::created(serde_json::json!({
            "user_id": 42,
            "name": name
        })).build()
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### 8. Add Middleware (Logging + Timeout)

```rust
use extcp::{Router, TcpServer, Response, logging_middleware, timeout_middleware};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Global middleware — runs on ALL routes
    router.middleware(logging_middleware());
    router.middleware(timeout_middleware(Duration::from_secs(5)));

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    router.on("echo", |req| async move {
        let data: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        Response::ok(serde_json::json!({"echo": data})).build()
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### 9. Add Shared State (DashMap + handler())

```rust
use std::sync::Arc;
use extcp::{Router, TcpServer, Response, Request, Handler, handler};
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
            Response::ok(serde_json::json!({"inserted": key})).build()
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
                None => Response::not_found("key").build(),
            }
        }
    })
}

fn dump_handler(store: Arc<Store>) -> Handler {
    handler(move |_: Request| {
        let store = store.clone();
        async move {
            let entries: serde_json::Map<String, serde_json::Value> = store
                .iter()
                .map(|e| (e.key().clone(), e.value().clone()))
                .collect();
            Response::ok(serde_json::json!({
                "count": entries.len(),
                "data": entries
            })).build()
        }
    })
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store::new());

    let mut router = Router::new();
    router.on("insert", insert_handler(store.clone()));
    router.on("get", get_handler(store.clone()));
    router.on("dump", dump_handler(store.clone()));

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

---

## Complete Examples

### 1. Server with Graceful Shutdown

```rust
use tokio::sync::watch;
use extcp::{TcpServer, ServerConfig, Router, Response};

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    router.on("ping", |_req| async {
        Response::ok(serde_json::json!("pong")).build()
    });

    let config = ServerConfig::extreme();
    let server = TcpServer::with_config(router, config);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // Run server in background task
    let server_handle = tokio::spawn({
        let server = server.clone();
        async move {
            server.run_with_graceful("0.0.0.0:7878", shutdown_rx).await.unwrap();
        }
    });

    println!("Server running. Press Ctrl+C to stop.");

    // Wait for Ctrl+C
    tokio::signal::ctrl_c().await.unwrap();
    println!("Shutting down...");

    shutdown_tx.send(true).unwrap();
    server_handle.await.unwrap();
    println!("Server stopped.");
}
```

### 2. Client with Reconnect Loop

```rust
use extcp::{TcpClient, ClientConfig, Request};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ClientConfig {
        connect_timeout: Duration::from_secs(3),
        request_timeout: Duration::from_secs(10),
        auto_reconnect: true,
        ..Default::default()
    };

    let mut client = TcpClient::connect_with_config("127.0.0.1:7878", config).await?;

    for i in 0..10 {
        let req = Request::builder("ping")
            .data(serde_json::json!({"seq": i}).to_string().into_bytes())
            .build();

        match client.request(req).await {
            Ok(res) => println!("[{i}] status={}, data={}", res.status, res.data),
            Err(e) => eprintln!("[{i}] error: {e}"),
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    client.disconnect().await;
    Ok(())
}
```

### 3. Connection Pool Usage

```rust
use extcp::{ConnectionPool, ClientConfig, Request};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ClientConfig {
        request_timeout: Duration::from_secs(5),
        ..Default::default()
    };

    let pool = ConnectionPool::new("127.0.0.1:7878", 5, config);

    // Simulate multiple concurrent requests
    let mut handles = vec![];

    for i in 0..20 {
        let pool = &pool;
        handles.push(tokio::spawn(async move {
            let mut client = pool.get().await.unwrap();
            let req = Request::builder("ping")
                .data(serde_json::json!({"id": i}).to_string().into_bytes())
                .build();
            let res = client.client().request(req).await.unwrap();
            println!("[{i}] status={}", res.status);
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!("idle: {}", pool.idle_count());
    Ok(())
}
```

### 4. Broadcast Chat

```rust
use extcp::{TcpServer, Router, Response, Request, Broadcast};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let broadcast = Arc::new(Broadcast::new());

    let mut router = Router::new();

    // Subscribe to broadcast
    {
        let bc = broadcast.clone();
        router.on("subscribe", move |_req: Request| {
            let bc = bc.clone();
            async move {
                let (id, _rx) = bc.subscribe();
                Response::ok(serde_json::json!({"subscriber_id": id})).build()
            }
        });
    }

    // Send message to all subscribers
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
                let id = data.get("id")
                    .and_then(|i| i.as_u64())
                    .unwrap_or(0);
                bc.unsubscribe(id);
                Response::ok(serde_json::json!({"unsubscribed": true})).build()
            }
        });
    }

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

### 5. Server with Scoped Middleware

```rust
use extcp::{Router, TcpServer, ServerConfig, Response, custom};
use std::sync::Arc;
use parking_lot::Mutex;

fn auth_check() -> extcp::MiddlewareFn {
    extcp::custom(|req, next| async move {
        match req.get_header("authorization") {
            Some(token) if token == "secret123" => next(req).await,
            _ => Response::unauthorized("invalid or missing token").build(),
        }
    })
}

fn rate_limiter(max: usize) -> extcp::MiddlewareFn {
    let counter = Arc::new(Mutex::new(0usize));
    extcp::custom(move |req, next| {
        let counter = counter.clone();
        async move {
            let mut c = counter.lock();
            *c += 1;
            if *c > max {
                return Response::error(429, "rate limit exceeded").build();
            }
            drop(c);
            next(req).await
        }
    })
}

#[tokio::main]
async fn main() {
    let mut router = Router::new();

    // Public routes — no auth
    router.on("health", |_req| async {
        Response::ok(serde_json::json!({"status": "ok"})).build()
    });

    // Protected routes — auth + rate limit
    router.middleware_scope(
        &["admin", "delete_user", "settings"],
        vec![auth_check(), rate_limiter(10)]
    );

    router.on("admin", |_req| async {
        Response::ok(serde_json::json!({"role": "admin"})).build()
    });

    router.on("delete_user", |_req| async {
        Response::ok(serde_json::json!({"deleted": true})).build()
    });

    let config = ServerConfig::extreme();
    let server = TcpServer::with_config(router, config);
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

    router.on("upload", |req: Request| async move {
        // Get metadata from data field
        let meta: serde_json::Value = serde_json::from_slice(&req.data)
            .unwrap_or(serde_json::Value::Null);
        let filename = meta.get("filename")
            .and_then(|f| f.as_str())
            .unwrap_or("unknown");

        // Get file bytes from files field
        if req.files.is_empty() {
            return Response::bad_request("no file attached").build();
        }

        let file_data = &req.files[0];
        let path = format!("uploads/{}", filename);

        // Create directory if needed
        let _ = fs::create_dir_all("uploads");

        // Save file
        match fs::write(&path, file_data) {
            Ok(()) => Response::ok(serde_json::json!({
                "saved": filename,
                "size": file_data.len()
            })).build(),
            Err(e) => Response::internal_error(&format!("save failed: {e}")).build(),
        }
    });

    let server = TcpServer::new(router);
    server.run("127.0.0.1:7878").await.unwrap();
}
```

---

## Complete API Reference

### TcpServer

```rust
pub struct TcpServer { /* private fields */ }

impl TcpServer {
    /// Create a new server with default ServerConfig.
    pub fn new(router: Router) -> Self;

    /// Create a new server with custom ServerConfig.
    pub fn with_config(router: Router, config: ServerConfig) -> Self;

    /// Run the server (blocking loop). Accepts connections until interrupted.
    pub async fn run(&self, addr: &str) -> ExtcpResult<()>;

    /// Run with graceful shutdown. Stops when shutdown_rx receives true.
    pub async fn run_with_graceful(
        &self,
        addr: &str,
        shutdown: watch::Receiver<bool>,
    ) -> ExtcpResult<()>;

    /// Run in thread-per-core mode. Each CPU core gets its own OS thread + tokio runtime.
    /// This method blocks the calling thread.
    pub fn run_thread_per_core(&self, addr: &str) -> ExtcpResult<()>;

    /// Run in thread-per-core mode with graceful shutdown.
    /// Returns a shutdown sender. Call sender.send(true) to stop.
    pub fn run_thread_per_core_with_shutdown(
        &self,
        addr: &str,
    ) -> ExtcpResult<watch::Sender<bool>>;

    /// Number of currently active connections.
    pub fn active_connections(&self) -> usize;

    /// Detailed info for each active connection.
    pub fn connection_list(&self) -> Vec<ConnectionInfo>;
}
```

### ServerConfig

```rust
pub struct ServerConfig {
    pub max_connections: Option<usize>,    // None = unlimited
    pub request_timeout: Option<Duration>, // None = no timeout
    pub max_frame_size: usize,             // default: 64 MB
    pub compress_threshold: usize,         // default: 1 KB
    pub tcp_nodelay: bool,                 // default: true
    pub max_pipeline: usize,              // default: 1
    pub on_connect: Option<OnEvent>,       // default: None
    pub on_disconnect: Option<OnEvent>,    // default: None
    pub thread_per_core: Option<usize>,    // default: None
    pub linux_tcp: LinuxTcpOptions,        // default: auto()
}

// OnEvent = Arc<dyn Fn(SocketAddr) + Send + Sync>

impl ServerConfig {
    /// Default: no connection limit, no timeout, 64MB frame, 1KB compress threshold,
    /// tcp_nodelay, sequential pipeline.
    pub fn default() -> Self;

    /// Extreme mode: no compression (usize::MAX), 128 pipeline, no timeout.
    pub fn extreme() -> Self;

    /// Thread-per-core with N cores. Default compress threshold, sequential pipeline.
    pub fn thread_per_core(num_cores: usize) -> Self;

    /// Extreme + thread-per-core. No compression, 128 pipeline.
    pub fn extreme_thread_per_core(num_cores: usize) -> Self;
}
```

### ConnectionInfo

```rust
pub struct ConnectionInfo {
    pub addr: SocketAddr,
    pub connected_at: Instant,
    pub requests_handled: u64,
}
```

### TcpClient

```rust
pub struct TcpClient { /* private fields */ }

impl TcpClient {
    /// Connect to server with default config.
    pub async fn connect(addr: &str) -> ExtcpResult<Self>;

    /// Connect to server with custom config.
    pub async fn connect_with_config(addr: &str, config: ClientConfig) -> ExtcpResult<Self>;

    /// Send request and receive response. Auto-reconnects on connection error.
    pub async fn request(&mut self, req: Request) -> ExtcpResult<Response>;

    /// Send request only (no receive).
    pub async fn send(&mut self, req: Request) -> ExtcpResult<()>;

    /// Receive response only (after send).
    pub async fn recv(&mut self) -> ExtcpResult<Response>;

    /// Check if client is currently connected.
    pub fn is_connected(&self) -> bool;

    /// Disconnect from server.
    pub async fn disconnect(&mut self);

    /// Server address.
    pub fn addr(&self) -> &str;
}
```

### ClientConfig

```rust
pub struct ClientConfig {
    pub connect_timeout: Duration,    // default: 5s
    pub request_timeout: Duration,    // default: 30s
    pub auto_reconnect: bool,         // default: true
    pub max_frame_size: usize,        // default: 64 MB
    pub compress_threshold: usize,    // default: 1 KB
    pub tcp_nodelay: bool,            // default: true
    pub linux_tcp: LinuxTcpOptions,   // default: auto()
}

impl ClientConfig {
    /// Default config.
    pub fn default() -> Self;

    /// Extreme mode: no compression (usize::MAX).
    pub fn extreme() -> Self;
}
```

### Request

```rust
pub struct Request {
    pub id: u64,                                // auto-generated unique ID
    pub route: Arc<str>,                        // route name
    pub data: Vec<u8>,                          // main payload
    pub headers: Vec<(Arc<str>, Arc<str>)>,     // header key-value pairs
    pub files: Vec<Vec<u8>>,                    // file attachments
}

impl Request {
    /// Start building a request for the given route.
    pub fn builder(route: &str) -> RequestBuilder;

    /// Add a header (chainable).
    pub fn header(mut self, key: &str, value: &str) -> Self;

    /// Get a header value by key.
    pub fn get_header(&self, key: &str) -> Option<&str>;
}

impl Default for Request { /* auto-generated ID */ }
```

### RequestBuilder

```rust
pub struct RequestBuilder { /* private fields */ }

impl RequestBuilder {
    /// Set the main data payload.
    pub fn data(mut self, data: impl Into<Vec<u8>>) -> Self;

    /// Add a header.
    pub fn header(mut self, key: &str, value: &str) -> Self;

    /// Add a file attachment.
    pub fn file(mut self, data: impl Into<Vec<u8>>) -> Self;

    /// Build the final Request.
    pub fn build(self) -> Request;
}
```

### Response

```rust
pub struct Response {
    pub status: u16,                                // HTTP-like status code
    pub id: u64,                                    // matching request ID
    pub data: JsonData,                             // response payload (JSON)
    pub headers: AHashMap<Arc<str>, Arc<str>>,      // response headers
}

impl Response {
    /// Status 200 OK.
    pub fn ok(data: serde_json::Value) -> ResponseBuilder;

    /// Status 201 Created.
    pub fn created(data: serde_json::Value) -> ResponseBuilder;

    /// Status 400 Bad Request.
    pub fn bad_request(msg: &str) -> ResponseBuilder;

    /// Status 401 Unauthorized.
    pub fn unauthorized(msg: &str) -> ResponseBuilder;

    /// Status 403 Forbidden.
    pub fn forbidden(msg: &str) -> ResponseBuilder;

    /// Status 404 Not Found.
    pub fn not_found(route: &str) -> ResponseBuilder;

    /// Status 500 Internal Server Error.
    pub fn internal_error(msg: &str) -> ResponseBuilder;

    /// Status 503 Service Unavailable.
    pub fn service_unavailable(msg: &str) -> ResponseBuilder;

    /// Status 200 OK (alias for ok).
    pub fn send(data: serde_json::Value) -> ResponseBuilder;

    /// Custom status code.
    pub fn error(status: u16, msg: &str) -> ResponseBuilder;

    /// Get a header value by key.
    pub fn get_header(&self, key: &str) -> Option<&str>;

    /// true if status is 200-299.
    pub fn is_ok(&self) -> bool;

    /// true if status >= 400.
    pub fn is_error(&self) -> bool;
}
```

### ResponseBuilder

```rust
pub struct ResponseBuilder { /* private fields */ }

impl ResponseBuilder {
    /// Override the status code.
    pub fn status(mut self, status: u16) -> Self;

    /// Set the response ID.
    pub fn id(mut self, id: u64) -> Self;

    /// Add a response header.
    pub fn header(mut self, key: &str, value: &str) -> Self;

    /// Build the final Response.
    pub fn build(self) -> Response;
}
```

### Router

```rust
pub struct Router { /* private fields */ }

impl Router {
    /// Create a new empty router.
    pub fn new() -> Self;

    /// Register a route handler. The handler is an async function that takes
    /// a Request and returns a Response.
    pub fn on<F, Fut>(&mut self, route: &str, handler: F) -> &mut Self
    where
        F: Fn(Request) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static;

    /// Add global middleware (applied to all routes).
    pub fn middleware(&mut self, mw: MiddlewareFn) -> &mut Self;

    /// Add middleware only for specific routes. Other routes are skipped.
    pub fn middleware_scope(&mut self, routes: &[&str], middlewares: Vec<MiddlewareFn>) -> &mut Self;

    /// Mount a sub-router with a prefix. Routes become "{prefix}/{route}".
    /// Global middleware from sub-router is merged into parent.
    pub fn mount(&mut self, prefix: &str, sub: &Router);

    /// Dispatch a request through middleware chain and return the response.
    pub fn handle(&self, req: Request) -> Pin<Box<dyn Future<Output = Response> + Send>>;

    /// Iterate over all registered route names.
    pub fn routes(&self) -> impl Iterator<Item = &str>;

    /// Number of registered routes.
    pub fn route_count(&self) -> usize;
}
```

### ConnectionPool

```rust
pub struct ConnectionPool { /* private fields */ }

impl ConnectionPool {
    /// Create a new connection pool.
    /// addr: server address (e.g. "127.0.0.1:7878")
    /// max_size: max concurrent connections (0 = unlimited)
    /// config: client configuration for each connection
    pub fn new(addr: &str, max_size: usize, config: ClientConfig) -> Self;

    /// Get a client from the pool. Returns a PooledClient that auto-returns
    /// to the pool on drop.
    pub async fn get(&self) -> ExtcpResult<PooledClient>;

    /// Number of idle (available) clients in the pool.
    pub fn idle_count(&self) -> usize;

    /// Total available permits (idle + not-yet-created).
    pub fn total_permits(&self) -> usize;
}
```

### PooledClient

```rust
pub struct PooledClient { /* private fields */ }

impl PooledClient {
    /// Access the underlying TcpClient.
    pub fn client(&mut self) -> &mut TcpClient;

    /// Take the TcpClient out of the pool permanently.
    /// The client will NOT be returned to the pool on drop.
    pub fn take(self) -> TcpClient;
}

impl Drop for PooledClient { /* auto-returns client to pool */ }
```

### Broadcast

```rust
pub struct Broadcast { /* private fields */ }

impl Broadcast {
    /// Create a new broadcast instance.
    pub fn new() -> Self;

    /// Subscribe to the broadcast. Returns (subscriber_id, receiver).
    /// Receiver is an mpsc::Receiver<Vec<u8>>.
    pub fn subscribe(&self) -> (u64, mpsc::Receiver<Vec<u8>>);

    /// Remove a subscriber by ID.
    pub fn unsubscribe(&self, id: u64);

    /// Send data to all subscribers. Dead connections are auto-cleaned.
    pub async fn send(&self, data: &[u8]);

    /// Send data to a specific subscriber. Returns false if not found or send failed.
    pub fn send_to(&self, id: u64, data: &[u8]) -> bool;

    /// Number of active subscribers.
    pub fn subscriber_count(&self) -> usize;
}
```

### Middleware

```rust
/// Middleware function type: takes a Request and a Next callback,
/// returns a boxed future that resolves to Response.
pub type MiddlewareFn = Arc<
    dyn Fn(Request, Next) -> Pin<Box<dyn Future<Output = Response> + Send + 'static>>
        + Send + Sync,
>;

/// Next callback type: forwards the request to the next middleware/handler.
pub type Next = Arc<
    dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send + 'static>>
        + Send + Sync,
>;
```

**Built-in middleware functions:**

```rust
/// Block all requests, return 403 Forbidden with the given message.
pub fn block(msg: &str) -> MiddlewareFn;

/// Synchronous middleware: takes Request, returns Response directly (no next).
pub fn simple(f: impl Fn(Request) -> Response + Send + Sync + 'static) -> MiddlewareFn;

/// Full async middleware with control over next(req) call.
pub fn custom<F, Fut>(f: F) -> MiddlewareFn
where
    F: Fn(Request, Next) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static;

/// Log route + data to stdout for every request.
pub fn logging_middleware() -> MiddlewareFn;

/// Check "authorization" header for specific routes.
/// Routes not in the list are passed through without auth check.
pub fn auth_middleware(allowed_routes: Vec<&str>) -> MiddlewareFn;

/// Timeout per request. Returns 500 Internal Server Error on timeout.
pub fn timeout_middleware(duration: Duration) -> MiddlewareFn;
```

### Handler

```rust
/// Boxed async handler function type.
pub type Handler = Box<
    dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send>>
        + Send + Sync,
>;

/// Create a boxed Handler from an async closure.
/// Useful when you need shared state (Arc) or dynamic dispatch.
pub fn handler<F, Fut>(f: F) -> Handler
where
    F: Fn(Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static;
```

### ExtcpError

```rust
pub enum ExtcpError {
    /// TCP/IO error (connection reset, broken pipe, etc.)
    Io(std::io::Error),

    /// Serialization failed (bincode encode error)
    Serialize(String),

    /// Deserialization failed (bincode decode error)
    Deserialize(String),

    /// zstd compression/decompression error
    Compression(String),

    /// Route not registered in router
    RouteNotFound(String),

    /// Request timed out (client or server)
    Timeout,

    /// Connection closed by peer
    ConnectionClosed,

    /// All pool connections are in use
    PoolExhausted,

    /// Frame exceeds maximum allowed size
    MaxFrameSizeExceeded { size: usize, max: usize },

    /// Custom error message
    Custom(String),
}

impl ExtcpError {
    /// Returns true if the error is connection-related
    /// (Io with connection-specific kind, Timeout, or ConnectionClosed).
    pub fn is_connection_error(&self) -> bool;
}

impl Display for ExtcpError { /* human-readable message */ }
impl std::error::Error for ExtcpError {}

// From implementations:
impl From<std::io::Error> for ExtcpError;
impl From<bincode::error::EncodeError> for ExtcpError;
impl From<bincode::error::DecodeError> for ExtcpError;
impl From<serde_json::Error> for ExtcpError;
impl From<String> for ExtcpError;
impl From<&str> for ExtcpError;

pub type ExtcpResult<T> = Result<T, ExtcpError>;
```

### status

57 HTTP-like status code constants:

```rust
// 1xx Informational
pub const CONTINUE: u16 = 100;
pub const SWITCHING_PROTOCOLS: u16 = 101;
pub const PROCESSING: u16 = 102;
pub const EARLY_HINTS: u16 = 103;

// 2xx Success
pub const OK: u16 = 200;
pub const CREATED: u16 = 201;
pub const ACCEPTED: u16 = 202;
pub const NON_AUTHORITATIVE_INFORMATION: u16 = 203;
pub const NO_CONTENT: u16 = 204;
pub const RESET_CONTENT: u16 = 205;
pub const PARTIAL_CONTENT: u16 = 206;
pub const MULTI_STATUS: u16 = 207;
pub const ALREADY_REPORTED: u16 = 208;
pub const IM_USED: u16 = 226;

// 3xx Redirection
pub const MULTIPLE_CHOICES: u16 = 300;
pub const MOVED_PERMANENTLY: u16 = 301;
pub const FOUND: u16 = 302;
pub const SEE_OTHER: u16 = 303;
pub const NOT_MODIFIED: u16 = 304;
pub const USE_PROXY: u16 = 305;
pub const TEMPORARY_REDIRECT: u16 = 307;
pub const PERMANENT_REDIRECT: u16 = 308;

// 4xx Client Error
pub const BAD_REQUEST: u16 = 400;
pub const UNAUTHORIZED: u16 = 401;
pub const PAYMENT_REQUIRED: u16 = 402;
pub const FORBIDDEN: u16 = 403;
pub const NOT_FOUND: u16 = 404;
pub const METHOD_NOT_ALLOWED: u16 = 405;
pub const NOT_ACCEPTABLE: u16 = 406;
pub const PROXY_AUTHENTICATION_REQUIRED: u16 = 407;
pub const REQUEST_TIMEOUT: u16 = 408;
pub const CONFLICT: u16 = 409;
pub const GONE: u16 = 410;
pub const LENGTH_REQUIRED: u16 = 411;
pub const PRECONDITION_FAILED: u16 = 412;
pub const PAYLOAD_TOO_LARGE: u16 = 413;
pub const URI_TOO_LONG: u16 = 414;
pub const UNSUPPORTED_MEDIA_TYPE: u16 = 415;
pub const RANGE_NOT_SATISFIABLE: u16 = 416;
pub const EXPECTATION_FAILED: u16 = 417;
pub const IM_A_TEAPOT: u16 = 418;
pub const MISDIRECTED_REQUEST: u16 = 421;
pub const UNPROCESSABLE_ENTITY: u16 = 422;
pub const LOCKED: u16 = 423;
pub const FAILED_DEPENDENCY: u16 = 424;
pub const TOO_EARLY: u16 = 425;
pub const UPGRADE_REQUIRED: u16 = 426;
pub const PRECONDITION_REQUIRED: u16 = 428;
pub const TOO_MANY_REQUESTS: u16 = 429;
pub const REQUEST_HEADER_FIELDS_TOO_LARGE: u16 = 431;
pub const UNAVAILABLE_FOR_LEGAL_REASONS: u16 = 451;

// 5xx Server Error
pub const INTERNAL_SERVER_ERROR: u16 = 500;
pub const NOT_IMPLEMENTED: u16 = 501;
pub const BAD_GATEWAY: u16 = 502;
pub const SERVICE_UNAVAILABLE: u16 = 503;
pub const GATEWAY_TIMEOUT: u16 = 504;
pub const HTTP_VERSION_NOT_SUPPORTED: u16 = 505;
pub const VARIANT_ALSO_NEGOTIATES: u16 = 506;
pub const INSUFFICIENT_STORAGE: u16 = 507;
pub const LOOP_DETECTED: u16 = 508;
pub const NOT_EXTENDED: u16 = 510;
pub const NETWORK_AUTHENTICATION_REQUIRED: u16 = 511;
```

---

## Common Patterns

### 1. Request-Response Pattern

The most basic pattern. Client sends a request, server processes and returns a response.

```rust
// Client
let mut client = TcpClient::connect("127.0.0.1:7878").await?;
let req = Request::builder("ping")
    .data(serde_json::json!({"key": "value"}).to_string().into_bytes())
    .header("auth", "token123")
    .build();
let res = client.request(req).await?;
assert!(res.is_ok());

// Server
router.on("ping", |req| async move {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);
    Response::ok(serde_json::json!({"echo": data})).build()
});
```

### 2. Shared State Pattern (DashMap)

Use `DashMap` + `handler()` for thread-safe shared state.

```rust
use std::sync::Arc;
use dashmap::DashMap;

type Store = DashMap<String, serde_json::Value>;
let store = Arc::new(Store::new());

// Clone Arc into each handler closure
router.on("insert", {
    let store = store.clone();
    handler(move |req: Request| {
        let store = store.clone();
        async move {
            let data: serde_json::Value = serde_json::from_slice(&req.data)
                .unwrap_or(serde_json::Value::Null);
            let key = data.get("key").and_then(|k| k.as_str()).unwrap_or("").to_string();
            let value = data.get("value").cloned().unwrap_or(serde_json::Value::Null);
            store.insert(key, value);
            Response::ok(serde_json::json!({"inserted": true})).build()
        }
    })
});
```

### 3. Middleware Composition Pattern

Combine multiple middleware for layered behavior.

```rust
use std::time::Duration;

// Logging + Auth + Timeout stack
router.middleware_scope(
    &["admin", "delete"],
    vec![
        logging_middleware(),                          // 1. Log the request
        auth_middleware(vec!["admin", "delete"]),       // 2. Check auth
        timeout_middleware(Duration::from_secs(10)),    // 3. Enforce timeout
    ]
);

// Order matters: logging wraps auth which wraps timeout which wraps handler
```

### 4. Dynamic Handler Pattern

Select handlers at runtime based on config or environment.

```rust
fn get_handler(mode: &str) -> Handler {
    match mode {
        "production" => handler(|_req: Request| async move {
            Response::ok(serde_json::json!({"mode": "prod"})).build()
        }),
        "debug" => handler(|req: Request| async move {
            Response::ok(serde_json::json!({
                "mode": "debug",
                "data": format!("{:?}", req.data)
            })).build()
        }),
        _ => handler(|_req: Request| async move {
            Response::error(400, "unknown mode").build()
        }),
    }
}

let mode = std::env::var("APP_MODE").unwrap_or("production".into());
router.on("status", get_handler(&mode));
```

### 5. Error Recovery Pattern

Handle errors gracefully with fallback responses.

```rust
router.on("fetch", |req: Request| async move {
    let data: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);
    let url = match data.get("url").and_then(|u| u.as_str()) {
        Some(u) => u,
        None => return Response::bad_request("missing 'url' field").build(),
    };

    // Simulate external call with error handling
    match fetch_url(url).await {
        Ok(body) => Response::ok(serde_json::json!({"body": body})).build(),
        Err(e) if e.is_timeout() => {
            Response::service_unavailable("upstream timeout").build()
        }
        Err(e) => Response::internal_error(&format!("fetch error: {e}")).build(),
    }
});
```

### 6. Rate Limiting Pattern

Limit requests per time window using middleware.

```rust
use std::sync::Arc;
use parking_lot::Mutex;
use std::time::Instant;

fn rate_limiter(max_requests: usize, window_secs: u64) -> MiddlewareFn {
    let timestamps = Arc::new(Mutex::new(Vec::<Instant>::new()));
    custom(move |req, next| {
        let timestamps = timestamps.clone();
        async move {
            let mut ts = timestamps.lock();
            let now = Instant::now();
            // Remove timestamps outside the window
            ts.retain(|t| now.duration_since(*t).as_secs() < window_secs);
            if ts.len() >= max_requests {
                return Response::error(429, "too many requests").build();
            }
            ts.push(now);
            drop(ts);
            next(req).await
        }
    })
}

// Apply to specific routes
router.middleware_scope(
    &["api_call", "search"],
    vec![rate_limiter(100, 60)] // 100 requests per 60 seconds
);
```

### 7. Authentication Pattern

JWT-like token validation via middleware.

```rust
fn jwt_auth(secret: &str) -> MiddlewareFn {
    let secret = secret.to_string();
    custom(move |req, next| {
        let secret = secret.clone();
        async move {
            let token = match req.get_header("authorization") {
                Some(t) => t.strip_prefix("Bearer ").unwrap_or(t),
                None => return Response::unauthorized("missing token").build(),
            };

            // Validate token (simplified)
            if token.len() < 10 || !token.starts_with("eyJ") {
                return Response::unauthorized("invalid token").build();
            }

            // Token valid, continue
            next(req).await
        }
    })
}

router.middleware(jwt_auth("my-secret-key"));
```

### 8. File Upload Pattern

Handle multi-file uploads with metadata.

```rust
router.on("upload_batch", |req: Request| async move {
    let meta: serde_json::Value = serde_json::from_slice(&req.data)
        .unwrap_or(serde_json::Value::Null);

    let directory = meta.get("directory")
        .and_then(|d| d.as_str())
        .unwrap_or("uploads");

    let _ = std::fs::create_dir_all(directory);

    let mut saved = vec![];
    let mut errors = vec![];

    for (i, file_data) in req.files.iter().enumerate() {
        let filename = format!("file_{}", i);
        let path = format!("{}/{}", directory, filename);
        match std::fs::write(&path, file_data) {
            Ok(()) => saved.push(filename),
            Err(e) => errors.push(format!("{}: {}", filename, e)),
        }
    }

    Response::ok(serde_json::json!({
        "saved": saved.len(),
        "errors": errors.len(),
        "details": errors
    })).build()
});
```

---

## Troubleshooting

### 1. Connection Refused

**Error:** `io: connection refused`

**Cause:** Server is not running or wrong address/port.

**Solution:**
- Verify server is running: `cargo run` (in server terminal)
- Check address and port match between client and server
- Ensure no firewall blocking the port
- Try `127.0.0.1:7878` instead of `localhost:7878`

### 2. Connection Reset

**Error:** `io: connection reset by peer`

**Cause:** Server closed the connection unexpectedly.

**Solution:**
- Server may have crashed — check server logs
- Increase `request_timeout` if handler takes too long
- Enable `auto_reconnect: true` on client config
- Check if server `max_connections` limit is reached

### 3. Request Timeout

**Error:** `timeout`

**Cause:** Request took longer than `request_timeout` duration.

**Solution:**
- Increase `request_timeout` in ClientConfig or ServerConfig
- Optimize handler performance
- Use `timeout_middleware` with longer duration
- Check if server is overloaded

### 4. Route Not Found

**Error:** `route 'xxx' not found`

**Cause:** Requested route is not registered in the router.

**Solution:**
- Check route name spelling (case-sensitive)
- Verify `router.on("route_name", handler)` is called before server starts
- Use `router.routes()` to list all registered routes
- Check if sub-router mounting prefix is correct

### 5. Pool Exhausted

**Error:** `connection pool exhausted`

**Cause:** All pool connections are in use and semaphore is depleted.

**Solution:**
- Increase pool `max_size` in `ConnectionPool::new()`
- Reduce `request_timeout` so connections return faster
- Ensure `PooledClient` is dropped properly (auto-returns to pool)
- Use `PooledClient::take()` only when you truly need an owned client

### 6. Frame Too Large

**Error:** `frame size X exceeds maximum Y`

**Cause:** Received a frame larger than `max_frame_size`.

**Solution:**
- Increase `max_frame_size` in ServerConfig or ClientConfig (default: 64 MB)
- Reduce payload size (compress data before sending)
- Check if `compress_threshold` is set correctly
- Split large uploads into smaller chunks

### 7. Serialization Error

**Error:** `serialize: ...` or `deserialize: ...`

**Cause:** bincode serialization/deserialization failed.

**Solution:**
- Ensure Request/Response structs derive `Serialize` and `Deserialize`
- Check that client and server use the same extcp version
- Verify data format matches expected schema
- Use `serde_json::from_slice()` for JSON data in `req.data`

### 8. Compression Error

**Error:** `compression: ...`

**Cause:** zstd compression or decompression failed.

**Solution:**
- Ensure `zstd` dependency version matches (0.13+)
- Set `compress_threshold: usize::MAX` to disable compression
- Check for corrupted data in transit
- Verify both client and server have compression enabled/disabled

### 9. Address Already in Use

**Error:** `io: address already in use`

**Cause:** Another process is using the same port.

**Solution:**
- Use a different port
- Kill the other process using the port
- Use `SO_REUSEADDR` (enabled by default in ServerConfig)
- For thread-per-core: ensure `SO_REUSEPORT` is supported (Linux/macOS)

### 10. Permission Denied

**Error:** `io: permission denied`

**Cause:** Insufficient permissions to bind to the port.

**Solution:**
- Use a port > 1024 (e.g., 7878 instead of 78)
- Run with appropriate privileges (not recommended for production)
- On Linux: `sudo setcap 'cap_net_bind_service=+ep' ./target/debug/my-server`

---

## Glossary

| Term | Definition |
|------|------------|
| **Async** | Non-blocking programming model. Code can do other work while waiting for I/O. |
| **Bincode** | Binary serialization format. Compact and fast, but not human-readable. |
| **Broadcast** | Pub/sub pattern where one message is sent to all subscribers. |
| **Connection Pool** | A pre-initialized set of reusable TCP connections to avoid repeated connect/disconnect overhead. |
| **CORS** | Cross-Origin Resource Sharing. Mechanism for controlled cross-domain access. |
| **DashMap** | A concurrent hash map for Rust, similar to `HashMap` but thread-safe. |
| **Drop** | Rust trait that runs cleanup code when a value goes out of scope. |
| **Extreme Mode** | extcp's high-performance configuration: no compression, max pipeline, TCP_NODELAY. |
| **Frame** | A unit of data on the wire: [length][flag][payload]. |
| **FrameReader** | Reads frames from a TCP stream, handles buffering and decompression. |
| **Global Middleware** | Middleware applied to every route in the router. |
| **Graceful Shutdown** | Stopping the server cleanly: finishing active connections before exit. |
| **Handler** | A function that processes a request and returns a response. |
| **Handler (boxed)** | `Box<dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response>>>>` — type-erased handler. |
| **Handler (plain)** | A plain `async fn(Request) -> Response` — zero-cost, inlinable. |
| **JSON** | JavaScript Object Notation. Human-readable data format. |
| **JSON Data** | extcp's `JsonData` wrapper for optimized JSON serialization over bincode. |
| **Le u32** | Little-endian 32-bit unsigned integer. Used for frame length. |
| **Middleware** | Code that runs before/after a handler. Can modify request, short-circuit, or modify response. |
| **Middleware Chain** | The ordered sequence of middleware that a request passes through. |
| **Mount** | Attaching a sub-router with a prefix. Routes become "{prefix}/{route}". |
| **Next** | Callback that forwards the request to the next middleware or handler in the chain. |
| **Pipeline** | Processing multiple requests concurrently on a single connection. |
| **PooledClient** | A wrapper around TcpClient that auto-returns to the pool on drop. |
| **RAII** | Resource Acquisition Is Initialization. Rust's ownership model ensures cleanup on drop. |
| **Request** | Data sent from client to server: route, data, headers, files. |
| **Request ID** | Unique u64 identifier for each request. Auto-generated. |
| **RequestBuilder** | Builder pattern for constructing Requests. |
| **Response** | Data sent from server to client: status, data (JSON), headers. |
| **ResponseBuilder** | Builder pattern for constructing Responses. |
| **Route** | A string name that maps to a handler function (e.g., "ping", "insert"). |
| **Router** | Maps route names to handlers and manages middleware chains. |
| **Scoped Middleware** | Middleware applied only to specific routes. |
| **Semaphore** | Synchronization primitive for limiting concurrent access (used in connection pool). |
| **Sub-Router** | A Router mounted inside another Router with a prefix. |
| **TCP** | Transmission Control Protocol. Reliable, ordered byte-stream protocol. |
| **TCP_NODELAY** | Socket option that disables Nagle's algorithm. Reduces latency. |
| **Thread-Per-Core** | Server mode where each CPU core gets its own OS thread + tokio runtime. |
| **Timeout** | Maximum duration allowed for a request to complete. |
| **tokio** | Rust's most popular async runtime. Provides event loop, networking, timers. |
| **Watch** | `tokio::sync::watch` — a broadcast channel for a single value (used for shutdown signal). |
| **Work-Stealing** | Runtime scheduling where idle threads steal tasks from busy threads. |
| **wrap** | Surrounding a value with additional functionality (e.g., `BufWriter` wraps a writer). |
| **zstd** | Zstandard compression algorithm. Fast compression and decompression. |

---

## FAQ

### 1. Is extcp an HTTP library?

No. extcp uses its own binary TCP protocol with bincode v2 serialization. It is not HTTP. If you need HTTP, use axum, actix-web, or warp.

### 2. Can extcp handle millions of connections?

Yes. With thread-per-core mode and SO_REUSEPORT, extcp can handle millions of concurrent connections. The connection pool uses semaphore-based concurrency control.

### 3. What is the difference between `handler()` and plain async fn?

`handler()` returns a boxed trait object (`Handler`) — heap allocated, type-erased, flexible. Plain async fn is zero-cost, inlinable, faster, but cannot be stored in vectors or returned from functions. Use `handler()` when you need shared state or dynamic dispatch.

### 4. How does auto-reconnect work?

When `auto_reconnect: true` (default), if a `client.request()` call fails with a connection error, the client automatically reconnects and retries the request once. If it fails again, the error is returned.

### 5. Can I use extcp with async-std instead of tokio?

No. extcp is built entirely on tokio. It uses `tokio::net::TcpListener`, `tokio::net::TcpStream`, `tokio::sync::watch`, `tokio::spawn`, and other tokio-specific APIs.

### 6. How does compression work?

If the payload size exceeds `compress_threshold` (default 1 KB), the payload is compressed with zstd before sending. The frame flag byte is set to `0x01`. The receiver decompresses automatically. Set `compress_threshold: usize::MAX` to disable compression entirely.

### 7. What is the maximum frame size?

Default is 64 MB (`64 * 1024 * 1024` bytes). Configurable via `max_frame_size` in both ServerConfig and ClientConfig. If a received frame exceeds this limit, `MaxFrameSizeExceeded` error is returned.

### 8. How do I send files with a request?

Use the `RequestBuilder::file()` method:

```rust
let req = Request::builder("upload")
    .data(b"metadata")
    .file(file_bytes_1)
    .file(file_bytes_2)
    .build();
```

Files are stored in `req.files: Vec<Vec<u8>>`. The data field can contain JSON metadata about the files.

### 9. Can middleware modify the request?

Yes. A middleware receives the `Request` by value. It can modify it before calling `next(req)`:

```rust
custom(|mut req, next| async move {
    req.headers.push((Arc::from("x-added"), Arc::from("by-middleware")));
    next(req).await
})
```

### 10. How does pipeline parallel work?

When `max_pipeline > 1`, the server reads multiple requests from a single connection concurrently. Each request is processed in a separate tokio task. Responses are reordered to match the original request order using a sequence counter.

### 11. Is extcp production-ready?

extcp provides production-quality features: graceful shutdown, connection pooling, middleware, compression, error handling, and thread-per-core mode. However, it is an internal library — use at your own risk in production.

### 12. Can I use extcp for real-time applications like chat?

Yes. The Broadcast module provides pub/sub messaging. Combine with TcpServer for a real-time chat server. The `subscribe()` method returns an `mpsc::Receiver<Vec<u8>>` that receives messages asynchronously.

---

## License

Internal use.
