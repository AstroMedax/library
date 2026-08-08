use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct LazyState<T> {
    data: Option<T>,
    initialized: bool,
}

pub struct ElepLazy<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<LazyState<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<T> ElepLazy<T> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(LazyState {
                data: None,
                initialized: false,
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

impl<T: Clone> ElepLazy<T, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(LazyState {
                data: None,
                initialized: false,
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Clone> ElepLazy<T, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(LazyState {
                data: None,
                initialized: false,
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Clone> ElepLazy<T, ElepAdmin> {
    pub fn init(&self, f: impl FnOnce() -> T) {
        self.security.stats.inc_write();
        self.security.audit("init", "lazy");
        let mut state = self.inner.write();
        state.data = Some(f());
        state.initialized = true;
    }

    pub fn reset(&self) {
        self.security.stats.inc_write();
        self.security.audit("reset", "lazy");
        let mut state = self.inner.write();
        state.data = None;
        state.initialized = false;
    }
}

impl<T: Clone, R: ElepCanRead> ElepLazy<T, R> {
    pub fn get(&self) -> Option<T> {
        self.security.stats.inc_read();
        self.security.audit("get", "lazy");
        self.inner.read().data.clone()
    }

    pub fn force_get(&self) -> T {
        self.security.stats.inc_read();
        self.security.audit("force_get", "lazy");
        self.inner.read().data.clone().expect("ElepLazy not initialized")
    }

    pub fn is_initialized(&self) -> bool {
        self.security.stats.inc_read();
        self.security.audit("is_initialized", "lazy");
        self.inner.read().initialized
    }
}

impl<T> Default for ElepLazy<T> {
    fn default() -> Self {
        Self::new()
    }
}
