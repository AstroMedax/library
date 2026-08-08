use std::marker::PhantomData;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::security::{ElepAdmin, ElepRead, ElepReadWrite, ElepSecurityConfig, ElepError};

pub struct ElepValue<R = ElepAdmin> {
    pub(crate) inner: Arc<RwLock<serde_json::Value>>,
    pub(crate) security: Arc<ElepSecurityConfig>,
    pub(crate) _role: PhantomData<R>,
}

impl ElepValue {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(serde_json::Value::Null)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn from(val: serde_json::Value) -> Self {
        Self {
            inner: Arc::new(RwLock::new(val)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn null() -> Self {
        Self::new()
    }

    pub fn bool(b: bool) -> Self {
        Self::from(serde_json::Value::Bool(b))
    }

    pub fn number(n: f64) -> Self {
        Self::from(serde_json::json!(n))
    }

    pub fn string(s: &str) -> Self {
        Self::from(serde_json::Value::String(s.to_string()))
    }

    pub fn array(arr: Vec<serde_json::Value>) -> Self {
        Self::from(serde_json::Value::Array(arr))
    }

    pub fn object(obj: serde_json::Map<String, serde_json::Value>) -> Self {
        Self::from(serde_json::Value::Object(obj))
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

impl Default for ElepValue {
    fn default() -> Self {
        Self::new()
    }
}

impl ElepValue<ElepRead> {
    pub fn readonly() -> Self {
        Self {
            inner: Arc::new(RwLock::new(serde_json::Value::Null)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readonly_from(val: serde_json::Value) -> Self {
        Self {
            inner: Arc::new(RwLock::new(val)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }

    pub fn readonly_string(s: &str) -> Self {
        Self::readonly_from(serde_json::Value::String(s.to_string()))
    }
}

impl ElepValue<ElepReadWrite> {
    pub fn readwrite() -> Self {
        Self {
            inner: Arc::new(RwLock::new(serde_json::Value::Null)),
            security: Arc::new(ElepSecurityConfig::new()),
            _role: PhantomData,
        }
    }
}


