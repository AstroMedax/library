use std::time::Duration;
use elephant::{ElepAdmin, ElepRead, ElepReadWrite, ElepString};

#[test]
fn new_is_empty() {
    let s: ElepString = ElepString::new();
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
}

#[test]
fn from_str() {
    let s = ElepString::from("hello");
    assert_eq!(s.as_str(), "hello");
    assert_eq!(s.len(), 5);
}

#[test]
fn push_str_and_char() {
    let s: ElepString<ElepAdmin> = ElepString::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    assert_eq!(s.as_str(), "hello world");
}

#[test]
fn replace_text() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello world");
    s.replace("world", "rust");
    assert_eq!(s.as_str(), "hello rust");
}

#[test]
fn contains_starts_ends() {
    let s = ElepString::from("hello world");
    assert!(s.contains("world"));
    assert!(!s.contains("xyz"));
    assert!(s.starts_with("hello"));
    assert!(s.ends_with("world"));
}

#[test]
fn truncate() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello");
    s.truncate(3);
    assert_eq!(s.as_str(), "hel");
}

#[test]
fn insert_str() {
    let s: ElepString<ElepAdmin> = ElepString::from("helo");
    s.insert_str(2, "l");
    assert_eq!(s.as_str(), "hello");
}

#[test]
fn clear() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello");
    s.clear();
    assert!(s.is_empty());
}

#[test]
fn chars() {
    let s = ElepString::from("abc");
    assert_eq!(s.chars(), vec!['a', 'b', 'c']);
}

#[test]
fn clone_ref_shares_data() {
    let s1: ElepString<ElepAdmin> = ElepString::from("hello");
    let s2 = s1.clone_ref();
    s2.push_str(" world");
    assert_eq!(s1.as_str(), "hello world");
}

#[test]
fn stats_tracking() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello");
    assert_eq!(s.stats_reads(), 0);
    s.len();
    s.as_str();
    assert_eq!(s.stats_reads(), 2);
    s.push('!');
    assert_eq!(s.stats_writes(), 1);
}

#[test]
fn timeout_as_str() {
    let s = ElepString::from("hello");
    let result = s.as_str_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), "hello");
}

#[test]
fn timeout_push_str() {
    let s: ElepString = ElepString::new();
    let result = s.push_str_timeout("hello", Duration::from_secs(1));
    assert!(result.is_ok());
    assert_eq!(s.as_str(), "hello");
}

#[test]
fn get_all() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello world");
    let all = s.get_all();
    assert_eq!(all, "hello world");
}

#[test]
fn get_all_timeout() {
    let s = ElepString::from("hello");
    let result = s.get_all_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), "hello");
}

// ─── Typestate tests ──────────────────────────────────────────────────
#[test]
fn typestate_read_can_read() {
    let s: ElepString<ElepRead> = ElepString::readonly_from("hello");
    assert_eq!(s.len(), 5);
    assert_eq!(s.as_str(), "hello");
    assert!(s.contains("ell"));
}

#[test]
fn typestate_readwrite_can_write() {
    let s: ElepString<ElepReadWrite> = ElepString::readwrite();
    s.push_str("hello");
    s.push('!');
    s.clear();
}

#[test]
fn typestate_admin_full() {
    let s: ElepString<ElepAdmin> = ElepString::from("hello");
    s.push_str(" world");
    s.clear();
}

#[test]
fn typestate_default_is_admin() {
    let s: ElepString = ElepString::new(); // default = Admin
    s.push_str("hello");
}
