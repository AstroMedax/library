use std::marker::PhantomData;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct ThrottleInner {
    max_ops: u64,
    window: Duration,
    timestamps: Vec<Instant>,
}

pub struct ElepThrottle<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<ThrottleInner>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepThrottle {
    pub fn new(max_ops: u64, window: Duration) -> Self {
        Self {
            inner: Arc::new(RwLock::new(ThrottleInner {
                max_ops,
                window,
                timestamps: Vec::new(),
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

impl ElepThrottle<ElepRead> {
    pub fn readonly(max_ops: u64, window: Duration) -> Self {
        Self {
            inner: Arc::new(RwLock::new(ThrottleInner {
                max_ops,
                window,
                timestamps: Vec::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl ElepThrottle<ElepReadWrite> {
    pub fn readwrite(max_ops: u64, window: Duration) -> Self {
        Self {
            inner: Arc::new(RwLock::new(ThrottleInner {
                max_ops,
                window,
                timestamps: Vec::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<R: ElepCanRead> ElepThrottle<R> {
    pub fn allow(&self) -> bool {
        self.security.stats.inc_write();
        self.security.audit("allow", "throttle");
        let mut inner = self.inner.write();
        let now = Instant::now();
        let cutoff = now - inner.window;
        inner.timestamps.retain(|&t| t > cutoff);
        if inner.timestamps.len() < inner.max_ops as usize {
            inner.timestamps.push(now);
            true
        } else {
            false
        }
    }

    pub fn remaining(&self) -> u64 {
        self.security.stats.inc_read();
        self.security.audit("remaining", "throttle");
        let inner = self.inner.read();
        let now = Instant::now();
        let cutoff = now - inner.window;
        let active = inner.timestamps.iter().filter(|&&t| t > cutoff).count() as u64;
        inner.max_ops.saturating_sub(active)
    }

    pub fn reset_in(&self) -> Duration {
        self.security.stats.inc_read();
        self.security.audit("reset_in", "throttle");
        let inner = self.inner.read();
        let now = Instant::now();
        let cutoff = now - inner.window;
        let oldest = inner.timestamps.iter().filter(|&&t| t > cutoff).min();
        match oldest {
            Some(&t) => {
                let elapsed = now.duration_since(t);
                inner.window.saturating_sub(elapsed)
            }
            None => Duration::ZERO,
        }
    }
}

impl ElepThrottle<ElepAdmin> {
    pub fn set_limit(&self, max_ops: u64, window: Duration) {
        self.security.stats.inc_write();
        self.security.audit("set_limit", "throttle");
        let mut inner = self.inner.write();
        inner.max_ops = max_ops;
        inner.window = window;
    }
}
