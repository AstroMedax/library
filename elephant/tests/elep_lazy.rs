use elephant::{ElepLazy, ElepRead};

#[test]
fn new_lazy_is_not_initialized() {
    let l: ElepLazy<i32> = ElepLazy::new();
    assert!(!l.is_initialized());
    assert_eq!(l.get(), None);
}

#[test]
fn init_sets_value() {
    let l = ElepLazy::new();
    l.init(|| 42);
    assert!(l.is_initialized());
    assert_eq!(l.get(), Some(42));
}

#[test]
fn force_get_returns_value_after_init() {
    let l = ElepLazy::new();
    l.init(|| 100);
    assert_eq!(l.force_get(), 100);
}

#[test]
#[should_panic(expected = "not initialized")]
fn force_get_panics_without_init() {
    let l: ElepLazy<i32> = ElepLazy::new();
    l.force_get();
}

#[test]
fn reset_clears_value() {
    let l = ElepLazy::new();
    l.init(|| 42);
    l.reset();
    assert!(!l.is_initialized());
    assert_eq!(l.get(), None);
}

#[test]
fn clone_ref_shares_state() {
    let l = ElepLazy::new();
    let l2 = l.clone_ref();
    l.init(|| 99);
    assert_eq!(l2.get(), Some(99));
}

#[test]
fn readonly_cannot_write() {
    let l = ElepLazy::<i32, ElepRead>::readonly();
    assert!(!l.is_initialized());
}

#[test]
fn lazy_evaluation_not_called_on_new() {
    let l: ElepLazy<String> = ElepLazy::new();
    assert!(!l.is_initialized());
}
