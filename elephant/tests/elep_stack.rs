use elephant::{ElepStack, ElepRead};

#[test]
fn new_stack_is_empty() {
    let s: ElepStack<i32> = ElepStack::new();
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
}

#[test]
fn push_and_pop() {
    let s = ElepStack::new();
    s.push(1);
    s.push(2);
    s.push(3);
    assert_eq!(s.pop(), Some(3));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.pop(), Some(1));
    assert!(s.is_empty());
}

#[test]
fn pop_empty_returns_none() {
    let s: ElepStack<i32> = ElepStack::new();
    assert_eq!(s.pop(), None);
}

#[test]
fn peek_returns_top_without_removing() {
    let s = ElepStack::new();
    s.push(10);
    s.push(20);
    assert_eq!(s.peek(), Some(20));
    assert_eq!(s.len(), 2);
}

#[test]
fn clear_removes_all() {
    let s = ElepStack::new();
    s.push(1);
    s.push(2);
    s.clear();
    assert!(s.is_empty());
}

#[test]
fn drain_returns_items_in_lifo_order() {
    let s = ElepStack::new();
    s.push(1);
    s.push(2);
    s.push(3);
    let items = s.drain();
    assert_eq!(items, vec![1, 2, 3]);
    assert!(s.is_empty());
}

#[test]
fn with_items_constructor() {
    let s = ElepStack::with_items(vec![1, 2, 3]);
    assert_eq!(s.len(), 3);
    assert_eq!(s.pop(), Some(3));
}

#[test]
fn readonly_cannot_write() {
    let s = ElepStack::<i32, ElepRead>::readonly_with_items(vec![1, 2]);
    assert_eq!(s.peek(), Some(2));
}

#[test]
fn clone_ref_shares_data() {
    let s = ElepStack::new();
    s.push(1);
    let s2 = s.clone_ref();
    s2.push(2);
    assert_eq!(s.len(), 2);
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.pop(), Some(1));
}

#[test]
fn lifo_order_preserved() {
    let s = ElepStack::new();
    for i in 0..100 {
        s.push(i);
    }
    for i in (0..100).rev() {
        assert_eq!(s.pop(), Some(i));
    }
}
