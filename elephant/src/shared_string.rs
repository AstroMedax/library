use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepSecurityConfig, ElepError};

pub struct ElepString<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<String>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepString {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(String::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn from(s: &str) -> Self {
        Self {
            inner: Arc::new(RwLock::new(s.to_string())),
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
}

impl Default for ElepString {
    fn default() -> Self {
        Self::new()
    }
}

impl ElepString<ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(String::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readonly_from(s: &str) -> Self {
        Self {
            inner: Arc::new(RwLock::new(s.to_string())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl ElepString<ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(String::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readwrite_from(s: &str) -> Self {
        Self {
            inner: Arc::new(RwLock::new(s.to_string())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}


