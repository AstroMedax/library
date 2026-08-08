#![allow(dead_code)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use ahash::AHashMap;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

use super::error::{ExtcpError, ExtcpResult};
use super::protocol::{
    FrameReader, send_response_auto, Response,
};
use super::router::Router;

// ─── Linux TCP Socket Options ───────────────────────────────────────────────

/// Platform-specific TCP socket optimizations for Linux.
/// These options are only applied when compiling for Linux (`cfg(target_os = "linux")`).
/// On other platforms, these fields are ignored.
#[derive(Clone, Debug)]
pub struct LinuxTcpOptions {
    /// TCP_CORK: Coalesce small writes into larger segments. Mutually exclusive with TCP_NODELAY.
    /// Default: false (disabled, since tcp_nodelay=true is preferred for request/response)
    pub tcp_cork: bool,
    /// TCP_QUICKACK: Disable delayed ACKs for faster response. Re-apply after each recv.
    /// Default: false
    pub tcp_quickack: bool,
    /// SO_BUSY_POLL: Kernel-level busy polling in microseconds. Trades CPU for lower latency.
    /// None = disabled. Recommended: 50-100 μs for latency-critical workloads.
    /// Default: None
    pub so_busy_poll: Option<u32>,
    /// TCP_FASTOPEN: Save 1 RTT on connection by sending data with SYN.
    /// Default: false
    pub tcp_fastopen: bool,
    /// TCP_DEFER_ACCEPT: Server delays accept() until data arrives. Skips empty connections.
    /// Default: false
    pub tcp_defer_accept: bool,
}

impl LinuxTcpOptions {
    pub fn new() -> Self {
        Self {
            tcp_cork: false,
            tcp_quickack: false,
            so_busy_poll: None,
            tcp_fastopen: false,
            tcp_defer_accept: false,
        }
    }

    /// Auto-detect platform and apply optimal defaults.
    /// On Linux: enables TCP_QUICKACK + TCP_FASTOPEN (safe, no trade-offs).
    /// On Windows/macOS: returns all-off (no platform-specific options available).
    pub fn auto() -> Self {
        #[cfg(target_os = "linux")]
        {
            Self {
                tcp_cork: false,
                tcp_quickack: true,
                so_busy_poll: None,
                tcp_fastopen: true,
                tcp_defer_accept: false,
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            Self::new()
        }
    }

    /// Ultra-low-latency preset: busy_poll=50μs, quickack enabled
    pub fn ultra_low_latency() -> Self {
        Self {
            tcp_cork: false,
            tcp_quickack: true,
            so_busy_poll: Some(50),
            tcp_fastopen: true,
            tcp_defer_accept: false,
        }
    }

    /// High-throughput preset: cork enabled, fastopen, defer_accept
    pub fn high_throughput() -> Self {
        Self {
            tcp_cork: true,
            tcp_quickack: false,
            so_busy_poll: None,
            tcp_fastopen: true,
            tcp_defer_accept: true,
        }
    }
}

impl Default for LinuxTcpOptions {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! log_info {
    ($($arg:tt)*) => {
        println!("[extcp] {}", format!($($arg)*));
    };
}

type OnEvent = Arc<dyn Fn(SocketAddr) + Send + Sync>;

#[derive(Clone)]
pub struct ServerConfig {
    pub max_connections: Option<usize>,
    pub request_timeout: Option<std::time::Duration>,
    pub max_frame_size: usize,
    pub compress_threshold: usize,
    pub tcp_nodelay: bool,
    pub max_pipeline: usize,
    pub on_connect: Option<OnEvent>,
    pub on_disconnect: Option<OnEvent>,
    pub thread_per_core: Option<usize>,
    /// Linux-specific TCP socket optimizations (ignored on non-Linux platforms).
    pub linux_tcp: LinuxTcpOptions,
}

impl ServerConfig {
    pub fn extreme() -> Self {
        Self {
            max_connections: None,
            request_timeout: None,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: usize::MAX,
            tcp_nodelay: true,
            max_pipeline: 128,
            on_connect: None,
            on_disconnect: None,
            thread_per_core: None,
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }

    pub fn thread_per_core(num_cores: usize) -> Self {
        Self {
            max_connections: None,
            request_timeout: None,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: 1024,
            tcp_nodelay: true,
            max_pipeline: 1,
            on_connect: None,
            on_disconnect: None,
            thread_per_core: Some(num_cores),
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }

    pub fn extreme_thread_per_core(num_cores: usize) -> Self {
        Self {
            max_connections: None,
            request_timeout: None,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: usize::MAX,
            tcp_nodelay: true,
            max_pipeline: 128,
            on_connect: None,
            on_disconnect: None,
            thread_per_core: Some(num_cores),
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            max_connections: None,
            request_timeout: None,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: 1024,
            tcp_nodelay: true,
            max_pipeline: 1,
            on_connect: None,
            on_disconnect: None,
            thread_per_core: None,
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }
}

pub(crate) struct ConnectionSlot {
    addr: SocketAddr,
    connected_at: Instant,
    requests_handled: AtomicU64,
}

pub struct TcpServer {
    router: Arc<Router>,
    connections: Arc<parking_lot::RwLock<AHashMap<SocketAddr, ConnectionSlot>>>,
    config: ServerConfig,
}

#[derive(Clone, Debug)]
pub struct ConnectionInfo {
    pub addr: SocketAddr,
    pub connected_at: Instant,
    pub requests_handled: u64,
}

impl TcpServer {
    pub fn new(router: Router) -> Self {
        Self::with_config(router, ServerConfig::default())
    }

    pub fn with_config(router: Router, config: ServerConfig) -> Self {
        Self {
            router: Arc::new(router),
            connections: Arc::new(parking_lot::RwLock::new(AHashMap::new())),
            config,
        }
    }

    pub async fn run(&self, addr: &str) -> ExtcpResult<()> {
        let listener = TcpListener::bind(addr).await?;
        loop {
            let (stream, peer) = listener.accept().await?;
            if let Some(max) = self.config.max_connections {
                let count = self.connections.read().len();
                if count >= max {
                    drop(stream);
                    continue;
                }
            }
            let _ = stream.set_nodelay(self.config.tcp_nodelay);
            apply_connection_options(&stream, &self.config.linux_tcp);
            let router = Arc::clone(&self.router);
            let conns = Arc::clone(&self.connections);
            let config = self.config.clone();
            tokio::spawn(async move {
                let _ = handle_connection(stream, peer, router, conns, config).await;
            });
        }
    }

    pub async fn run_with_graceful(
        &self,
        addr: &str,
        mut shutdown: watch::Receiver<bool>,
    ) -> ExtcpResult<()> {
        let listener = TcpListener::bind(addr).await?;
        loop {
            tokio::select! {
                result = listener.accept() => {
                    let (stream, peer) = result?;
                    if let Some(max) = self.config.max_connections {
                        let count = self.connections.read().len();
                        if count >= max {
                            drop(stream);
                            continue;
                        }
                    }
                    let _ = stream.set_nodelay(self.config.tcp_nodelay);
                    apply_connection_options(&stream, &self.config.linux_tcp);
                    let router = Arc::clone(&self.router);
                    let conns = Arc::clone(&self.connections);
                    let config = self.config.clone();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, config).await;
                    });
                }
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn active_connections(&self) -> usize {
        self.connections.read().len()
    }

    pub fn connection_list(&self) -> Vec<ConnectionInfo> {
        self.connections.read().values().map(|s| ConnectionInfo {
            addr: s.addr,
            connected_at: s.connected_at,
            requests_handled: s.requests_handled.load(Ordering::Relaxed),
        }).collect()
    }

    /// Run in thread-per-core mode. Each core gets its own OS thread + single-threaded tokio runtime.
    /// Connections are distributed by the kernel via SO_REUSEPORT.
    pub fn run_thread_per_core(&self, addr: &str) -> ExtcpResult<()> {
        let num_cores = self.config.thread_per_core.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        });

        let std_addr: std::net::SocketAddr = addr.parse()
            .map_err(|e| ExtcpError::Custom(format!("invalid address: {e}")))?;
        let socket = create_reuseport_socket(&std_addr, &self.config.linux_tcp)?;

        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let mut handles = Vec::with_capacity(num_cores);

        for core_id in 0..num_cores {
            let socket = socket.try_clone().map_err(ExtcpError::Io)?;
            let router = Arc::clone(&self.router);
            let conns = Arc::clone(&self.connections);
            let config = self.config.clone();
            let mut shutdown_rx = shutdown_rx.clone();

            let handle = std::thread::Builder::new()
                .name(format!("extcp-core-{core_id}"))
                .spawn(move || {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .expect("failed to create tokio runtime");

                    rt.block_on(async move {
                        let std_listener: std::net::TcpListener = socket.into();
                        std_listener.set_nonblocking(true).expect("set_nonblocking");
                        let listener = TcpListener::from_std(std_listener)
                            .expect("TcpListener::from_std");

                        loop {
                            tokio::select! {
                                result = listener.accept() => {
                                    if let Ok((stream, peer)) = result {
                                        if let Some(max) = config.max_connections {
                                            let count = conns.read().len();
                                            if count >= max {
                                                drop(stream);
                                                continue;
                                            }
                                        }
                                        let _ = stream.set_nodelay(config.tcp_nodelay);
                                        apply_connection_options(&stream, &config.linux_tcp);
                                        let router = Arc::clone(&router);
                                        let conns = Arc::clone(&conns);
                                        let config = config.clone();
                                        tokio::task::spawn_local(async move {
                                            let _ = handle_connection(stream, peer, router, conns, config).await;
                                        });
                                    }
                                }
                                _ = shutdown_rx.changed() => {
                                    if *shutdown_rx.borrow() {
                                        break;
                                    }
                                }
                            }
                        }
                    });
                })
                .map_err(|e| ExtcpError::Custom(format!("failed to spawn thread: {e}")))?;

            handles.push(handle);
        }

        log_info!("thread-per-core server listening on {addr} ({num_cores} cores)");

        ctrlc_handler(shutdown_tx);

        for handle in handles {
            let _ = handle.join();
        }

        Ok(())
    }

    /// Run in thread-per-core mode with graceful shutdown. Returns shutdown sender.
    pub fn run_thread_per_core_with_shutdown(
        &self,
        addr: &str,
    ) -> ExtcpResult<watch::Sender<bool>> {
        let num_cores = self.config.thread_per_core.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        });

        let std_addr: std::net::SocketAddr = addr.parse()
            .map_err(|e| ExtcpError::Custom(format!("invalid address: {e}")))?;
        let socket = create_reuseport_socket(&std_addr, &self.config.linux_tcp)?;

        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let mut handles = Vec::with_capacity(num_cores);

        for core_id in 0..num_cores {
            let socket = socket.try_clone().map_err(ExtcpError::Io)?;
            let router = Arc::clone(&self.router);
            let conns = Arc::clone(&self.connections);
            let config = self.config.clone();
            let mut shutdown_rx = shutdown_rx.clone();

            let handle = std::thread::Builder::new()
                .name(format!("extcp-core-{core_id}"))
                .spawn(move || {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .expect("failed to create tokio runtime");

                    rt.block_on(async move {
                        let std_listener: std::net::TcpListener = socket.into();
                        std_listener.set_nonblocking(true).expect("set_nonblocking");
                        let listener = TcpListener::from_std(std_listener)
                            .expect("TcpListener::from_std");

                        loop {
                            tokio::select! {
                                result = listener.accept() => {
                                    if let Ok((stream, peer)) = result {
                                        if let Some(max) = config.max_connections {
                                            let count = conns.read().len();
                                            if count >= max {
                                                drop(stream);
                                                continue;
                                            }
                                        }
                                        let _ = stream.set_nodelay(config.tcp_nodelay);
                                        apply_connection_options(&stream, &config.linux_tcp);
                                        let router = Arc::clone(&router);
                                        let conns = Arc::clone(&conns);
                                        let config = config.clone();
                                        tokio::task::spawn_local(async move {
                                            let _ = handle_connection(stream, peer, router, conns, config).await;
                                        });
                                    }
                                }
                                _ = shutdown_rx.changed() => {
                                    if *shutdown_rx.borrow() {
                                        break;
                                    }
                                }
                            }
                        }
                    });
                })
                .map_err(|e| ExtcpError::Custom(format!("failed to spawn thread: {e}")))?;

            handles.push(handle);
        }

        log_info!("thread-per-core server listening on {addr} ({num_cores} cores)");

        std::thread::spawn(move || {
            let _ = ctrlc::set_handler(move || {});
        });

        Ok(shutdown_tx)
    }
}

pub(crate) async fn handle_connection(
    stream: TcpStream,
    peer: SocketAddr,
    router: Arc<Router>,
    connections: Arc<parking_lot::RwLock<AHashMap<SocketAddr, ConnectionSlot>>>,
    config: ServerConfig,
) -> ExtcpResult<()> {
    {
        connections.write().insert(peer, ConnectionSlot {
            addr: peer,
            connected_at: Instant::now(),
            requests_handled: AtomicU64::new(0),
        });
        if let Some(cb) = &config.on_connect {
            cb(peer);
        }
    }

    let result = connection_loop(stream, &router, &config).await;

    connections.write().remove(&peer);
    if let Some(cb) = &config.on_disconnect {
        cb(peer);
    }

    result
}

async fn connection_loop(
    stream: TcpStream,
    router: &Arc<Router>,
    config: &ServerConfig,
) -> ExtcpResult<()> {
    if config.max_pipeline <= 1 {
        return connection_loop_sequential(stream, router, config).await;
    }
    connection_loop_parallel(stream, router, config).await
}

async fn connection_loop_sequential(
    stream: TcpStream,
    router: &Arc<Router>,
    config: &ServerConfig,
) -> ExtcpResult<()> {
    let (reader, writer) = stream.into_split();
    let mut reader = tokio::io::BufReader::new(reader);
    let mut writer = BufWriter::new(writer);
    let mut fr = FrameReader::new(config.max_frame_size);

    loop {
        let req = match fr.recv_request_auto(&mut reader).await {
            Ok(req) => req,
            Err(ExtcpError::Io(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(ref e) if e.is_connection_error() => return Ok(()),
            Err(e) => return Err(e),
        };

        let request_id = req.id;

        let mut res = match config.request_timeout {
            Some(dur) => {
                let router = router.clone();
                match tokio::time::timeout(dur, async { router.handle(req).await }).await {
                    Ok(res) => res,
                    Err(_) => Response::internal_error("request timeout").build(),
                }
            }
            None => router.handle(req).await,
        };

        send_response_auto(&mut writer, &mut res, config.compress_threshold, request_id).await?;
        writer.flush().await?;
    }
}

async fn connection_loop_parallel(
    stream: TcpStream,
    router: &Arc<Router>,
    config: &ServerConfig,
) -> ExtcpResult<()> {
    let (reader, writer) = stream.into_split();
    let mut reader = tokio::io::BufReader::new(reader);
    let mut writer = BufWriter::new(writer);

    let (resp_tx, mut resp_rx) = mpsc::unbounded_channel::<(u64, u64, Response)>();

    let read_router = router.clone();
    let read_tx = resp_tx.clone();
    let read_timeout = config.request_timeout;
    let read_max_frame = config.max_frame_size;

    let mut read_task = tokio::spawn(async move {
        let mut fr = FrameReader::new(read_max_frame);
        let mut seq: u64 = 0;
        loop {
            let req = match fr.recv_request_auto(&mut reader).await {
                Ok(req) => req,
                Err(ExtcpError::Io(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(ref e) if e.is_connection_error() => break,
                Err(e) => return Err::<(), _>(e),
            };

            let s = seq;
            seq += 1;
            let request_id = req.id;
            let router = read_router.clone();
            let tx = read_tx.clone();

            match read_timeout {
                Some(dur) => {
                    tokio::spawn(async move {
                        let res = match tokio::time::timeout(dur, router.handle(req)).await {
                            Ok(res) => res,
                            Err(_) => Response::internal_error("request timeout").build(),
                        };
                        let _ = tx.send((s, request_id, res));
                    });
                }
                None => {
                    tokio::spawn(async move {
                        let res = router.handle(req).await;
                        let _ = tx.send((s, request_id, res));
                    });
                }
            }
        }
        Ok(())
    });

    let mut reorder_buf: AHashMap<u64, (u64, Response)> = AHashMap::new();
    let mut next_send: u64 = 0;

    let mut read_result: ExtcpResult<()> = Ok(());
    loop {
        tokio::select! {
            res = &mut read_task => {
                match res {
                    Ok(inner) => { read_result = inner; }
                    Err(join_err) => {
                        read_result = Err(ExtcpError::Custom(format!("read task join error: {join_err}")));
                    }
                }
                drop(resp_tx);
            }
            msg = resp_rx.recv() => {
                if let Some((seq, request_id, mut res)) = msg {
                    res.id = request_id;

                    if seq == next_send {
                        send_response_auto(&mut writer, &mut res, config.compress_threshold, request_id).await?;
                        next_send += 1;
                        // Drain any contiguous reordered responses in a batch.
                        while let Some((rid, mut r)) = reorder_buf.remove(&next_send) {
                            r.id = rid;
                            send_response_auto(&mut writer, &mut r, config.compress_threshold, rid).await?;
                            next_send += 1;
                        }
                        // Flush after sending (single response or batch of drained reorder responses).
                        writer.flush().await?;
                    } else {
                        reorder_buf.insert(seq, (request_id, res));
                    }
                } else {
                    break;
                }
                continue;
            }
        }

        while let Some((seq, request_id, mut res)) = resp_rx.recv().await {
            res.id = request_id;

            if seq == next_send {
                send_response_auto(&mut writer, &mut res, config.compress_threshold, request_id).await?;
                next_send += 1;
                while let Some((rid, mut r)) = reorder_buf.remove(&next_send) {
                    r.id = rid;
                    send_response_auto(&mut writer, &mut r, config.compress_threshold, rid).await?;
                    next_send += 1;
                }
                writer.flush().await?;
            } else {
                reorder_buf.insert(seq, (request_id, res));
            }
        }
        break;
    }

    // Drain remaining reorder buffer and flush.
    while let Some((rid, mut r)) = reorder_buf.remove(&next_send) {
        r.id = rid;
        let _ = send_response_auto(&mut writer, &mut r, config.compress_threshold, rid).await;
        next_send += 1;
    }
    let _ = writer.flush().await;

    read_result
}

// ─── Thread-per-core helpers ─────────────────────────────────────────────────

/// Create a TCP socket with SO_REUSEPORT enabled (Linux/macOS).
/// On Windows, falls back to standard socket (thread-per-core degrades to single-thread).
/// Also applies listener-level Linux socket options (TCP_FASTOPEN, TCP_DEFER_ACCEPT).
#[allow(unused_variables)]
fn create_reuseport_socket(
    addr: &std::net::SocketAddr,
    linux_tcp: &LinuxTcpOptions,
) -> ExtcpResult<socket2::Socket> {
    let domain = if addr.is_ipv4() {
        socket2::Domain::IPV4
    } else {
        socket2::Domain::IPV6
    };

    let socket = socket2::Socket::new(domain, socket2::Type::STREAM, Some(socket2::Protocol::TCP))
        .map_err(ExtcpError::Io)?;

    socket.set_reuse_address(true).map_err(ExtcpError::Io)?;

    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "ios"))]
    socket.set_reuse_port(true).map_err(ExtcpError::Io)?;

    // Apply listener-level Linux socket options (before bind/listen)
    #[cfg(target_os = "linux")]
    apply_listener_options(&socket, linux_tcp)?;

    socket.bind(&(*addr).into()).map_err(ExtcpError::Io)?;
    socket.listen(128).map_err(ExtcpError::Io)?;

    Ok(socket)
}

// ─── Linux socket option helpers ─────────────────────────────────────────────

/// Apply listener-level socket options (TCP_FASTOPEN, TCP_DEFER_ACCEPT).
/// Must be called before `listen()`.
#[cfg(target_os = "linux")]
fn apply_listener_options(
    socket: &socket2::Socket,
    opts: &LinuxTcpOptions,
) -> ExtcpResult<()> {
    use std::os::unix::io::AsRawFd;
    let fd = socket.as_raw_fd();

    if opts.tcp_fastopen {
        let queue_len: i32 = 5;
        unsafe {
            libc::setsockopt(
                fd, libc::IPPROTO_TCP, libc::TCP_FASTOPEN,
                &queue_len as *const i32 as *const libc::c_void,
                std::mem::size_of::<i32>() as libc::socklen_t,
            );
        }
    }

    if opts.tcp_defer_accept {
        let timeout: i32 = 1;
        unsafe {
            libc::setsockopt(
                fd, libc::IPPROTO_TCP, libc::TCP_DEFER_ACCEPT,
                &timeout as *const i32 as *const libc::c_void,
                std::mem::size_of::<i32>() as libc::socklen_t,
            );
        }
    }

    Ok(())
}

/// Apply per-connection socket options after accept().
/// TCP_CORK, TCP_QUICKACK, SO_BUSY_POLL.
#[cfg(target_os = "linux")]
pub(crate) fn apply_connection_options(stream: &TcpStream, opts: &LinuxTcpOptions) {
    use std::os::unix::io::AsRawFd;
    let fd = stream.as_raw_fd();

    if opts.tcp_cork {
        let enabled: i32 = 1;
        unsafe {
            libc::setsockopt(
                fd, libc::IPPROTO_TCP, libc::TCP_CORK,
                &enabled as *const i32 as *const libc::c_void,
                std::mem::size_of::<i32>() as libc::socklen_t,
            );
        }
    }

    if opts.tcp_quickack {
        let enabled: i32 = 1;
        unsafe {
            libc::setsockopt(
                fd, libc::IPPROTO_TCP, libc::TCP_QUICKACK,
                &enabled as *const i32 as *const libc::c_void,
                std::mem::size_of::<i32>() as libc::socklen_t,
            );
        }
    }

    if let Some(us) = opts.so_busy_poll {
        let timeout = us as i32;
        unsafe {
            libc::setsockopt(
                fd, libc::SOL_SOCKET, libc::SO_BUSY_POLL,
                &timeout as *const i32 as *const libc::c_void,
                std::mem::size_of::<i32>() as libc::socklen_t,
            );
        }
    }
}

/// No-op on non-Linux platforms.
#[cfg(not(target_os = "linux"))]
pub(crate) fn apply_connection_options(_stream: &TcpStream, _opts: &LinuxTcpOptions) {}

/// Re-apply TCP_QUICKACK after recv (Linux resets it periodically).
#[cfg(target_os = "linux")]
pub fn refresh_quickack(stream: &TcpStream, enabled: bool) {
    if !enabled {
        return;
    }
    use std::os::unix::io::AsRawFd;
    let fd = stream.as_raw_fd();
    let val: i32 = 1;
    unsafe {
        libc::setsockopt(
            fd, libc::IPPROTO_TCP, libc::TCP_QUICKACK,
            &val as *const i32 as *const libc::c_void,
            std::mem::size_of::<i32>() as libc::socklen_t,
        );
    }
}

#[cfg(not(target_os = "linux"))]
pub fn refresh_quickack(_stream: &TcpStream, _enabled: bool) {}

fn ctrlc_handler(shutdown_tx: watch::Sender<bool>) {
    let _ = ctrlc::set_handler(move || {
        let _ = shutdown_tx.send(true);
    });
}

#[cfg(test)]
#[path = "tests/server_tests.rs"]
mod tests;
