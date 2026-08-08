use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

static NEXT_SUBSCRIBER_ID: AtomicUsize = AtomicUsize::new(1);

pub(crate) struct PubSubInner<T> {
    subscribers: HashMap<usize, Arc<RwLock<Vec<T>>>>,
}

pub struct ElepPubSub<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<PubSubInner<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

pub struct ElepSubscriber<T> {
    id: usize,
    buffer: Arc<RwLock<Vec<T>>>,
    inner: std::sync::Weak<RwLock<PubSubInner<T>>>,
}

impl<T> ElepSubscriber<T> {
    pub fn try_recv(&self) -> Option<T> {
        let mut buf = self.buffer.write();
        if buf.is_empty() {
            None
        } else {
            Some(buf.remove(0))
        }
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<T> {
        let deadline = Instant::now() + timeout;
        loop {
            if !self.buffer.read().is_empty() {
                let mut buf = self.buffer.write();
                if !buf.is_empty() {
                    return Some(buf.remove(0));
                }
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::park_timeout(Duration::from_millis(1));
        }
    }

    pub fn has_messages(&self) -> bool {
        !self.buffer.read().is_empty()
    }

    pub fn pending_count(&self) -> usize {
        self.buffer.read().len()
    }

    pub fn unsubscribe(&self) {
        if let Some(inner) = self.inner.upgrade() {
            inner.write().subscribers.remove(&self.id);
        }
    }
}

impl<T> Drop for ElepSubscriber<T> {
    fn drop(&mut self) {
        self.unsubscribe();
    }
}

impl<T> ElepPubSub<T> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(PubSubInner {
                subscribers: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn clone_ref(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            security: Arc::clone(&self.security),
            _role: PhantomData,
        }
    }
}

impl<T> ElepPubSub<T, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(PubSubInner {
                subscribers: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T> ElepPubSub<T, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(PubSubInner {
                subscribers: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Clone, R: ElepCanRead> ElepPubSub<T, R> {
    pub fn subscribe(&self) -> ElepSubscriber<T> {
        self.security.stats.inc_write();
        self.security.audit("subscribe", "pubsub");
        let id = NEXT_SUBSCRIBER_ID.fetch_add(1, Ordering::Relaxed);
        let buffer = Arc::new(RwLock::new(Vec::new()));
        let mut inner = self.inner.write();
        inner.subscribers.insert(id, Arc::clone(&buffer));
        ElepSubscriber {
            id,
            buffer,
            inner: Arc::downgrade(&self.inner),
        }
    }

    pub fn subscriber_count(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("subscriber_count", "pubsub");
        self.inner.read().subscribers.len()
    }
}

impl<T: Clone, R: ElepCanWrite> ElepPubSub<T, R> {
    pub fn publish(&self, msg: T) {
        self.security.stats.inc_write();
        self.security.audit("publish", "pubsub");
        let inner = self.inner.read();
        for subscriber in inner.subscribers.values() {
            subscriber.write().push(msg.clone());
        }
    }
}

impl<T: Clone> ElepPubSub<T, ElepAdmin> {
    pub fn clear_subscribers(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear_subscribers", "pubsub");
        self.inner.write().subscribers.clear();
    }
}

impl<T: Clone> Default for ElepPubSub<T> {
    fn default() -> Self {
        Self::new()
    }
}
