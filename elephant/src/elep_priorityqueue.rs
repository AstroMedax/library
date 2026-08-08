use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

pub struct ElepPriorityQueue<T, R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<Vec<T>>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl<T: Ord> ElepPriorityQueue<T> {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn with_items(items: Vec<T>) -> Self {
        let pq = Self::new();
        for item in items {
            pq.push(item);
        }
        pq
    }

    pub fn clone_ref(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            security: Arc::clone(&self.security),
            _role: PhantomData,
        }
    }
}

impl<T: Ord> Default for ElepPriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> ElepPriorityQueue<T, ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Ord> ElepPriorityQueue<T, ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<T: Ord + Clone, R: ElepCanRead> ElepPriorityQueue<T, R> {
    pub fn peek(&self) -> Option<T> {
        self.security.stats.inc_read();
        self.inner.read().first().cloned()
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
        self.security.audit("stats_reads", "priority_queue");
        self.security.stats.get_reads()
    }

    pub fn stats_writes(&self) -> usize {
        self.security.audit("stats_writes", "priority_queue");
        self.security.stats.get_writes()
    }

    pub fn stats_errors(&self) -> usize {
        self.security.audit("stats_errors", "priority_queue");
        self.security.stats.get_errors()
    }
}

impl<T: Ord, R: ElepCanWrite> ElepPriorityQueue<T, R> {
    pub fn push(&self, item: T) {
        self.security.stats.inc_write();
        self.security.audit("push", "priority_queue");
        let mut inner = self.inner.write();
        inner.push(item);
        let mut i = inner.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if inner[i] >= inner[parent] {
                break;
            }
            inner.swap(i, parent);
            i = parent;
        }
    }

    pub fn pop(&self) -> Option<T> {
        self.security.stats.inc_write();
        self.security.audit("pop", "priority_queue");
        let mut inner = self.inner.write();
        if inner.is_empty() {
            return None;
        }
        let len = inner.len();
        inner.swap(0, len - 1);
        let result = inner.pop();
        let mut i = 0;
        loop {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            let mut smallest = i;
            if left < inner.len() && inner[left] < inner[smallest] {
                smallest = left;
            }
            if right < inner.len() && inner[right] < inner[smallest] {
                smallest = right;
            }
            if smallest == i {
                break;
            }
            inner.swap(i, smallest);
            i = smallest;
        }
        result
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "priority_queue");
        self.inner.write().clear();
    }

    pub fn drain(&self) -> Vec<T> {
        self.security.stats.inc_write();
        self.security.audit("drain", "priority_queue");
        std::mem::take(&mut *self.inner.write())
    }
}
