use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct BiMapInner<K, V> {
    left: HashMap<K, V>,
    right: HashMap<V, K>,
}

pub struct ElepBiMap<K, V, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<BiMapInner<K, V>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<K, V> ElepBiMap<K, V> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(BiMapInner {
                left: HashMap::new(),
                right: HashMap::new(),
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

impl<K, V> Default for ElepBiMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> ElepBiMap<K, V, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(BiMapInner {
                left: HashMap::new(),
                right: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K, V> ElepBiMap<K, V, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(BiMapInner {
                left: HashMap::new(),
                right: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K: Clone + Eq + std::hash::Hash, V: Clone + Eq + std::hash::Hash, R: ElepCanRead> ElepBiMap<K, V, R> {
    pub fn get_by_key(&self, key: &K) -> Option<V> {
        self.security.stats.inc_read();
        self.inner.read().left.get(key).cloned()
    }

    pub fn get_by_value(&self, value: &V) -> Option<K> {
        self.security.stats.inc_read();
        self.inner.read().right.get(value).cloned()
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.security.stats.inc_read();
        self.inner.read().left.contains_key(key)
    }

    pub fn contains_value(&self, value: &V) -> bool {
        self.security.stats.inc_read();
        self.inner.read().right.contains_key(value)
    }

    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.inner.read().left.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn keys(&self) -> Vec<K> {
        self.security.stats.inc_read();
        self.inner.read().left.keys().cloned().collect()
    }

    pub fn values(&self) -> Vec<V> {
        self.security.stats.inc_read();
        self.inner.read().right.keys().cloned().collect()
    }

    pub fn is_locked(&self) -> bool {
        self.inner.try_read().is_none()
    }

    pub fn stats_reads(&self) -> usize {
        self.security.audit("stats_reads", "bimap");
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.audit("stats_writes", "bimap");
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.audit("stats_errors", "bimap");
        self.security.stats.get_errors()
    }
}

impl<K: Clone + Eq + std::hash::Hash + Send + Sync, V: Clone + Eq + std::hash::Hash + Send + Sync, R: ElepCanWrite> ElepBiMap<K, V, R> {
    pub fn insert(&self, key: K, value: V) {
        self.security.stats.inc_write();
        self.security.audit("insert", "bimap");
        let mut inner = self.inner.write();
        if let Some(old_val) = inner.left.get(&key).cloned() {
            inner.right.remove(&old_val);
        }
        if let Some(old_key) = inner.right.get(&value).cloned() {
            inner.left.remove(&old_key);
        }
        inner.left.insert(key.clone(), value.clone());
        inner.right.insert(value, key);
    }

    pub fn remove_by_key(&self, key: &K) -> bool {
        self.security.stats.inc_write();
        self.security.audit("remove_by_key", "bimap");
        let mut inner = self.inner.write();
        if let Some(val) = inner.left.remove(key) {
            inner.right.remove(&val);
            true
        } else {
            false
        }
    }

    pub fn remove_by_value(&self, value: &V) -> bool {
        self.security.stats.inc_write();
        self.security.audit("remove_by_value", "bimap");
        let mut inner = self.inner.write();
        if let Some(key) = inner.right.remove(value) {
            inner.left.remove(&key);
            true
        } else {
            false
        }
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "bimap");
        let mut inner = self.inner.write();
        inner.left.clear();
        inner.right.clear();
    }
}
