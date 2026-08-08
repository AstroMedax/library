use elephant::{ElepCounter, ElepRead, ElepReadWrite};

#[test]
fn new_counter() {
    let c = ElepCounter::new(10);
    assert_eq!(c.get(), 10);
}

#[test]
fn increment() {
    let c = ElepCounter::new(0);
    c.inc(5);
    assert_eq!(c.get(), 5);
}

#[test]
fn decrement() {
    let c = ElepCounter::new(10);
    c.dec(3);
    assert_eq!(c.get(), 7);
}

#[test]
fn set_value() {
    let c = ElepCounter::new(0);
    c.set(100);
    assert_eq!(c.get(), 100);
}

#[test]
fn reset_to_zero() {
    let c = ElepCounter::new(50);
    c.reset();
    assert_eq!(c.get(), 0);
}

#[test]
fn default_is_zero() {
    let c: ElepCounter = ElepCounter::default();
    assert_eq!(c.get(), 0);
}

#[test]
fn readonly_can_read() {
    let c = ElepCounter::<ElepRead>::readonly(42);
    assert_eq!(c.get(), 42);
}

#[test]
fn readwrite_can_inc_dec() {
    let c = ElepCounter::<ElepReadWrite>::readwrite(0);
    c.inc(10);
    assert_eq!(c.get(), 10);
}

#[test]
fn clone_ref_shares_value() {
    let c = ElepCounter::new(7);
    let c2 = c.clone_ref();
    c.inc(3);
    assert_eq!(c2.get(), 10);
}

#[test]
fn multiple_operations() {
    let c = ElepCounter::new(100);
    c.inc(50);
    c.dec(20);
    c.inc(10);
    assert_eq!(c.get(), 140);
}
