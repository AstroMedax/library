use std::time::Duration;
use elephant::{ElepAdmin, ElepRead, ElepReadWrite, ElepVec};

#[test]
fn new_is_empty() {
    let v: ElepVec<i32> = ElepVec::new();
    assert!(v.is_empty());
    assert_eq!(v.len(), 0);
}

#[test]
fn with_items() {
    let v = ElepVec::with_items(vec![1, 2, 3]);
    assert_eq!(v.len(), 3);
    assert_eq!(v.get(1), Some(2));
}

#[test]
fn push_and_get() {
    let v: ElepVec<&str, ElepAdmin> = ElepVec::new();
    v.push("hello");
    v.push("world");
    assert_eq!(v.len(), 2);
    assert_eq!(v.get(0), Some("hello"));
    assert_eq!(v.get(1), Some("world"));
}

#[test]
fn insert_at_index() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 3]);
    v.insert(1, 2);
    assert_eq!(v.to_vec(), vec![1, 2, 3]);
}

#[test]
fn remove_by_predicate() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3, 4]);
    let removed = v.remove(|x| *x == 3);
    assert_eq!(removed, Some(3));
    assert_eq!(v.to_vec(), vec![1, 2, 4]);
}

#[test]
fn remove_all() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3, 4, 5]);
    let removed = v.remove_all(|x| *x % 2 == 0);
    assert_eq!(removed, vec![2, 4]);
    assert_eq!(v.to_vec(), vec![1, 3, 5]);
}

#[test]
fn update_item() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3]);
    let updated = v.update(|x| *x == 2, |x| x * 10);
    assert!(updated);
    assert_eq!(v.to_vec(), vec![1, 20, 3]);
}

#[test]
fn find_and_contains() {
    let v = ElepVec::with_items(vec![10, 20, 30]);
    assert_eq!(v.find(|x| *x > 15), Some(20));
    assert!(v.contains(|x| *x == 20));
    assert!(!v.contains(|x| *x == 99));
}

#[test]
fn retain() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3, 4, 5]);
    v.retain(|x| *x > 2);
    assert_eq!(v.to_vec(), vec![3, 4, 5]);
}

#[test]
fn swap() {
    let v: ElepVec<&str, ElepAdmin> = ElepVec::with_items(vec!["a", "b", "c"]);
    v.swap(0, 2);
    assert_eq!(v.to_vec(), vec!["c", "b", "a"]);
}

#[test]
fn clear() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3]);
    v.clear();
    assert!(v.is_empty());
}

#[test]
fn replace_entire_vec() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2]);
    v.replace(vec![10, 20, 30]);
    assert_eq!(v.to_vec(), vec![10, 20, 30]);
}

#[test]
fn clone_ref_shares_data() {
    let v1: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2]);
    let v2 = v1.clone_ref();
    v2.push(3);
    assert_eq!(v1.to_vec(), vec![1, 2, 3]);
}

#[test]
fn dedup() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 1, 2, 3, 3, 3]);
    v.dedup();
    assert_eq!(v.to_vec(), vec![1, 2, 3]);
}

#[test]
fn stats_tracking() {
    let v: ElepVec<i32> = ElepVec::new();
    assert_eq!(v.stats_reads(), 0);
    assert_eq!(v.stats_writes(), 0);
    v.len();
    v.push(1);
    v.get(0);
    assert_eq!(v.stats_reads(), 2);
    assert_eq!(v.stats_writes(), 1);
}

#[test]
fn timeout_push() {
    let v: ElepVec<i32> = ElepVec::new();
    let result = v.push_timeout(42, Duration::from_secs(1));
    assert!(result.is_ok());
    assert_eq!(v.len(), 1);
}

#[test]
fn timeout_len() {
    let v = ElepVec::with_items(vec![1, 2, 3]);
    let result = v.len_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), 3);
}

#[test]
fn timeout_get() {
    let v = ElepVec::with_items(vec![10, 20, 30]);
    let result = v.get_timeout(1, Duration::from_secs(1));
    assert_eq!(result.unwrap(), Some(20));
}

#[test]
fn timeout_replace() {
    let v: ElepVec<i32> = ElepVec::new();
    let result = v.replace_timeout(vec![1, 2, 3], Duration::from_secs(1));
    assert!(result.is_ok());
    assert_eq!(v.to_vec(), vec![1, 2, 3]);
}

#[test]
fn is_locked() {
    let v: ElepVec<i32> = ElepVec::new();
    assert!(!v.is_locked());
}

#[test]
fn get_all() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::with_items(vec![1, 2, 3]);
    let all = v.get_all();
    assert_eq!(all, vec![1, 2, 3]);
}

#[test]
fn get_all_timeout() {
    let v = ElepVec::with_items(vec![10, 20, 30]);
    let result = v.get_all_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), vec![10, 20, 30]);
}

#[test]
fn typestate_read_can_read() {
    let v: ElepVec<i32, ElepRead> = ElepVec::readonly();
    assert_eq!(v.len(), 0);
    assert!(v.is_empty());
    let _ = v.get(0);
    let _ = v.to_vec();
}

#[test]
fn typestate_readwrite_can_write() {
    let v: ElepVec<i32, ElepReadWrite> = ElepVec::readwrite();
    v.push(42);
    v.insert(0, 10);
    v.remove(|x| *x == 42);
    v.update(|x| *x == 10, |_| 20);
    v.retain(|x| *x > 0);
    v.swap(0, 0);
}

#[test]
fn typestate_admin_full_access() {
    let v: ElepVec<i32, ElepAdmin> = ElepVec::new();
    v.push(1);
    v.clear();
    v.replace(vec![1, 2, 3]);
    v.dedup();
}

#[test]
fn typestate_default_is_admin() {
    let v: ElepVec<i32> = ElepVec::new();
    v.push(1);
    v.clear();
}
