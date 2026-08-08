#![cfg(target_os = "linux")]

//! io_uring-based TCP client using monoio runtime.
//! Automatically available when compiled on Linux.

use monoio::io::{AsyncReadRent, AsyncWriteRentExt};
use monoio::net::TcpStream;
use tokio::time::Duration;

use super::error::{ExtcpError, ExtcpResult};
use super::protocol::{Request, Response};
use super::client::ClientConfig;
use super::uring_protocol;

/// io_uring-based TCP client. Uses monoio runtime for completion-based I/O.
///
/// Unlike the tokio-based `TcpClient`, this client is NOT `Send` or `Sync`.
/// It must be used within a monoio runtime context.
///
/// # Example
/// ```no_run
/// # #[cfg(feature = "uring")]
/// # {
/// use extcp::{Request, uring_client::UringClient};
///
/// let mut rt = monoio::RuntimeBuilder::<monoio::IoUringDriver>::new()
///     .build().unwrap();
/// rt.block_on(async {
///     let mut client = UringClient::connect("127.0.0.1:7878").await.unwrap();
///     let res = client.request(Request::builder("ping").build()).await.unwrap();
///     assert_eq!(res.status, 200);
/// });
/// # }
/// ```
pub struct UringClient {
    stream: Option<TcpStream>,
    config: ClientConfig,
    addr: String,
}

impl UringClient {
    pub async fn connect(addr: &str) -> ExtcpResult<Self> {
        Self::connect_with_config(addr, ClientConfig::default()).await
    }

    pub async fn connect_with_config(addr: &str, config: ClientConfig) -> ExtcpResult<Self> {
        let stream = tokio::time::timeout(
            config.connect_timeout,
            TcpStream::connect(addr),
        )
        .await
        .map_err(|_| ExtcpError::Timeout)?
        .map_err(ExtcpError::Io)?;

        let _ = stream.set_nodelay(config.tcp_nodelay);

        Ok(Self {
            stream: Some(stream),
            config,
            addr: addr.to_string(),
        })
    }

    pub async fn request(&mut self, req: Request) -> ExtcpResult<Response> {
        self.send(&req).await?;
        self.recv().await
    }

    pub async fn send(&mut self, req: &Request) -> ExtcpResult<()> {
        self.ensure_connected().await?;
        let stream = self.stream.as_mut().ok_or(ExtcpError::ConnectionClosed)?;

        let send_result = tokio::time::timeout(
            self.config.request_timeout,
            uring_protocol::send_request(stream, req, self.config.compress_threshold),
        ).await;

        match send_result {
            Err(_) => Err(ExtcpError::Timeout),
            Ok(Err(e)) if e.is_connection_error() && self.config.auto_reconnect => {
                self.reconnect().await?;
                let stream = self.stream.as_mut().ok_or(ExtcpError::ConnectionClosed)?;
                uring_protocol::send_request(stream, req, self.config.compress_threshold).await?;
                Ok(())
            }
            Ok(Err(e)) => Err(e),
            Ok(Ok(())) => Ok(()),
        }
    }

    pub async fn recv(&mut self) -> ExtcpResult<Response> {
        let stream = self.stream.as_mut().ok_or(ExtcpError::ConnectionClosed)?;

        let recv_result = tokio::time::timeout(
            self.config.request_timeout,
            uring_protocol::recv_response(stream, self.config.max_frame_size),
        ).await;

        match recv_result {
            Err(_) => Err(ExtcpError::Timeout),
            Ok(Err(e)) if e.is_connection_error() && self.config.auto_reconnect => {
                self.reconnect().await?;
                let stream = self.stream.as_mut().ok_or(ExtcpError::ConnectionClosed)?;
                uring_protocol::recv_response(stream, self.config.max_frame_size).await
            }
            Ok(Err(e)) => Err(e),
            Ok(Ok(res)) => Ok(res),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    pub async fn disconnect(&mut self) {
        self.stream = None;
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    async fn ensure_connected(&mut self) -> ExtcpResult<()> {
        if self.stream.is_none() {
            self.reconnect().await?;
        }
        Ok(())
    }

    async fn reconnect(&mut self) -> ExtcpResult<()> {
        self.stream = None;
        let stream = tokio::time::timeout(
            self.config.connect_timeout,
            TcpStream::connect(&self.addr),
        )
        .await
        .map_err(|_| ExtcpError::Timeout)?
        .map_err(ExtcpError::Io)?;

        let _ = stream.set_nodelay(self.config.tcp_nodelay);
        self.stream = Some(stream);
        Ok(())
    }
}
