use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::mpsc;

static NEXT_SUB_ID: AtomicU64 = AtomicU64::new(1);

pub struct Broadcast {
    subscribers: parking_lot::RwLock<Vec<Subscriber>>,
}

struct Subscriber {
    id: u64,
    sender: mpsc::Sender<Vec<u8>>,
}

impl Broadcast {
    pub fn new() -> Self {
        Self {
            subscribers: parking_lot::RwLock::new(Vec::new()),
        }
    }

    pub fn subscribe(&self) -> (u64, mpsc::Receiver<Vec<u8>>) {
        let (tx, rx) = mpsc::channel(256);
        let id = NEXT_SUB_ID.fetch_add(1, Ordering::Relaxed);
        self.subscribers.write().push(Subscriber { id, sender: tx });
        (id, rx)
    }

    pub fn unsubscribe(&self, id: u64) {
        self.subscribers.write().retain(|s| s.id != id);
    }

    pub async fn send(&self, data: &[u8]) {
        let dead: Vec<u64> = {
            let subs = self.subscribers.read();
            let mut dead = Vec::new();
            for sub in subs.iter() {
                if sub.sender.try_send(data.to_vec()).is_err() {
                    dead.push(sub.id);
                }
            }
            dead
        };
        if !dead.is_empty() {
            self.subscribers.write().retain(|s| !dead.contains(&s.id));
        }
    }

    pub fn send_to(&self, id: u64, data: &[u8]) -> bool {
        if let Some(sub) = self.subscribers.read().iter().find(|s| s.id == id) {
            sub.sender.try_send(data.to_vec()).is_ok()
        } else {
            false
        }
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.read().len()
    }
}

impl Default for Broadcast {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "tests/broadcast_tests.rs"]
mod tests;
