#![allow(dead_code, unused_imports)]

pub mod error;
pub mod status;
pub mod protocol;
pub mod middleware;
pub mod router;
pub mod server;
pub mod client;
pub mod pool;
pub mod broadcast;
pub mod handler;

#[cfg(target_os = "linux")]
pub mod uring_protocol;
#[cfg(target_os = "linux")]
pub mod uring_server;
#[cfg(target_os = "linux")]
pub mod uring_client;

pub use error::{ExtcpError, ExtcpResult};
pub use protocol::{Request, Response, RequestBuilder, ResponseBuilder};
pub use middleware::{MiddlewareFn, Next, block, simple, custom, logging_middleware, auth_middleware, timeout_middleware};
pub use router::Router;
pub use handler::{Handler, handler};
pub use client::{TcpClient, ClientConfig};
pub use pool::{ConnectionPool, PooledClient};
pub use server::{TcpServer, ServerConfig, ConnectionInfo, LinuxTcpOptions};
pub use broadcast::Broadcast;

#[cfg(target_os = "linux")]
pub use uring_server::UringServer;
#[cfg(target_os = "linux")]
pub use uring_client::UringClient;

#[cfg(test)]
#[cfg(target_os = "linux")]
#[path = "tests/uring_tests.rs"]
mod uring_tests;
