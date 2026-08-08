use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct CounterInner {
    value: i64,
}

pub struct ElepCounter<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<CounterInner>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepCounter {
    pub fn new(val: i64) -> Self {
        Self {
            inner: Arc::new(RwLock::new(CounterInner { value: val })),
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

impl ElepCounter<ElepRead> {
    pub fn readonly(val: i64) -> Self {
        Self {
            inner: Arc::new(RwLock::new(CounterInner { value: val })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl ElepCounter<ElepReadWrite> {
    pub fn readwrite(val: i64) -> Self {
        Self {
            inner: Arc::new(RwLock::new(CounterInner { value: val })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<R: ElepCanRead> ElepCounter<R> {
    pub fn get(&self) -> i64 {
        self.security.stats.inc_read();
        self.security.audit("get", "counter");
        self.inner.read().value
    }
}

impl<R: ElepCanWrite> ElepCounter<R> {
    pub fn inc(&self, delta: i64) {
        self.security.stats.inc_write();
        self.security.audit("inc", "counter");
        self.inner.write().value += delta;
    }

    pub fn dec(&self, delta: i64) {
        self.security.stats.inc_write();
        self.security.audit("dec", "counter");
        self.inner.write().value -= delta;
    }
}

impl ElepCounter<ElepAdmin> {
    pub fn set(&self, val: i64) {
        self.security.stats.inc_write();
        self.security.audit("set", "counter");
        self.inner.write().value = val;
    }

    pub fn reset(&self) {
        self.security.stats.inc_write();
        self.security.audit("reset", "counter");
        self.inner.write().value = 0;
    }
}

impl Default for ElepCounter {
    fn default() -> Self {
        Self::new(0)
    }
}
