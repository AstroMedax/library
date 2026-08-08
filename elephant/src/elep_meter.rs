use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepCanRead, ElepCanWrite, ElepCanAdmin, ElepError, ElepSecurityConfig};

#[derive(Clone, Default)]
struct TimingData {
    count: u64,
    sum_ms: f64,
    min_ms: f64,
    max_ms: f64,
}

pub(crate) struct MeterInner {
    counters: HashMap<String, u64>,
    timings: HashMap<String, TimingData>,
}

pub struct ElepMeter<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<MeterInner>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepMeter {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(MeterInner {
                counters: HashMap::new(),
                timings: HashMap::new(),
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

impl ElepMeter<ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(MeterInner {
                counters: HashMap::new(),
                timings: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl ElepMeter<ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(MeterInner {
                counters: HashMap::new(),
                timings: HashMap::new(),
            })),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}

impl<R: ElepCanRead> ElepMeter<R> {
    pub fn get_count(&self, name: &str) -> Option<u64> {
        self.security.stats.inc_read();
        self.security.audit("get_count", "meter");
        self.inner.read().counters.get(name).copied()
    }

    pub fn get_avg_ms(&self, name: &str) -> Option<f64> {
        self.security.stats.inc_read();
        self.security.audit("get_avg_ms", "meter");
        let inner = self.inner.read();
        inner.timings.get(name).map(|t| t.sum_ms / t.count as f64)
    }

    pub fn get_min_ms(&self, name: &str) -> Option<f64> {
        self.security.stats.inc_read();
        self.security.audit("get_min_ms", "meter");
        let inner = self.inner.read();
        inner.timings.get(name).map(|t| t.min_ms)
    }

    pub fn get_max_ms(&self, name: &str) -> Option<f64> {
        self.security.stats.inc_read();
        self.security.audit("get_max_ms", "meter");
        let inner = self.inner.read();
        inner.timings.get(name).map(|t| t.max_ms)
    }

    pub fn all_names(&self) -> Vec<String> {
        self.security.stats.inc_read();
        self.security.audit("all_names", "meter");
        let inner = self.inner.read();
        let mut names: Vec<String> = inner.counters.keys().cloned().collect();
        for k in inner.timings.keys() {
            if !names.contains(k) {
                names.push(k.clone());
            }
        }
        names
    }
}

impl<R: ElepCanWrite> ElepMeter<R> {
    pub fn incr(&self, name: &str) {
        self.security.stats.inc_write();
        self.security.audit("incr", "meter");
        let mut inner = self.inner.write();
        *inner.counters.entry(name.to_string()).or_insert(0) += 1;
    }

    pub fn timing(&self, name: &str, duration: Duration) {
        self.security.stats.inc_write();
        self.security.audit("timing", "meter");
        let ms = duration.as_secs_f64() * 1000.0;
        let mut inner = self.inner.write();
        let entry = inner
            .timings
            .entry(name.to_string())
            .or_insert_with(|| TimingData {
                count: 0,
                sum_ms: 0.0,
                min_ms: ms,
                max_ms: ms,
            });
        entry.count += 1;
        entry.sum_ms += ms;
        entry.min_ms = entry.min_ms.min(ms);
        entry.max_ms = entry.max_ms.max(ms);
    }
}

impl ElepMeter<ElepAdmin> {
    pub fn reset(&self, name: &str) {
        self.security.stats.inc_write();
        self.security.audit("reset", "meter");
        let mut inner = self.inner.write();
        inner.counters.remove(name);
        inner.timings.remove(name);
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "meter");
        let mut inner = self.inner.write();
        inner.counters.clear();
        inner.timings.clear();
    }
}

impl Default for ElepMeter {
    fn default() -> Self {
        Self::new()
    }
}
