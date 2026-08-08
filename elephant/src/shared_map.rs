use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepSecurityConfig, ElepError};

pub struct ElepMap<K, V, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<HashMap<K, V>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<K, V> ElepMap<K, V> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn with_items(items: HashMap<K, V>) -> Self {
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
}

impl<K, V> Default for ElepMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> ElepMap<K, V, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readonly_with_items(items: HashMap<K, V>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(items)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K, V> ElepMap<K, V, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readwrite_with_items(items: HashMap<K, V>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(items)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}


