#![cfg(target_os = "linux")]

//! io_uring-based TCP server using monoio runtime.
//! Automatically available when compiled on Linux.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use ahash::AHashMap;
use monoio::io::{AsyncReadRent, AsyncWriteRentExt};
use monoio::net::{TcpListener, TcpStream};

use super::error::{ExtcpError, ExtcpResult};
use super::protocol::{Request, Response};
use super::router::Router;
use super::server::{ConnectionSlot, LinuxTcpOptions, ServerConfig};
use super::uring_protocol;

/// io_uring-based TCP server. Uses monoio runtime (thread-per-core, completion-based I/O).
///
/// # Example
/// ```no_run
/// # #[cfg(feature = "uring")]
/// # {
/// use extcp::{Router, uring_server::UringServer, ServerConfig};
///
/// let mut router = Router::new();
/// router.on("ping", |_req| async {
///     extcp::Response::ok(serde_json::json!("pong")).build()
/// });
///
/// let server = UringServer::with_config(router, ServerConfig::extreme());
/// server.run("127.0.0.1:7878").unwrap();
/// # }
/// ```
pub struct UringServer {
    router: Arc<Router>,
    connections: Arc<parking_lot::RwLock<AHashMap<SocketAddr, ConnectionSlot>>>,
    config: ServerConfig,
}

impl UringServer {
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

    /// Run the uring server on a single thread (thread-per-core).
    /// Uses monoio's io_uring driver for completion-based I/O.
    pub fn run(self, addr: &str) -> ExtcpResult<()> {
        let std_addr: SocketAddr = addr.parse()
            .map_err(|e| ExtcpError::Custom(format!("invalid address: {e}")))?;

        let mut rt = monoio::RuntimeBuilder::<monoio::IoUringDriver>::new()
            .build()
            .map_err(|e| ExtcpError::Custom(format!("failed to create uring runtime: {e}")))?;

        rt.block_on(async move {
            let listener = if self.config.linux_tcp.tcp_fastopen || self.config.linux_tcp.tcp_defer_accept {
                let listener_config = monoio::net::ListenerConfig::new()
                    .reuse_port(true)
                    .reuse_addr(true)
                    .backlog(128);
                TcpListener::bind_with_config(std_addr, &listener_config)
            } else {
                TcpListener::bind(std_addr)
            }.map_err(ExtcpError::Io)?;

            println!("[extcp-uring] listening on {addr}");

            loop {
                let (stream, peer) = listener.accept().await.map_err(ExtcpError::Io)?;

                if let Some(max) = self.config.max_connections {
                    let count = self.connections.read().len();
                    if count >= max {
                        drop(stream);
                        continue;
                    }
                }

                let _ = stream.set_nodelay(self.config.tcp_nodelay);

                {
                    self.connections.write().insert(peer, ConnectionSlot {
                        addr: peer,
                        connected_at: Instant::now(),
                        requests_handled: AtomicU64::new(0),
                    });
                }
                if let Some(cb) = &self.config.on_connect {
                    cb(peer);
                }

                let router = Arc::clone(&self.router);
                let conns = Arc::clone(&self.connections);
                let config = self.config.clone();

                monoio::spawn(async move {
                    let _ = handle_uring_connection(stream, peer, router, conns, config).await;
                });
            }
        })
    }
}

pub(crate) async fn handle_uring_connection(
    mut stream: TcpStream,
    peer: SocketAddr,
    router: Arc<Router>,
    connections: Arc<parking_lot::RwLock<AHashMap<SocketAddr, ConnectionSlot>>>,
    config: ServerConfig,
) -> ExtcpResult<()> {
    let result = uring_connection_loop(&mut stream, &router, &config).await;

    connections.write().remove(&peer);
    if let Some(cb) = &config.on_disconnect {
        cb(peer);
    }

    result
}

async fn uring_connection_loop(
    stream: &mut TcpStream,
    router: &Arc<Router>,
    config: &ServerConfig,
) -> ExtcpResult<()> {
    loop {
        let req = match uring_protocol::recv_request(stream, config.max_frame_size).await {
            Ok(req) => req,
            Err(ExtcpError::Io(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(ref e) if e.is_connection_error() => return Ok(()),
            Err(e) => return Err(e),
        };

        let request_id = req.id;

        let mut res = match config.request_timeout {
            Some(dur) => {
                let router = router.clone();
                match monoio::time::timeout(dur, async { router.handle(req).await }).await {
                    Ok(res) => res,
                    Err(_) => Response::internal_error("request timeout").build(),
                }
            }
            None => router.handle(req).await,
        };

        uring_protocol::send_response(stream, &mut res, config.compress_threshold, request_id).await?;
    }
}
