use std::time::Duration;

use elephant::{ElepLatch, ElepRead, ElepReadWrite};

#[test]
fn new_latch_has_count() {
    let l = ElepLatch::new(5);
    assert_eq!(l.count(), 5);
    assert!(!l.is_zero());
}

#[test]
fn count_down_reduces() {
    let l = ElepLatch::new(3);
    l.count_down(1);
    assert_eq!(l.count(), 2);
}

#[test]
fn count_down_to_zero() {
    let l = ElepLatch::new(2);
    l.count_down(2);
    assert!(l.is_zero());
    assert_eq!(l.count(), 0);
}

#[test]
fn count_down_below_zero_saturates() {
    let l = ElepLatch::new(1);
    l.count_down(5);
    assert!(l.is_zero());
}

#[test]
fn await_latch_returns_true_when_zero() {
    let l = ElepLatch::new(0);
    assert!(l.await_latch(Duration::from_millis(10)));
}

#[test]
fn await_latch_times_out() {
    let l = ElepLatch::new(1);
    assert!(!l.await_latch(Duration::from_millis(10)));
}

#[test]
fn await_latch_returns_true_after_countdown() {
    let l = ElepLatch::new(1);
    l.count_down(1);
    assert!(l.await_latch(Duration::from_millis(10)));
}

#[test]
fn reset_changes_count() {
    let l = ElepLatch::new(5);
    l.count_down(5);
    assert!(l.is_zero());
    l.reset(3);
    assert_eq!(l.count(), 3);
}

#[test]
fn readonly_can_read() {
    let l = ElepLatch::<ElepRead>::readonly(5);
    assert_eq!(l.count(), 5);
}

#[test]
fn readwrite_can_count_down() {
    let l = ElepLatch::<ElepReadWrite>::readwrite(3);
    l.count_down(2);
    assert_eq!(l.count(), 1);
    assert!(!l.is_zero());
}

#[test]
fn clone_ref_shares_state() {
    let l = ElepLatch::new(3);
    let l2 = l.clone_ref();
    l.count_down(2);
    assert_eq!(l2.count(), 1);
}
