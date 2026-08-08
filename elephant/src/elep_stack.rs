use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub struct ElepStack<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<Vec<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<T> ElepStack<T> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn with_items(items: Vec<T>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(items)),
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

impl<T> Default for ElepStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ElepStack<T, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readonly_with_items(items: Vec<T>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(items)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T> ElepStack<T, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readwrite_with_items(items: Vec<T>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(items)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T, R: ElepCanRead> ElepStack<T, R> {
    pub fn peek(&self) -> Option<T>
    where
        T: Clone,
    {
        self.security.stats.inc_read();
        self.inner.read().last().cloned()
    }

    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.inner.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_locked(&self) -> bool {
        self.inner.try_read().is_none()
    }

    pub fn stats_reads(&self) -> usize {
        self.security.audit("stats_reads", "stack");
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.audit("stats_writes", "stack");
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.audit("stats_errors", "stack");
        self.security.stats.get_errors()
    }
}

impl<T, R: ElepCanWrite> ElepStack<T, R> {
    pub fn push(&self, item: T) {
        self.security.stats.inc_write();
        self.security.audit("push", "stack");
        self.inner.write().push(item);
    }

    pub fn pop(&self) -> Option<T> {
        self.security.stats.inc_write();
        self.security.audit("pop", "stack");
        self.inner.write().pop()
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "stack");
        self.inner.write().clear();
    }

    pub fn drain(&self) -> Vec<T> {
        self.security.stats.inc_write();
        self.security.audit("drain", "stack");
        std::mem::take(&mut *self.inner.write())
    }
}
