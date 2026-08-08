use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub(crate) struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
}

pub struct ElepCache<K, V, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<HashMap<K, CacheEntry<V>>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<K, V> ElepCache<K, V> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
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

impl<K, V> ElepCache<K, V, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K, V> ElepCache<K, V, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K: Clone + Eq + std::hash::Hash, V: Clone, R: ElepCanRead> ElepCache<K, V, R> {
    pub fn get(&self, key: &K) -> Option<V> {
        self.security.stats.inc_read();
        self.security.audit("get", "cache");
        let map = self.inner.read();
        map.get(key)
            .filter(|e| e.expires_at > Instant::now())
            .map(|e| e.value.clone())
    }

    pub fn contains(&self, key: &K) -> bool {
        self.security.stats.inc_read();
        self.security.audit("contains", "cache");
        let map = self.inner.read();
        map.get(key)
            .filter(|e| e.expires_at > Instant::now())
            .is_some()
    }

    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("len", "cache");
        let map = self.inner.read();
        let now = Instant::now();
        map.values().filter(|e| e.expires_at > now).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn keys(&self) -> Vec<K> {
        self.security.stats.inc_read();
        self.security.audit("keys", "cache");
        let map = self.inner.read();
        let now = Instant::now();
        map.iter()
            .filter(|(_, e)| e.expires_at > now)
            .map(|(k, _)| k.clone())
            .collect()
    }
}

impl<K: Clone + Eq + std::hash::Hash + Send + Sync, V: Send + Sync, R: ElepCanWrite> ElepCache<K, V, R> {
    pub fn insert(&self, key: K, value: V, ttl: Duration) {
        self.security.stats.inc_write();
        self.security.audit("insert", "cache");
        self.inner.write().insert(
            key,
            CacheEntry {
                value,
                expires_at: Instant::now() + ttl,
            },
        );
    }

    pub fn remove(&self, key: &K) -> bool {
        self.security.stats.inc_write();
        self.security.audit("remove", "cache");
        self.inner.write().remove(key).is_some()
    }

    pub fn cleanup(&self) {
        self.security.stats.inc_write();
        self.security.audit("cleanup", "cache");
        let now = Instant::now();
        self.inner.write().retain(|_, e| e.expires_at > now);
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "cache");
        self.inner.write().clear();
    }
}

impl<K, V> Default for ElepCache<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
