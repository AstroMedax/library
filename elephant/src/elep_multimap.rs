use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub struct ElepMultiMap<K, V, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<HashMap<K, Vec<V>>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<K, V> ElepMultiMap<K, V> {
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

impl<K, V> Default for ElepMultiMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> ElepMultiMap<K, V, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K, V> ElepMultiMap<K, V, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<K: Clone + Eq + std::hash::Hash, V: Clone, R: ElepCanRead> ElepMultiMap<K, V, R> {
    pub fn get(&self, key: &K) -> Option<Vec<V>> {
        self.security.stats.inc_read();
        self.inner.read().get(key).cloned()
    }

    pub fn contains(&self, key: &K) -> bool {
        self.security.stats.inc_read();
        self.inner.read().contains_key(key)
    }

    pub fn contains_value(&self, key: &K, value: &V) -> bool
    where
        V: PartialEq,
    {
        self.security.stats.inc_read();
        self.inner.read().get(key).is_some_and(|v| v.contains(value))
    }

    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.inner.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn keys(&self) -> Vec<K> {
        self.security.stats.inc_read();
        self.inner.read().keys().cloned().collect()
    }

    pub fn is_locked(&self) -> bool {
        self.inner.try_read().is_none()
    }

    pub fn stats_reads(&self) -> usize {
        self.security.audit("stats_reads", "multimap");
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.audit("stats_writes", "multimap");
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.audit("stats_errors", "multimap");
        self.security.stats.get_errors()
    }
}

impl<K: Clone + Eq + std::hash::Hash + Send + Sync, V: Send + Sync, R: ElepCanWrite> ElepMultiMap<K, V, R> {
    pub fn insert(&self, key: K, value: V) {
        self.security.stats.inc_write();
        self.security.audit("insert", "multimap");
        self.inner.write().entry(key).or_default().push(value);
    }

    pub fn remove(&self, key: &K, value: &V) -> bool
    where
        V: PartialEq,
    {
        self.security.stats.inc_write();
        self.security.audit("remove", "multimap");
        let mut inner = self.inner.write();
        if let Some(values) = inner.get_mut(key)
            && let Some(pos) = values.iter().position(|v| v == value)
        {
            values.remove(pos);
            if values.is_empty() {
                inner.remove(key);
            }
            return true;
        }
        false
    }

    pub fn remove_all(&self, key: &K) -> bool {
        self.security.stats.inc_write();
        self.security.audit("remove_all", "multimap");
        self.inner.write().remove(key).is_some()
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "multimap");
        self.inner.write().clear();
    }
}
