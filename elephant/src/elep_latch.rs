use std::marker::PhantomData;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct LatchInner {
    count: usize,
}

pub struct ElepLatch<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<LatchInner>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepLatch {
    pub fn new(count: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(LatchInner { count })),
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

impl ElepLatch<ElepRead> {
    pub fn readonly(count: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(LatchInner { count })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl ElepLatch<ElepReadWrite> {
    pub fn readwrite(count: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(LatchInner { count })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<R: ElepCanRead> ElepLatch<R> {
    pub fn await_latch(&self, timeout: Duration) -> bool {
        self.security.stats.inc_read();
        self.security.audit("await_latch", "latch");
        let deadline = Instant::now() + timeout;
        loop {
            if self.inner.read().count == 0 {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::park_timeout(Duration::from_millis(1));
        }
    }

    pub fn count(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("count", "latch");
        self.inner.read().count
    }

    pub fn is_zero(&self) -> bool {
        self.security.stats.inc_read();
        self.security.audit("is_zero", "latch");
        self.inner.read().count == 0
    }
}

impl<R: ElepCanWrite> ElepLatch<R> {
    pub fn count_down(&self, n: usize) {
        self.security.stats.inc_write();
        self.security.audit("count_down", "latch");
        let mut inner = self.inner.write();
        inner.count = inner.count.saturating_sub(n);
    }
}

impl ElepLatch<ElepAdmin> {
    pub fn reset(&self, n: usize) {
        self.security.stats.inc_write();
        self.security.audit("reset", "latch");
        self.inner.write().count = n;
    }
}

impl Default for ElepLatch {
    fn default() -> Self {
        Self::new(0)
    }
}
