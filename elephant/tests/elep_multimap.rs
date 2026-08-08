use elephant::{ElepMultiMap, ElepRead};

#[test]
fn new_multimap_is_empty() {
    let m: ElepMultiMap<i32, &str> = ElepMultiMap::new();
    assert!(m.is_empty());
}

#[test]
fn insert_and_get() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    m.insert(1, "uno");
    m.insert(2, "two");
    let v1 = m.get(&1).unwrap();
    assert_eq!(v1.len(), 2);
    assert!(v1.contains(&"one"));
    assert!(v1.contains(&"uno"));
    let v2 = m.get(&2).unwrap();
    assert_eq!(v2, vec!["two"]);
}

#[test]
fn get_nonexistent_key() {
    let m: ElepMultiMap<i32, &str> = ElepMultiMap::new();
    assert_eq!(m.get(&99), None);
}

#[test]
fn contains_and_contains_value() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    assert!(m.contains(&1));
    assert!(m.contains_value(&1, &"one"));
    assert!(!m.contains(&2));
    assert!(!m.contains_value(&1, &"two"));
}

#[test]
fn remove_specific_value() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    m.insert(1, "uno");
    assert!(m.remove(&1, &"one"));
    let v = m.get(&1).unwrap();
    assert_eq!(v, vec!["uno"]);
}

#[test]
fn remove_last_value_removes_key() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    m.remove(&1, &"one");
    assert!(!m.contains(&1));
}

#[test]
fn remove_all_returns_bool() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    assert!(m.remove_all(&1));
    assert!(!m.contains(&1));
    assert!(!m.remove_all(&1));
}

#[test]
fn clear_removes_all() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    m.clear();
    assert!(m.is_empty());
}

#[test]
fn keys_returns_all_keys() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    let mut k = m.keys();
    k.sort();
    assert_eq!(k, vec![1, 2]);
}

#[test]
fn readonly_can_read() {
    let m = ElepMultiMap::<i32, &str, ElepRead>::readonly();
    assert!(m.is_empty());
}

#[test]
fn clone_ref_shares_data() {
    let m = ElepMultiMap::new();
    m.insert(1, "one");
    let m2 = m.clone_ref();
    assert_eq!(m2.get(&1).unwrap(), vec!["one"]);
}
