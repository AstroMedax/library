use elephant::{ElepBiMap, ElepRead};

#[test]
fn new_bimap_is_empty() {
    let m: ElepBiMap<i32, &str> = ElepBiMap::new();
    assert!(m.is_empty());
    assert_eq!(m.len(), 0);
}

#[test]
fn insert_and_get_by_key() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    assert_eq!(m.get_by_key(&1), Some("one"));
    assert_eq!(m.get_by_key(&2), Some("two"));
    assert_eq!(m.get_by_key(&3), None);
}

#[test]
fn get_by_value() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    assert_eq!(m.get_by_value(&"one"), Some(1));
    assert_eq!(m.get_by_value(&"two"), Some(2));
    assert_eq!(m.get_by_value(&"three"), None);
}

#[test]
fn contains_key_and_value() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    assert!(m.contains_key(&1));
    assert!(m.contains_value(&"one"));
    assert!(!m.contains_key(&2));
    assert!(!m.contains_value(&"two"));
}

#[test]
fn remove_by_key() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    assert!(m.remove_by_key(&1));
    assert!(!m.contains_key(&1));
    assert!(!m.contains_value(&"one"));
    assert!(!m.remove_by_key(&1));
}

#[test]
fn remove_by_value() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    assert!(m.remove_by_value(&"one"));
    assert!(!m.contains_key(&1));
    assert!(!m.contains_value(&"one"));
}

#[test]
fn insert_overwrites_duplicate_key() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(1, "uno");
    assert_eq!(m.get_by_key(&1), Some("uno"));
    assert_eq!(m.get_by_value(&"one"), None);
}

#[test]
fn insert_overwrites_duplicate_value() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(2, "one");
    assert_eq!(m.get_by_value(&"one"), Some(2));
    assert_eq!(m.get_by_key(&1), None);
}

#[test]
fn clear_removes_all() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    m.clear();
    assert!(m.is_empty());
    assert_eq!(m.len(), 0);
}

#[test]
fn keys_and_values() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    let mut k = m.keys();
    k.sort();
    assert_eq!(k, vec![1, 2]);
    let mut v = m.values();
    v.sort();
    assert_eq!(v, vec!["one", "two"]);
}

#[test]
fn readonly_can_read_only() {
    let m = ElepBiMap::<i32, &str, ElepRead>::readonly();
    assert!(m.is_empty());
}

#[test]
fn clone_ref_shares_data() {
    let m = ElepBiMap::new();
    m.insert(1, "one");
    let m2 = m.clone_ref();
    assert_eq!(m2.get_by_key(&1), Some("one"));
}
