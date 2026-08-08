use std::time::Duration;

use elephant::{ElepMeter, ElepRead};

#[test]
fn new_meter_has_no_metrics() {
    let m: ElepMeter = ElepMeter::new();
    assert!(m.all_names().is_empty());
}

#[test]
fn incr_and_get_count() {
    let m = ElepMeter::new();
    m.incr("requests");
    m.incr("requests");
    m.incr("requests");
    assert_eq!(m.get_count("requests"), Some(3));
}

#[test]
fn get_count_nonexistent() {
    let m: ElepMeter = ElepMeter::new();
    assert_eq!(m.get_count("nonexistent"), None);
}

#[test]
fn timing_records_average() {
    let m = ElepMeter::new();
    m.timing("api_call", Duration::from_millis(100));
    m.timing("api_call", Duration::from_millis(200));
    let avg = m.get_avg_ms("api_call").unwrap();
    assert!((avg - 150.0).abs() < 1.0);
}

#[test]
fn timing_min_max() {
    let m = ElepMeter::new();
    m.timing("op", Duration::from_millis(50));
    m.timing("op", Duration::from_millis(150));
    let min = m.get_min_ms("op").unwrap();
    let max = m.get_max_ms("op").unwrap();
    assert!((min - 50.0).abs() < 1.0);
    assert!((max - 150.0).abs() < 1.0);
}

#[test]
fn reset_specific_metric() {
    let m = ElepMeter::new();
    m.incr("requests");
    m.reset("requests");
    assert_eq!(m.get_count("requests"), None);
}

#[test]
fn clear_removes_all() {
    let m = ElepMeter::new();
    m.incr("a");
    m.incr("b");
    m.clear();
    assert!(m.all_names().is_empty());
}

#[test]
fn all_names_returns_registered() {
    let m = ElepMeter::new();
    m.incr("requests");
    m.timing("latency", Duration::from_millis(10));
    let mut names = m.all_names();
    names.sort();
    assert_eq!(names, vec!["latency", "requests"]);
}

#[test]
fn readonly_can_read() {
    let m = ElepMeter::<ElepRead>::readonly();
    assert!(m.all_names().is_empty());
}

#[test]
fn clone_ref_shares_metrics() {
    let m = ElepMeter::new();
    m.incr("hits");
    let m2 = m.clone_ref();
    assert_eq!(m2.get_count("hits"), Some(1));
}
