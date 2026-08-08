use std::time::Duration;

use elephant::{ElepThrottle, ElepRead};

#[test]
fn allow_within_limit() {
    let t = ElepThrottle::new(10, Duration::from_secs(1));
    assert!(t.allow());
    assert!(t.allow());
}

#[test]
fn block_when_exceeded() {
    let t = ElepThrottle::new(3, Duration::from_secs(60));
    assert!(t.allow());
    assert!(t.allow());
    assert!(t.allow());
    assert!(!t.allow());
}

#[test]
fn remaining_decreases() {
    let t = ElepThrottle::new(5, Duration::from_secs(60));
    assert_eq!(t.remaining(), 5);
    t.allow();
    assert_eq!(t.remaining(), 4);
}

#[test]
fn reset_in_returns_some_duration() {
    let t = ElepThrottle::new(5, Duration::from_secs(60));
    let d = t.reset_in();
    assert!(d.as_secs() <= 60);
}

#[test]
fn set_limit_changes_capacity() {
    let t = ElepThrottle::new(2, Duration::from_secs(60));
    t.allow();
    t.allow();
    assert!(!t.allow());
    t.set_limit(5, Duration::from_secs(60));
    assert!(t.allow());
    assert_eq!(t.remaining(), 2);
}

#[test]
fn readonly_can_check() {
    let t = ElepThrottle::<ElepRead>::readonly(5, Duration::from_secs(60));
    assert_eq!(t.remaining(), 5);
    let d = t.reset_in();
    assert!(d.as_secs() <= 60);
}

#[test]
fn allow_recovery_after_window() {
    let t = ElepThrottle::new(1, Duration::from_millis(10));
    assert!(t.allow());
    assert!(!t.allow());
    std::thread::sleep(Duration::from_millis(15));
    assert!(t.allow());
}

#[test]
fn clone_ref_shares_state() {
    let t = ElepThrottle::new(2, Duration::from_secs(60));
    t.allow();
    let t2 = t.clone_ref();
    assert_eq!(t2.remaining(), 1);
}
