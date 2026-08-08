use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepSecurityConfig, ElepError};

pub struct ElepVec<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<Vec<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<T> ElepVec<T> {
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

    pub fn stats_reads(&self) -> usize {
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.stats.get_errors()
    }

    pub fn is_locked(&self) -> bool {
        self.inner.try_read().is_none()
    }
}

impl<T> Default for ElepVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ElepVec<T, ElepRead> {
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

impl<T> ElepVec<T, ElepReadWrite> {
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


