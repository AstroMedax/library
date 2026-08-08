#![allow(dead_code)]

use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::net::TcpStream;
use tokio::time::Duration;

use super::error::{ExtcpError, ExtcpResult};
use super::protocol::{
    FrameReader, send_request_auto, Request, Response,
};
use super::server::LinuxTcpOptions;

#[derive(Clone)]
pub struct ClientConfig {
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
    pub auto_reconnect: bool,
    pub max_frame_size: usize,
    pub compress_threshold: usize,
    pub tcp_nodelay: bool,
    /// Linux-specific TCP socket optimizations (ignored on non-Linux platforms).
    pub linux_tcp: LinuxTcpOptions,
}

impl ClientConfig {
    pub fn extreme() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            request_timeout: Duration::from_secs(30),
            auto_reconnect: true,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: usize::MAX,
            tcp_nodelay: true,
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            request_timeout: Duration::from_secs(30),
            auto_reconnect: true,
            max_frame_size: 64 * 1024 * 1024,
            compress_threshold: 1024,
            tcp_nodelay: true,
            linux_tcp: LinuxTcpOptions::auto(),
        }
    }
}

pub struct TcpClient {
    addr: String,
    writer: Option<BufWriter<tokio::net::tcp::OwnedWriteHalf>>,
    reader: Option<FrameReader>,
    read_half: Option<tokio::net::tcp::OwnedReadHalf>,
    config: ClientConfig,
}

impl TcpClient {
    pub async fn connect(addr: &str) -> ExtcpResult<Self> {
        Self::connect_with_config(addr, ClientConfig::default()).await
    }

    pub async fn connect_with_config(addr: &str, config: ClientConfig) -> ExtcpResult<Self> {
        let stream = tokio::time::timeout(config.connect_timeout, TcpStream::connect(addr))
            .await
            .map_err(|_| ExtcpError::Timeout)??;
        let _ = stream.set_nodelay(config.tcp_nodelay);
        super::server::apply_connection_options(&stream, &config.linux_tcp);
        let (read_half, write_half) = stream.into_split();
        Ok(Self {
            addr: addr.to_string(),
            writer: Some(BufWriter::new(write_half)),
            reader: Some(FrameReader::new(config.max_frame_size)),
            read_half: Some(read_half),
            config,
        })
    }

    pub async fn request(&mut self, req: Request) -> ExtcpResult<Response> {
        let mut retried = false;
        loop {
            self.ensure_connected().await?;

            let send_result = tokio::time::timeout(
                self.config.request_timeout,
                self.send_inner(&req),
            )
            .await;

            match send_result {
                Err(_) => return Err(ExtcpError::Timeout),
                Ok(Err(e)) if e.is_connection_error() && self.config.auto_reconnect && !retried => {
                    self.reconnect().await?;
                    retried = true;
                    continue;
                }
                Ok(Err(e)) => return Err(e),
                Ok(Ok(())) => {}
            }

            let recv_result = tokio::time::timeout(
                self.config.request_timeout,
                self.recv_inner(),
            )
            .await;

            return match recv_result {
                Err(_) => Err(ExtcpError::Timeout),
                Ok(Err(e)) if e.is_connection_error() && self.config.auto_reconnect && !retried => {
                    self.reconnect().await?;
                    retried = true;
                    continue;
                }
                Ok(Err(e)) => Err(e),
                Ok(Ok(res)) => Ok(res),
            };
        }
    }

    pub async fn send(&mut self, req: Request) -> ExtcpResult<()> {
        self.ensure_connected().await?;
        self.send_inner(&req).await
    }

    pub async fn recv(&mut self) -> ExtcpResult<Response> {
        self.ensure_connected().await?;
        self.recv_inner().await
    }

    pub fn is_connected(&self) -> bool {
        self.writer.is_some() && self.reader.is_some()
    }

    pub async fn disconnect(&mut self) {
        self.writer = None;
        self.reader = None;
        self.read_half = None;
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    async fn send_inner(&mut self, req: &Request) -> ExtcpResult<()> {
        let writer = self.writer.as_mut().ok_or(ExtcpError::ConnectionClosed)?;
        send_request_auto(writer, req, self.config.compress_threshold).await?;
        writer.flush().await?;
        Ok(())
    }

    async fn recv_inner(&mut self) -> ExtcpResult<Response> {
        let reader = self.read_half.as_mut().ok_or(ExtcpError::ConnectionClosed)?;
        let fr = self.reader.as_mut().ok_or(ExtcpError::ConnectionClosed)?;
        fr.recv_response_auto(reader).await
    }

    async fn ensure_connected(&mut self) -> ExtcpResult<()> {
        if self.writer.is_none() || self.reader.is_none() {
            self.reconnect().await?;
        }
        Ok(())
    }

    async fn reconnect(&mut self) -> ExtcpResult<()> {
        self.writer = None;
        self.reader = None;
        self.read_half = None;
        let stream = tokio::time::timeout(
            self.config.connect_timeout,
            TcpStream::connect(&self.addr),
        )
        .await
        .map_err(|_| ExtcpError::Timeout)??;
        let _ = stream.set_nodelay(self.config.tcp_nodelay);
        super::server::apply_connection_options(&stream, &self.config.linux_tcp);
        let (read_half, write_half) = stream.into_split();
        self.read_half = Some(read_half);
        self.writer = Some(BufWriter::new(write_half));
        self.reader = Some(FrameReader::new(self.config.max_frame_size));
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/client_tests.rs"]
mod tests;
