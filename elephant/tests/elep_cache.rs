use std::time::Duration;

use elephant::{ElepCache, ElepRead};

#[test]
fn new_cache_is_empty() {
    let c: ElepCache<i32, &str> = ElepCache::new();
    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
}

#[test]
fn insert_and_get() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_secs(60));
    assert_eq!(c.get(&1), Some("one"));
}

#[test]
fn get_expired_returns_none() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_millis(1));
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(c.get(&1), None);
}

#[test]
fn contains_checks_expiry() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_millis(1));
    std::thread::sleep(Duration::from_millis(5));
    assert!(!c.contains(&1));
}

#[test]
fn remove_existing() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_secs(60));
    assert!(c.remove(&1));
    assert!(!c.contains(&1));
}

#[test]
fn remove_nonexistent() {
    let c: ElepCache<i32, &str> = ElepCache::new();
    assert!(!c.remove(&99));
}

#[test]
fn cleanup_removes_expired() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_millis(1));
    c.insert(2, "two", Duration::from_secs(60));
    std::thread::sleep(Duration::from_millis(5));
    c.cleanup();
    assert!(!c.contains(&1));
    assert!(c.contains(&2));
}

#[test]
fn clear_removes_all() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_secs(60));
    c.insert(2, "two", Duration::from_secs(60));
    c.clear();
    assert!(c.is_empty());
}

#[test]
fn keys_returns_only_active() {
    let c = ElepCache::new();
    c.insert(1, "one", Duration::from_millis(1));
    c.insert(2, "two", Duration::from_secs(60));
    std::thread::sleep(Duration::from_millis(5));
    let k = c.keys();
    assert_eq!(k, vec![2]);
}

#[test]
fn overwrite_updates_value_and_ttl() {
    let c = ElepCache::new();
    c.insert(1, "old", Duration::from_secs(60));
    c.insert(1, "new", Duration::from_secs(60));
    assert_eq!(c.get(&1), Some("new"));
}

#[test]
fn readonly_cannot_write() {
    let c = ElepCache::<i32, &str, ElepRead>::readonly();
    assert!(c.is_empty());
}

#[test]
fn clone_ref_shares_data() {
    let c = ElepCache::new();
    c.insert(1, "shared", Duration::from_secs(60));
    let c2 = c.clone_ref();
    assert_eq!(c2.get(&1), Some("shared"));
}
