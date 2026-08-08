use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct RingBufInner<T> {
    buffer: Vec<Option<T>>,
    head: usize,
    count: usize,
}

pub struct ElepRingBuf<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<RingBufInner<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<T> ElepRingBuf<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }
        Self {
            inner: Arc::new(RwLock::new(RingBufInner {
                buffer,
                head: 0,
                count: 0,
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

impl<T> ElepRingBuf<T, ElepRead> {
    pub fn readonly(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }
        Self {
            inner: Arc::new(RwLock::new(RingBufInner {
                buffer,
                head: 0,
                count: 0,
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T> ElepRingBuf<T, ElepReadWrite> {
    pub fn readwrite(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }
        Self {
            inner: Arc::new(RwLock::new(RingBufInner {
                buffer,
                head: 0,
                count: 0,
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Clone, R: ElepCanRead> ElepRingBuf<T, R> {
    pub fn get(&self, index: usize) -> Option<T> {
        self.security.stats.inc_read();
        let inner = self.inner.read();
        if index >= inner.count {
            return None;
        }
        let pos = (inner.head + index) % inner.buffer.len();
        inner.buffer[pos].clone()
    }

    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.inner.read().count
    }

    pub fn capacity(&self) -> usize {
        self.inner.read().buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_full(&self) -> bool {
        self.inner.read().count == self.inner.read().buffer.len()
    }

    pub fn to_vec(&self) -> Vec<T> {
        self.security.stats.inc_read();
        let inner = self.inner.read();
        let cap = inner.buffer.len();
        (0..inner.count)
            .map(|i| {
                let pos = (inner.head + i) % cap;
                inner.buffer[pos].clone().unwrap()
            })
            .collect()
    }

    pub fn is_locked(&self) -> bool {
        self.inner.try_read().is_none()
    }

    pub fn stats_reads(&self) -> usize {
        self.security.audit("stats_reads", "ringbuf");
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.audit("stats_writes", "ringbuf");
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.audit("stats_errors", "ringbuf");
        self.security.stats.get_errors()
    }
}

impl<T, R: ElepCanWrite> ElepRingBuf<T, R> {
    pub fn push(&self, item: T) {
        self.security.stats.inc_write();
        self.security.audit("push", "ringbuf");
        let mut inner = self.inner.write();
        let cap = inner.buffer.len();
        if cap == 0 {
            return;
        }
        let pos = if inner.count < cap {
            (inner.head + inner.count) % cap
        } else {
            let pos = inner.head;
            inner.head = (inner.head + 1) % cap;
            pos
        };
        inner.buffer[pos] = Some(item);
        if inner.count < cap {
            inner.count += 1;
        }
    }

    pub fn pop(&self) -> Option<T> {
        self.security.stats.inc_write();
        self.security.audit("pop", "ringbuf");
        let mut inner = self.inner.write();
        if inner.count == 0 {
            return None;
        }
        let h = inner.head;
        let cap = inner.buffer.len();
        let item = inner.buffer[h].take();
        inner.head = (h + 1) % cap;
        inner.count -= 1;
        item
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "ringbuf");
        let mut inner = self.inner.write();
        for slot in inner.buffer.iter_mut() {
            *slot = None;
        }
        inner.head = 0;
        inner.count = 0;
    }
}
