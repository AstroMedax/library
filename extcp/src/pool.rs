#![allow(dead_code)]

use std::sync::Arc;

use tokio::sync::Semaphore;

use super::client::{ClientConfig, TcpClient};
use super::error::{ExtcpError, ExtcpResult};

pub struct ConnectionPool {
    addr: String,
    idle: Arc<parking_lot::Mutex<Vec<TcpClient>>>,
    semaphore: Arc<Semaphore>,
    config: ClientConfig,
}

pub struct PooledClient {
    client: Option<TcpClient>,
    idle: Arc<parking_lot::Mutex<Vec<TcpClient>>>,
}

impl ConnectionPool {
    pub fn new(addr: &str, max_size: usize, config: ClientConfig) -> Self {
        let sem_size = if max_size == 0 { usize::MAX } else { max_size };
        Self {
            addr: addr.to_string(),
            idle: Arc::new(parking_lot::Mutex::new(Vec::with_capacity(max_size))),
            semaphore: Arc::new(Semaphore::new(sem_size)),
            config,
        }
    }

    pub async fn get(&self) -> ExtcpResult<PooledClient> {
        {
            let mut idle = self.idle.lock();
            if let Some(client) = idle.pop() {
                return Ok(PooledClient {
                    client: Some(client),
                    idle: Arc::clone(&self.idle),
                });
            }
        }

        let _permit = Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .map_err(|_| ExtcpError::PoolExhausted)?;

        let client = TcpClient::connect_with_config(&self.addr, self.config.clone()).await?;

        Ok(PooledClient {
            client: Some(client),
            idle: Arc::clone(&self.idle),
        })
    }

    pub fn idle_count(&self) -> usize {
        self.idle.lock().len()
    }

    pub fn total_permits(&self) -> usize {
        self.semaphore.available_permits() + self.idle.lock().len()
    }
}

impl PooledClient {
    pub fn client(&mut self) -> &mut TcpClient {
        self.client.as_mut().expect("PooledClient: client already taken")
    }

    pub fn take(mut self) -> TcpClient {
        self.client.take().expect("PooledClient: client already taken")
    }
}

impl Drop for PooledClient {
    fn drop(&mut self) {
        if let Some(client) = self.client.take()
            && client.is_connected()
        {
            self.idle.lock().push(client);
        }
    }
}

#[cfg(test)]
#[path = "tests/pool_tests.rs"]
mod tests;
