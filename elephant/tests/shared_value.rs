#![cfg(feature = "serde")]

use std::time::Duration;
use elephant::{ElepAdmin, ElepRead, ElepReadWrite, ElepValue};

#[test]
fn new_is_null() {
    let v: ElepValue = ElepValue::new();
    assert!(v.is_null());
}

#[test]
fn from_variants() {
    let v_bool: ElepValue<ElepAdmin> = ElepValue::bool(true);
    assert_eq!(v_bool.as_bool(), Some(true));

    let v_num: ElepValue<ElepAdmin> = ElepValue::number(42.5);
    assert_eq!(v_num.as_f64(), Some(42.5));

    let v_str: ElepValue<ElepAdmin> = ElepValue::string("hello");
    assert_eq!(v_str.as_str(), Some("hello".to_string()));
}

#[test]
fn set_and_get() {
    let v: ElepValue<ElepAdmin> = ElepValue::new();
    v.set(serde_json::json!({"key": "value"}));
    let obj = v.as_object().unwrap();
    assert_eq!(obj["key"], "value");
}

#[test]
fn update_value() {
    let v: ElepValue<ElepAdmin> = ElepValue::number(10.0);
    v.update(|val| {
        let n = val.as_f64().unwrap();
        serde_json::json!(n * 2.0)
    });
    assert_eq!(v.as_f64(), Some(20.0));
}

#[test]
fn array_and_object() {
    let arr: ElepValue<ElepAdmin> =
        ElepValue::array(vec![serde_json::json!(1), serde_json::json!(2)]);
    assert_eq!(arr.as_array().unwrap().len(), 2);

    let mut obj = serde_json::Map::new();
    obj.insert("a".to_string(), serde_json::json!(1));
    let o: ElepValue<ElepAdmin> = ElepValue::object(obj);
    assert!(o.as_object().is_some());
}

#[test]
fn clear() {
    let v: ElepValue<ElepAdmin> = ElepValue::string("hello");
    v.clear();
    assert!(v.is_null());
}

#[test]
fn clone_ref_shares_data() {
    let v1: ElepValue<ElepAdmin> = ElepValue::string("shared");
    let v2 = v1.clone_ref();
    v2.set(serde_json::json!("changed"));
    assert_eq!(v1.as_str(), Some("changed".to_string()));
}

#[test]
fn stats_tracking() {
    let v: ElepValue<ElepAdmin> = ElepValue::new();
    assert_eq!(v.stats_reads(), 0);
    v.get();
    v.as_str();
    assert_eq!(v.stats_reads(), 2);
    v.set(serde_json::json!(1));
    assert_eq!(v.stats_writes(), 1);
}

#[test]
fn timeout_get() {
    let v: ElepValue = ElepValue::string("hello");
    let result = v.get_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), serde_json::json!("hello"));
}

#[test]
fn timeout_set() {
    let v: ElepValue = ElepValue::new();
    let result = v.set_timeout(serde_json::json!("test"), Duration::from_secs(1));
    assert!(result.is_ok());
    assert_eq!(v.get(), serde_json::json!("test"));
}

#[test]
fn get_all() {
    let v: ElepValue<ElepAdmin> = ElepValue::string("hello");
    let all = v.get_all();
    assert_eq!(all, serde_json::json!("hello"));
}

#[test]
fn get_all_timeout() {
    let v: ElepValue = ElepValue::string("hello");
    let result = v.get_all_timeout(Duration::from_secs(1));
    assert_eq!(result.unwrap(), serde_json::json!("hello"));
}

// ─── Typestate tests ──────────────────────────────────────────────────
#[test]
fn typestate_read_can_read() {
    let v: ElepValue<ElepRead> = ElepValue::readonly_string("hello");
    assert!(!v.is_null());
    assert_eq!(v.as_str(), Some("hello".to_string()));
    let _ = v.get();
}

#[test]
fn typestate_readwrite_can_write() {
    let v: ElepValue<ElepReadWrite> = ElepValue::readwrite();
    v.set(serde_json::json!("data"));
    v.clear();
}

#[test]
fn typestate_admin_full() {
    let v: ElepValue<ElepAdmin> = ElepValue::new();
    v.set(serde_json::json!("data"));
    v.clear();
}

#[test]
fn typestate_default_is_admin() {
    let v: ElepValue = ElepValue::new(); // default = Admin
    v.set(serde_json::json!("data"));
}
