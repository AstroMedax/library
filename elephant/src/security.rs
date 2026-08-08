use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use parking_lot::RwLock;

// ─── Timeout Helper ──────────────────────────────────────────────────────────
// Blocking lock + thread::park_timeout. Tidak spin, tidak boros CPU.

macro_rules! with_timeout {
    ($timeout:expr, $op:expr) => {{
        let done = Arc::new(AtomicBool::new(false));
        let done_clone = done.clone();
        let mut result = None;

        thread::scope(|s| {
            s.spawn(|| {
                result = Some($op);
                done_clone.store(true, Ordering::Release);
                thread::current().unpark();
            });

            let deadline = Instant::now() + $timeout;
            loop {
                if done.load(Ordering::Acquire) {
                    break;
                }
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                thread::park_timeout(remaining);
            }
        });

        match result {
            Some(val) => Ok(val),
            None => Err(ElepError::LockTimeout),
        }
    }};
}

// ─── Typestate Markers ───────────────────────────────────────────────────────
// Compile-time access control. Method yang tidak diizinkan oleh role tidak
// akan compile — bukan panic di runtime.

pub struct ElepRead;
pub struct ElepReadWrite;
pub struct ElepAdmin;

// ─── Access Traits ───────────────────────────────────────────────────────────
// Trait kosong sebagai batas generik. Implementasi di marker types menentukan
// method mana yang bisa diakses.

pub trait ElepCanRead {}
pub trait ElepCanWrite {}
pub trait ElepCanAdmin {}

impl ElepCanRead for ElepRead {}
impl ElepCanRead for ElepReadWrite {}
impl ElepCanRead for ElepAdmin {}

impl ElepCanWrite for ElepReadWrite {}
impl ElepCanWrite for ElepAdmin {}

impl ElepCanAdmin for ElepAdmin {}

// ─── AccessRole (runtime fallback) ───────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ElepRole {
    Read,
    ReadWrite,
    #[default]
    Admin,
}

impl ElepRole {
    pub fn can_read(&self) -> bool {
        matches!(self, Self::Read | Self::ReadWrite | Self::Admin)
    }

    pub fn can_write(&self) -> bool {
        matches!(self, Self::ReadWrite | Self::Admin)
    }

    pub fn can_admin(&self) -> bool {
        matches!(self, Self::Admin)
    }

    pub fn level(&self) -> u8 {
        match self {
            Self::Read => 0,
            Self::ReadWrite => 1,
            Self::Admin => 2,
        }
    }
}

impl fmt::Display for ElepRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read => write!(f, "READ"),
            Self::ReadWrite => write!(f, "READ_WRITE"),
            Self::Admin => write!(f, "ADMIN"),
        }
    }
}

// ─── Error Types ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "Error harus dihandle — gunakan match, ?, atau unwrap()"]
pub enum ElepError {
    AccessDenied {
        required: ElepRole,
        actual: ElepRole,
    },
    LockTimeout,
    PoisonedLock,
}

impl fmt::Display for ElepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessDenied { required, actual } => {
                write!(
                    f,
                    "Access denied: requires {} role, but caller has {}",
                    required, actual
                )
            }
            Self::LockTimeout => write!(f, "Lock timeout: could not acquire lock within deadline"),
            Self::PoisonedLock => write!(f, "Poisoned lock: a thread panicked while holding the lock"),
        }
    }
}

impl std::error::Error for ElepError {}

// ─── Audit Entry ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ElepAuditEntry {
    pub timestamp: SystemTime,
    pub thread_id: u64,
    pub operation: String,
    pub target: String,
}

impl ElepAuditEntry {
    pub fn new(operation: &str, target: &str) -> Self {
        Self {
            timestamp: SystemTime::now(),
            thread_id: {
                let id = std::thread::current().id();
                let s = format!("{:?}", id);
                s.chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .unwrap_or(0)
            },
            operation: operation.to_string(),
            target: target.to_string(),
        }
    }
}

impl fmt::Display for ElepAuditEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?}] thread={} {} {}",
            self.timestamp, self.thread_id, self.operation, self.target
        )
    }
}

// ─── Audit Log ───────────────────────────────────────────────────────────────

pub struct ElepAuditLog {
    entries: RwLock<Vec<ElepAuditEntry>>,
    max_entries: usize,
}

impl ElepAuditLog {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: RwLock::new(Vec::with_capacity(max_entries.min(1024))),
            max_entries,
        }
    }

    pub fn record(&self, operation: &str, target: &str) {
        let entry = ElepAuditEntry::new(operation, target);
        let mut entries = self.entries.write();
        if entries.len() >= self.max_entries {
            entries.remove(0);
        }
        entries.push(entry);
    }

    pub fn entries(&self) -> Vec<ElepAuditEntry> {
        let entries = self.entries.read();
        entries.clone()
    }

    pub fn len(&self) -> usize {
        let entries = self.entries.read();
        entries.len()
    }

    pub fn is_empty(&self) -> bool {
        let entries = self.entries.read();
        entries.is_empty()
    }

    pub fn clear(&self) {
        let mut entries = self.entries.write();
        entries.clear();
    }

    pub fn last(&self) -> Option<ElepAuditEntry> {
        let entries = self.entries.read();
        entries.last().cloned()
    }
}

impl Default for ElepAuditLog {
    fn default() -> Self {
        Self::new(10_000)
    }
}

// ─── Stats ───────────────────────────────────────────────────────────────────

pub struct ElepStats {
    pub reads: AtomicUsize,
    pub writes: AtomicUsize,
    pub errors: AtomicUsize,
}

impl ElepStats {
    pub fn new() -> Self {
        Self {
            reads: AtomicUsize::new(0),
            writes: AtomicUsize::new(0),
            errors: AtomicUsize::new(0),
        }
    }

    pub fn inc_read(&self) {
        self.reads.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_write(&self) {
        self.writes.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_error(&self) {
        self.errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_reads(&self) -> usize {
        self.reads.load(Ordering::Relaxed)
    }

    pub fn get_writes(&self) -> usize {
        self.writes.load(Ordering::Relaxed)
    }

    pub fn get_errors(&self) -> usize {
        self.errors.load(Ordering::Relaxed)
    }
}

impl Default for ElepStats {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Security Config ─────────────────────────────────────────────────────────

pub struct ElepSecurityConfig {
    pub role: ElepRole,
    pub audit: Option<Arc<ElepAuditLog>>,
    pub timeout: Duration,
    pub stats: Arc<ElepStats>,
}

impl ElepSecurityConfig {
    pub fn new() -> Self {
        Self {
            role: ElepRole::Admin,
            audit: None,
            timeout: Duration::from_secs(5),
            stats: Arc::new(ElepStats::new()),
        }
    }

    pub fn with_role(mut self, role: ElepRole) -> Self {
        self.role = role;
        self
    }

    pub fn with_audit(mut self, max_entries: usize) -> Self {
        self.audit = Some(Arc::new(ElepAuditLog::new(max_entries)));
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn build(self) -> Self {
        self
    }

    pub fn check_read(&self) -> Result<(), ElepError> {
        if !self.role.can_read() {
            self.stats.inc_error();
            return Err(ElepError::AccessDenied {
                required: ElepRole::Read,
                actual: self.role,
            });
        }
        Ok(())
    }

    pub fn check_write(&self) -> Result<(), ElepError> {
        if !self.role.can_write() {
            self.stats.inc_error();
            return Err(ElepError::AccessDenied {
                required: ElepRole::ReadWrite,
                actual: self.role,
            });
        }
        Ok(())
    }

    pub fn check_admin(&self) -> Result<(), ElepError> {
        if !self.role.can_admin() {
            self.stats.inc_error();
            return Err(ElepError::AccessDenied {
                required: ElepRole::Admin,
                actual: self.role,
            });
        }
        Ok(())
    }

    pub fn audit(&self, operation: &str, target: &str) {
        if let Some(log) = &self.audit {
            log.record(operation, target);
        }
    }
}

impl Default for ElepSecurityConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ─── SharedVec Typestate ─────────────────────────────────────────────────────
// Compile-time access control untuk SharedVec<T, R>.

use crate::shared_vec::ElepVec;

// Only ElepAdmin can replace_all, clear_all
impl<T: Send + Sync> ElepVec<T, ElepAdmin> {
    pub fn replace_all(&self, new_list: Vec<T>) {
        self.security.stats.inc_write();
        self.security.audit("replace_all", "vec");
        *self.inner.write() = new_list;
    }

    pub fn replace_all_timeout(&self, new_list: Vec<T>, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("replace_all", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, *inner.write() = new_list)
    }

    pub fn clear_all(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear_all", "vec");
        self.inner.write().clear();
    }

    pub fn clear_all_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear_all", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }
}

// ElepAdmin + ElepReadWrite can push, insert, update, retain, swap, dedup, remove
impl<T: PartialEq + Send + Sync> ElepVec<T, ElepReadWrite> {
    pub fn push(&self, item: T) {
        self.security.stats.inc_write();
        self.security.audit("push", "vec");
        self.inner.write().push(item);
    }

    pub fn push_timeout(&self, item: T, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push(item))
    }

    pub fn insert(&self, index: usize, item: T) {
        self.security.stats.inc_write();
        self.security.audit("insert", &format!("vec[{}]", index));
        self.inner.write().insert(index, item);
    }

    pub fn insert_timeout(&self, index: usize, item: T, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("insert", &format!("vec[{}]", index));
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().insert(index, item))
    }

    pub fn update(
        &self,
        predicate: impl Fn(&T) -> bool,
        transform: impl FnOnce(&T) -> T,
    ) -> bool {
        self.security.stats.inc_write();
        self.security.audit("update", "vec");
        let mut list = self.inner.write();
        if let Some(item) = list.iter_mut().find(|x| predicate(x)) {
            *item = transform(item);
            true
        } else {
            false
        }
    }

    pub fn update_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        transform: impl FnOnce(&T) -> T + Send,
        timeout: Duration,
    ) -> Result<bool, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("update", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            if let Some(item) = list.iter_mut().find(|x| predicate(x)) {
                *item = transform(item);
                true
            } else {
                false
            }
        })
    }

    pub fn remove(&self, predicate: impl Fn(&T) -> bool) -> Option<T> {
        self.security.stats.inc_write();
        self.security.audit("remove", "vec");
        let mut list = self.inner.write();
        list.iter()
            .position(predicate)
            .map(|idx| list.remove(idx))
    }

    pub fn remove_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<Option<T>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            list.iter()
                .position(predicate)
                .map(|idx| list.remove(idx))
        })
    }

    pub fn remove_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<T> {
        self.security.stats.inc_write();
        self.security.audit("remove_all", "vec");
        let mut list = self.inner.write();
        let mut removed = Vec::new();
        let mut i = 0;
        while i < list.len() {
            if predicate(&list[i]) {
                removed.push(list.remove(i));
            } else {
                i += 1;
            }
        }
        removed
    }

    pub fn remove_all_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<Vec<T>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove_all", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            let mut removed = Vec::new();
            let mut i = 0;
            while i < list.len() {
                if predicate(&list[i]) {
                    removed.push(list.remove(i));
                } else {
                    i += 1;
                }
            }
            removed
        })
    }

    pub fn retain(&self, predicate: impl Fn(&T) -> bool) {
        self.security.stats.inc_write();
        self.security.audit("retain", "vec");
        self.inner.write().retain(|x| predicate(x));
    }

    pub fn retain_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("retain", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().retain(|x| predicate(x)))
    }

    pub fn swap(&self, a: usize, b: usize) {
        self.security.stats.inc_write();
        self.security.audit("swap", &format!("vec[{}]<->vec[{}]", a, b));
        let mut list = self.inner.write();
        if a < list.len() && b < list.len() {
            list.swap(a, b);
        }
    }

    pub fn swap_timeout(&self, a: usize, b: usize, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("swap", &format!("vec[{}]<->vec[{}]", a, b));
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            if a < list.len() && b < list.len() {
                list.swap(a, b);
            }
        })
    }
}

impl<T: Eq + std::hash::Hash + PartialEq + Send + Sync> ElepVec<T, ElepReadWrite> {
    pub fn dedup(&self) {
        self.security.stats.inc_write();
        self.security.audit("dedup", "vec");
        self.inner.write().dedup();
    }

    pub fn dedup_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("dedup", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().dedup())
    }
}

// ElepAdmin + ElepReadWrite can also do these
impl<T: Send + Sync> ElepVec<T, ElepAdmin> {
    pub fn push(&self, item: T) {
        self.security.stats.inc_write();
        self.security.audit("push", "vec");
        self.inner.write().push(item);
    }

    pub fn push_timeout(&self, item: T, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push(item))
    }

    pub fn insert(&self, index: usize, item: T) {
        self.security.stats.inc_write();
        self.security.audit("insert", &format!("vec[{}]", index));
        self.inner.write().insert(index, item);
    }

    pub fn insert_timeout(&self, index: usize, item: T, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("insert", &format!("vec[{}]", index));
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().insert(index, item))
    }

    pub fn replace(&self, new_list: Vec<T>) {
        self.security.stats.inc_write();
        self.security.audit("replace", "vec");
        *self.inner.write() = new_list;
    }

    pub fn replace_timeout(&self, new_list: Vec<T>, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("replace", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, *inner.write() = new_list)
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "vec");
        self.inner.write().clear();
    }

    pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }

    pub fn update(
        &self,
        predicate: impl Fn(&T) -> bool,
        transform: impl FnOnce(&T) -> T,
    ) -> bool {
        self.security.stats.inc_write();
        self.security.audit("update", "vec");
        let mut list = self.inner.write();
        if let Some(item) = list.iter_mut().find(|x| predicate(x)) {
            *item = transform(item);
            true
        } else {
            false
        }
    }

    pub fn update_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        transform: impl FnOnce(&T) -> T + Send,
        timeout: Duration,
    ) -> Result<bool, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("update", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            if let Some(item) = list.iter_mut().find(|x| predicate(x)) {
                *item = transform(item);
                true
            } else {
                false
            }
        })
    }

    pub fn remove(&self, predicate: impl Fn(&T) -> bool) -> Option<T> {
        self.security.stats.inc_write();
        self.security.audit("remove", "vec");
        let mut list = self.inner.write();
        list.iter()
            .position(predicate)
            .map(|idx| list.remove(idx))
    }

    pub fn remove_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<Option<T>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            list.iter()
                .position(predicate)
                .map(|idx| list.remove(idx))
        })
    }

    pub fn remove_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<T> {
        self.security.stats.inc_write();
        self.security.audit("remove_all", "vec");
        let mut list = self.inner.write();
        let mut removed = Vec::new();
        let mut i = 0;
        while i < list.len() {
            if predicate(&list[i]) {
                removed.push(list.remove(i));
            } else {
                i += 1;
            }
        }
        removed
    }

    pub fn remove_all_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<Vec<T>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove_all", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            let mut removed = Vec::new();
            let mut i = 0;
            while i < list.len() {
                if predicate(&list[i]) {
                    removed.push(list.remove(i));
                } else {
                    i += 1;
                }
            }
            removed
        })
    }

    pub fn retain(&self, predicate: impl Fn(&T) -> bool) {
        self.security.stats.inc_write();
        self.security.audit("retain", "vec");
        self.inner.write().retain(|x| predicate(x));
    }

    pub fn retain_timeout(
        &self,
        predicate: impl Fn(&T) -> bool + Send + Sync,
        timeout: Duration,
    ) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("retain", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().retain(|x| predicate(x)))
    }

    pub fn swap(&self, a: usize, b: usize) {
        self.security.stats.inc_write();
        self.security.audit("swap", &format!("vec[{}]<->vec[{}]", a, b));
        let mut list = self.inner.write();
        if a < list.len() && b < list.len() {
            list.swap(a, b);
        }
    }

    pub fn swap_timeout(&self, a: usize, b: usize, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("swap", &format!("vec[{}]<->vec[{}]", a, b));
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut list = inner.write();
            if a < list.len() && b < list.len() {
                list.swap(a, b);
            }
        })
    }
}

impl<T: Eq + std::hash::Hash + PartialEq + Send + Sync> ElepVec<T, ElepAdmin> {
    pub fn dedup(&self) {
        self.security.stats.inc_write();
        self.security.audit("dedup", "vec");
        self.inner.write().dedup();
    }

    pub fn dedup_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("dedup", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().dedup())
    }
}

// All roles can read: len, is_empty, get, to_vec, find, find_index, contains, for_each
impl<T: Clone + Send + Sync, R> ElepVec<T, R> {
    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("len", "vec");
        self.inner.read().len()
    }

    pub fn len_timeout(&self, timeout: Duration) -> Result<usize, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("len", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().len())
    }

    pub fn is_empty(&self) -> bool {
        self.security.stats.inc_read();
        self.security.audit("is_empty", "vec");
        self.inner.read().is_empty()
    }

    pub fn get(&self, index: usize) -> Option<T> {
        self.security.stats.inc_read();
        self.security.audit("get", &format!("vec[{}]", index));
        self.inner.read().get(index).cloned()
    }

    pub fn get_timeout(&self, index: usize, timeout: Duration) -> Result<Option<T>, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("get", &format!("vec[{}]", index));
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().get(index).cloned())
    }

    pub fn to_vec(&self) -> Vec<T> {
        self.security.stats.inc_read();
        self.security.audit("to_vec", "vec");
        self.inner.read().clone()
    }

    pub fn to_vec_timeout(&self, timeout: Duration) -> Result<Vec<T>, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("to_vec", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().clone())
    }

    pub fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<T> {
        self.security.stats.inc_read();
        self.security.audit("find", "vec");
        self.inner.read().iter().find(|x| predicate(x)).cloned()
    }

    pub fn find_index(&self, predicate: impl Fn(&T) -> bool) -> Option<usize> {
        self.security.stats.inc_read();
        self.security.audit("find_index", "vec");
        self.inner.read().iter().position(predicate)
    }

    pub fn contains(&self, predicate: impl Fn(&T) -> bool) -> bool {
        self.security.stats.inc_read();
        self.security.audit("contains", "vec");
        self.inner.read().iter().any(predicate)
    }

    pub fn for_each(&self, f: impl FnMut(&T)) {
        self.security.stats.inc_read();
        self.security.audit("for_each", "vec");
        self.inner.read().iter().for_each(f);
    }

    pub fn get_all(&self) -> Vec<T> {
        self.security.stats.inc_read();
        self.security.audit("get_all", "vec");
        self.inner.read().clone()
    }

    pub fn get_all_timeout(&self, timeout: Duration) -> Result<Vec<T>, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("get_all", "vec");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().clone())
    }
}

// ─── SharedMap Typestate ─────────────────────────────────────────────────────

use crate::shared_map::ElepMap;

// All roles can read: len, is_empty, get, contains_key, keys, values, to_hashmap, for_each
impl<K: Clone + Eq + std::hash::Hash + Send + Sync, V: Clone + Send + Sync, R> ElepMap<K, V, R> {
    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("len", "map");
        self.inner.read().len()
    }

    pub fn len_timeout(&self, timeout: Duration) -> Result<usize, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("len", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().len())
    }

    pub fn is_empty(&self) -> bool {
        self.security.stats.inc_read();
        self.security.audit("is_empty", "map");
        self.inner.read().is_empty()
    }

    pub fn get(&self, key: &K) -> Option<V> {
        self.security.stats.inc_read();
        self.security.audit("get", "map");
        self.inner.read().get(key).cloned()
    }

    pub fn get_timeout(&self, key: &K, timeout: Duration) -> Result<Option<V>, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("get", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().get(key).cloned())
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.security.stats.inc_read();
        self.security.audit("contains_key", "map");
        self.inner.read().contains_key(key)
    }

    pub fn keys(&self) -> Vec<K> {
        self.security.stats.inc_read();
        self.security.audit("keys", "map");
        self.inner.read().keys().cloned().collect()
    }

    pub fn values(&self) -> Vec<V> {
        self.security.stats.inc_read();
        self.security.audit("values", "map");
        self.inner.read().values().cloned().collect()
    }

    pub fn to_hashmap(&self) -> HashMap<K, V> {
        self.security.stats.inc_read();
        self.security.audit("to_hashmap", "map");
        self.inner.read().clone()
    }

    pub fn for_each(&self, mut f: impl FnMut(&K, &V)) {
        self.security.stats.inc_read();
        self.security.audit("for_each", "map");
        self.inner.read().iter().for_each(|(k, v)| f(k, v));
    }

    pub fn get_all(&self) -> HashMap<K, V> {
        self.security.stats.inc_read();
        self.security.audit("get_all", "map");
        self.inner.read().clone()
    }

    pub fn get_all_timeout(&self, timeout: Duration) -> Result<HashMap<K, V>, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("get_all", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().clone())
    }
}

// ReadWrite + Admin: insert, extend, clear, remove, update, entry_or_insert
impl<K: Eq + std::hash::Hash + Send + Sync, V: Send + Sync> ElepMap<K, V, ElepReadWrite> {
    pub fn insert(&self, key: K, value: V) -> Option<V> {
        self.security.stats.inc_write();
        self.security.audit("insert", "map");
        self.inner.write().insert(key, value)
    }

    pub fn insert_timeout(&self, key: K, value: V, timeout: Duration) -> Result<Option<V>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("insert", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().insert(key, value))
    }

    pub fn extend(&self, other: HashMap<K, V>) {
        self.security.stats.inc_write();
        self.security.audit("extend", "map");
        self.inner.write().extend(other);
    }

    pub fn extend_timeout(&self, other: HashMap<K, V>, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("extend", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().extend(other))
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "map");
        self.inner.write().clear();
    }

    pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.security.stats.inc_write();
        self.security.audit("remove", "map");
        self.inner.write().remove(key)
    }

    pub fn remove_timeout(&self, key: &K, timeout: Duration) -> Result<Option<V>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().remove(key))
    }

    pub fn update(
        &self,
        key: &K,
        transform: impl FnOnce(&V) -> V,
    ) -> bool {
        self.security.stats.inc_write();
        self.security.audit("update", "map");
        let mut map = self.inner.write();
        if let Some(val) = map.get_mut(key) {
            *val = transform(val);
            true
        } else {
            false
        }
    }

    pub fn update_timeout(
        &self,
        key: &K,
        transform: impl FnOnce(&V) -> V + Send,
        timeout: Duration,
    ) -> Result<bool, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("update", "map");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut map = inner.write();
            if let Some(val) = map.get_mut(key) {
                *val = transform(val);
                true
            } else {
                false
            }
        })
    }

    pub fn entry_or_insert(&self, key: K, value: V) -> V
    where
        V: Clone,
    {
        self.security.stats.inc_write();
        self.security.audit("entry_or_insert", "map");
        self.inner.write().entry(key).or_insert(value).clone()
    }
}

impl<K: Eq + std::hash::Hash + Send + Sync, V: Send + Sync> ElepMap<K, V, ElepAdmin> {
    pub fn insert(&self, key: K, value: V) -> Option<V> {
        self.security.stats.inc_write();
        self.security.audit("insert", "map");
        self.inner.write().insert(key, value)
    }

    pub fn insert_timeout(&self, key: K, value: V, timeout: Duration) -> Result<Option<V>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("insert", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().insert(key, value))
    }

    pub fn extend(&self, other: HashMap<K, V>) {
        self.security.stats.inc_write();
        self.security.audit("extend", "map");
        self.inner.write().extend(other);
    }

    pub fn extend_timeout(&self, other: HashMap<K, V>, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("extend", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().extend(other))
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "map");
        self.inner.write().clear();
    }

    pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.security.stats.inc_write();
        self.security.audit("remove", "map");
        self.inner.write().remove(key)
    }

    pub fn remove_timeout(&self, key: &K, timeout: Duration) -> Result<Option<V>, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("remove", "map");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().remove(key))
    }

    pub fn update(
        &self,
        key: &K,
        transform: impl FnOnce(&V) -> V,
    ) -> bool {
        self.security.stats.inc_write();
        self.security.audit("update", "map");
        let mut map = self.inner.write();
        if let Some(val) = map.get_mut(key) {
            *val = transform(val);
            true
        } else {
            false
        }
    }

    pub fn update_timeout(
        &self,
        key: &K,
        transform: impl FnOnce(&V) -> V + Send,
        timeout: Duration,
    ) -> Result<bool, ElepError> {
        self.security.stats.inc_write();
        self.security.audit("update", "map");
        let inner = &self.inner;
        with_timeout!(timeout, {
            let mut map = inner.write();
            if let Some(val) = map.get_mut(key) {
                *val = transform(val);
                true
            } else {
                false
            }
        })
    }

    pub fn entry_or_insert(&self, key: K, value: V) -> V
    where
        V: Clone,
    {
        self.security.stats.inc_write();
        self.security.audit("entry_or_insert", "map");
        self.inner.write().entry(key).or_insert(value).clone()
    }
}

// ─── SharedString Typestate ──────────────────────────────────────────────────

use crate::shared_string::ElepString;

// All roles can read
impl<R> ElepString<R> {
    pub fn len(&self) -> usize {
        self.security.stats.inc_read();
        self.security.audit("len", "string");
        self.inner.read().len()
    }

    pub fn len_timeout(&self, timeout: Duration) -> Result<usize, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("len", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().len())
    }

    pub fn is_empty(&self) -> bool {
        self.security.stats.inc_read();
        self.security.audit("is_empty", "string");
        self.inner.read().is_empty()
    }

    pub fn as_str(&self) -> String {
        self.security.stats.inc_read();
        self.security.audit("as_str", "string");
        self.inner.read().clone()
    }

    pub fn as_str_timeout(&self, timeout: Duration) -> Result<String, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("as_str", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().clone())
    }

    pub fn contains(&self, pat: &str) -> bool {
        self.security.stats.inc_read();
        self.security.audit("contains", "string");
        self.inner.read().contains(pat)
    }

    pub fn starts_with(&self, pat: &str) -> bool {
        self.security.stats.inc_read();
        self.security.audit("starts_with", "string");
        self.inner.read().starts_with(pat)
    }

    pub fn ends_with(&self, pat: &str) -> bool {
        self.security.stats.inc_read();
        self.security.audit("ends_with", "string");
        self.inner.read().ends_with(pat)
    }

    pub fn chars(&self) -> Vec<char> {
        self.security.stats.inc_read();
        self.security.audit("chars", "string");
        self.inner.read().chars().collect()
    }

    pub fn get_all(&self) -> String {
        self.security.stats.inc_read();
        self.security.audit("get_all", "string");
        self.inner.read().clone()
    }

    pub fn get_all_timeout(&self, timeout: Duration) -> Result<String, ElepError> {
        self.security.stats.inc_read();
        self.security.audit("get_all", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.read().clone())
    }
}

// ReadWrite + Admin: write
impl ElepString<ElepReadWrite> {
    pub fn push_str(&self, s: &str) {
        self.security.stats.inc_write();
        self.security.audit("push_str", "string");
        self.inner.write().push_str(s);
    }

    pub fn push_str_timeout(&self, s: &str, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push_str", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push_str(s))
    }

    pub fn push(&self, c: char) {
        self.security.stats.inc_write();
        self.security.audit("push", "string");
        self.inner.write().push(c);
    }

    pub fn push_char_timeout(&self, c: char, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push(c))
    }

    pub fn replace(&self, from: &str, to: &str) {
        self.security.stats.inc_write();
        self.security.audit("replace", "string");
        let new = self.inner.read().replace(from, to);
        *self.inner.write() = new;
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "string");
        self.inner.write().clear();
    }

    pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }

    pub fn truncate(&self, len: usize) {
        self.security.stats.inc_write();
        self.security.audit("truncate", "string");
        self.inner.write().truncate(len);
    }

    pub fn insert_str(&self, idx: usize, s: &str) {
        self.security.stats.inc_write();
        self.security.audit("insert_str", "string");
        self.inner.write().insert_str(idx, s);
    }
}

impl ElepString<ElepAdmin> {
    pub fn push_str(&self, s: &str) {
        self.security.stats.inc_write();
        self.security.audit("push_str", "string");
        self.inner.write().push_str(s);
    }

    pub fn push_str_timeout(&self, s: &str, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push_str", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push_str(s))
    }

    pub fn push(&self, c: char) {
        self.security.stats.inc_write();
        self.security.audit("push", "string");
        self.inner.write().push(c);
    }

    pub fn push_char_timeout(&self, c: char, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("push", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().push(c))
    }

    pub fn replace(&self, from: &str, to: &str) {
        self.security.stats.inc_write();
        self.security.audit("replace", "string");
        let new = self.inner.read().replace(from, to);
        *self.inner.write() = new;
    }

    pub fn clear(&self) {
        self.security.stats.inc_write();
        self.security.audit("clear", "string");
        self.inner.write().clear();
    }

    pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
        self.security.stats.inc_write();
        self.security.audit("clear", "string");
        let inner = &self.inner;
        with_timeout!(timeout, inner.write().clear())
    }

    pub fn truncate(&self, len: usize) {
        self.security.stats.inc_write();
        self.security.audit("truncate", "string");
        self.inner.write().truncate(len);
    }

    pub fn insert_str(&self, idx: usize, s: &str) {
        self.security.stats.inc_write();
        self.security.audit("insert_str", "string");
        self.inner.write().insert_str(idx, s);
    }
}

// ─── SharedValue Typestate ───────────────────────────────────────────────────

#[cfg(feature = "serde")]
mod shared_value_typestate {
    use super::*;
    use crate::shared_value::ElepValue;

    // All roles can read
    impl<R> ElepValue<R> {
        pub fn get(&self) -> serde_json::Value {
            self.security.stats.inc_read();
            self.security.audit("get", "value");
            self.inner.read().clone()
        }

        pub fn get_timeout(&self, timeout: Duration) -> Result<serde_json::Value, ElepError> {
            self.security.stats.inc_read();
            self.security.audit("get", "value");
            let inner = &self.inner;
            with_timeout!(timeout, inner.read().clone())
        }

        pub fn as_str(&self) -> Option<String> {
            self.security.stats.inc_read();
            self.security.audit("as_str", "value");
            self.inner.read().as_str().map(|s| s.to_string())
        }

        pub fn as_i64(&self) -> Option<i64> {
            self.security.stats.inc_read();
            self.security.audit("as_i64", "value");
            self.inner.read().as_i64()
        }

        pub fn as_f64(&self) -> Option<f64> {
            self.security.stats.inc_read();
            self.security.audit("as_f64", "value");
            self.inner.read().as_f64()
        }

        pub fn as_bool(&self) -> Option<bool> {
            self.security.stats.inc_read();
            self.security.audit("as_bool", "value");
            self.inner.read().as_bool()
        }

        pub fn is_null(&self) -> bool {
            self.security.stats.inc_read();
            self.security.audit("is_null", "value");
            self.inner.read().is_null()
        }

        pub fn as_object(&self) -> Option<serde_json::Map<String, serde_json::Value>> {
            self.security.stats.inc_read();
            self.security.audit("as_object", "value");
            self.inner.read().as_object().cloned()
        }

        pub fn as_array(&self) -> Option<Vec<serde_json::Value>> {
            self.security.stats.inc_read();
            self.security.audit("as_array", "value");
            self.inner.read().as_array().cloned()
        }

        pub fn get_all(&self) -> serde_json::Value {
            self.security.stats.inc_read();
            self.security.audit("get_all", "value");
            self.inner.read().clone()
        }

        pub fn get_all_timeout(&self, timeout: Duration) -> Result<serde_json::Value, ElepError> {
            self.security.stats.inc_read();
            self.security.audit("get_all", "value");
            let inner = &self.inner;
            with_timeout!(timeout, inner.read().clone())
        }
    }

    // ReadWrite + Admin: write
    impl ElepValue<ElepReadWrite> {
        pub fn set(&self, val: serde_json::Value) {
            self.security.stats.inc_write();
            self.security.audit("set", "value");
            *self.inner.write() = val;
        }

        pub fn set_timeout(&self, val: serde_json::Value, timeout: Duration) -> Result<(), ElepError> {
            self.security.stats.inc_write();
            self.security.audit("set", "value");
            let inner = &self.inner;
            with_timeout!(timeout, *inner.write() = val)
        }

        pub fn clear(&self) {
            self.security.stats.inc_write();
            self.security.audit("clear", "value");
            *self.inner.write() = serde_json::Value::Null;
        }

        pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
            self.security.stats.inc_write();
            self.security.audit("clear", "value");
            let inner = &self.inner;
            with_timeout!(timeout, *inner.write() = serde_json::Value::Null)
        }

        pub fn update(&self, transform: impl FnOnce(&serde_json::Value) -> serde_json::Value) {
            self.security.stats.inc_write();
            self.security.audit("update", "value");
            let mut inner = self.inner.write();
            *inner = transform(&inner);
        }
    }

    impl ElepValue<ElepAdmin> {
        pub fn set(&self, val: serde_json::Value) {
            self.security.stats.inc_write();
            self.security.audit("set", "value");
            *self.inner.write() = val;
        }

        pub fn set_timeout(&self, val: serde_json::Value, timeout: Duration) -> Result<(), ElepError> {
            self.security.stats.inc_write();
            self.security.audit("set", "value");
            let inner = &self.inner;
            with_timeout!(timeout, *inner.write() = val)
        }

        pub fn clear(&self) {
            self.security.stats.inc_write();
            self.security.audit("clear", "value");
            *self.inner.write() = serde_json::Value::Null;
        }

        pub fn clear_timeout(&self, timeout: Duration) -> Result<(), ElepError> {
            self.security.stats.inc_write();
            self.security.audit("clear", "value");
            let inner = &self.inner;
            with_timeout!(timeout, *inner.write() = serde_json::Value::Null)
        }

        pub fn update(&self, transform: impl FnOnce(&serde_json::Value) -> serde_json::Value) {
            self.security.stats.inc_write();
            self.security.audit("update", "value");
            let mut inner = self.inner.write();
            *inner = transform(&inner);
        }
    }
}


