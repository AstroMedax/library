use std::collections::HashMap;
use std::time::Duration;
use elephant::{ElepAdmin, ElepRead, ElepReadWrite, ElepMap};

#[test]
fn new_is_empty() {
    let m: ElepMap<String, i32> = ElepMap::new();
    assert!(m.is_empty());
    assert_eq!(m.len(), 0);
}

#[test]
fn insert_and_get() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("a", 1);
    m.insert("b", 2);
    assert_eq!(m.get(&"a"), Some(1));
    assert_eq!(m.get(&"b"), Some(2));
    assert_eq!(m.len(), 2);
}

#[test]
fn contains_key() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("x", 10);
    assert!(m.contains_key(&"x"));
    assert!(!m.contains_key(&"y"));
}

#[test]
fn remove() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("a", 1);
    let removed = m.remove(&"a");
    assert_eq!(removed, Some(1));
    assert!(m.is_empty());
}

#[test]
fn update_value() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("count", 5);
    let updated = m.update(&"count", |v| v + 10);
    assert!(updated);
    assert_eq!(m.get(&"count"), Some(15));
}

#[test]
fn update_nonexistent() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    let updated = m.update(&"missing", |v| v + 1);
    assert!(!updated);
}

#[test]
fn keys_and_values() {
    let m: ElepMap<i32, &str, ElepAdmin> = ElepMap::new();
    m.insert(1, "a");
    m.insert(2, "b");
    let mut keys = m.keys();
    keys.sort();
    assert_eq!(keys, vec![1, 2]);
    let mut vals = m.values();
    vals.sort();
    assert_eq!(vals, vec!["a", "b"]);
}

#[test]
fn extend() {
    let m: ElepMap<i32, &str, ElepAdmin> = ElepMap::new();
    m.insert(1, "a");
    let mut extra = HashMap::new();
    extra.insert(2, "b");
    extra.insert(3, "c");
    m.extend(extra);
    assert_eq!(m.len(), 3);
}

#[test]
fn clear() {
    let m: ElepMap<i32, i32, ElepAdmin> = ElepMap::new();
    m.insert(1, 10);
    m.insert(2, 20);
    m.clear();
    assert!(m.is_empty());
}

#[test]
fn entry_or_insert() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("a", 1);
    let v1 = m.entry_or_insert("a", 99);
    let v2 = m.entry_or_insert("b", 42);
    assert_eq!(v1, 1);
    assert_eq!(v2, 42);
}

#[test]
fn clone_ref_shares_data() {
    let m1: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m1.insert("key", 100);
    let m2 = m1.clone_ref();
    assert_eq!(m2.get(&"key"), Some(100));
    m2.insert("key2", 200);
    assert_eq!(m1.get(&"key2"), Some(200));
}

#[test]
fn to_hashmap() {
    let m: ElepMap<i32, &str, ElepAdmin> = ElepMap::new();
    m.insert(1, "x");
    m.insert(2, "y");
    let h = m.to_hashmap();
    assert_eq!(h.len(), 2);
    assert_eq!(h[&1], "x");
}

#[test]
fn for_each() {
    let m: ElepMap<i32, i32, ElepAdmin> = ElepMap::new();
    m.insert(1, 10);
    m.insert(2, 20);
    let mut sum = 0;
    m.for_each(|_k, v| sum += v);
    assert_eq!(sum, 30);
}

#[test]
fn stats_tracking() {
    let m: ElepMap<&str, i32> = ElepMap::new();
    assert_eq!(m.stats_reads(), 0);
    m.len();
    m.get(&"x");
    assert_eq!(m.stats_reads(), 2);
    m.insert("a", 1);
    assert_eq!(m.stats_writes(), 1);
}

#[test]
fn timeout_insert() {
    let m: ElepMap<String, i32> = ElepMap::new();
    let result = m.insert_timeout("a".into(), 1, Duration::from_secs(1));
    assert!(result.is_ok());
}

#[test]
fn timeout_get() {
    let m: ElepMap<String, i32> =
        ElepMap::with_items(HashMap::from([("x".into(), 10)]));
    let result = m.get_timeout(&"x".into(), Duration::from_secs(1));
    assert_eq!(result.unwrap(), Some(10));
}

#[test]
fn get_all() {
    let m: ElepMap<i32, &str, ElepAdmin> = ElepMap::new();
    m.insert(1, "a");
    m.insert(2, "b");
    let all = m.get_all();
    assert_eq!(all.len(), 2);
    assert_eq!(all[&1], "a");
    assert_eq!(all[&2], "b");
}

#[test]
fn get_all_timeout() {
    let m: ElepMap<String, i32> =
        ElepMap::with_items(HashMap::from([("x".into(), 10)]));
    let result = m.get_all_timeout(Duration::from_secs(1));
    let map = result.unwrap();
    assert_eq!(map[&"x".to_string()], 10);
}

// ─── Typestate tests ──────────────────────────────────────────────────
#[test]
fn typestate_read_can_read() {
    let m: ElepMap<&str, i32, ElepRead> = ElepMap::readonly();
    assert_eq!(m.len(), 0);
    let _ = m.get(&"x");
}

#[test]
fn typestate_readwrite_can_write() {
    let m: ElepMap<&str, i32, ElepReadWrite> = ElepMap::readwrite();
    m.insert("a", 1);
    m.remove(&"a");
    m.clear();
}

#[test]
fn typestate_admin_full() {
    let m: ElepMap<&str, i32, ElepAdmin> = ElepMap::new();
    m.insert("a", 1);
    m.clear();
}

#[test]
fn typestate_default_is_admin() {
    let m: ElepMap<&str, i32> = ElepMap::new(); // default = Admin
    m.insert("a", 1);
}
