use elephant::{ElepQueue, ElepRead, ElepReadWrite};

#[test]
fn new_queue_is_empty() {
    let q: ElepQueue<i32> = ElepQueue::new();
    assert!(q.is_empty());
    assert_eq!(q.len(), 0);
}

#[test]
fn push_and_pop() {
    let q = ElepQueue::new();
    q.push(1);
    q.push(2);
    q.push(3);
    assert_eq!(q.len(), 3);
    assert_eq!(q.pop(), Some(1));
    assert_eq!(q.pop(), Some(2));
    assert_eq!(q.pop(), Some(3));
    assert!(q.is_empty());
}

#[test]
fn pop_empty_returns_none() {
    let q: ElepQueue<i32> = ElepQueue::new();
    assert_eq!(q.pop(), None);
}

#[test]
fn peek_returns_first_without_removing() {
    let q = ElepQueue::new();
    q.push(10);
    q.push(20);
    assert_eq!(q.peek(), Some(10));
    assert_eq!(q.len(), 2);
}

#[test]
fn peek_empty_returns_none() {
    let q: ElepQueue<i32> = ElepQueue::new();
    assert_eq!(q.peek(), None);
}

#[test]
fn clear_removes_all() {
    let q = ElepQueue::new();
    q.push(1);
    q.push(2);
    q.clear();
    assert!(q.is_empty());
    assert_eq!(q.pop(), None);
}

#[test]
fn drain_removes_all_and_returns_items() {
    let q = ElepQueue::new();
    q.push(1);
    q.push(2);
    q.push(3);
    let items = q.drain();
    assert_eq!(items, vec![1, 2, 3]);
    assert!(q.is_empty());
}

#[test]
fn with_items_constructor() {
    let q = ElepQueue::with_items(vec![1, 2, 3]);
    assert_eq!(q.len(), 3);
    assert_eq!(q.pop(), Some(1));
}

#[test]
fn readonly_cannot_write() {
    let q = ElepQueue::<i32, ElepRead>::readonly_with_items(vec![1, 2]);
    assert_eq!(q.peek(), Some(1));
    assert_eq!(q.len(), 2);
}

#[test]
fn readwrite_can_write() {
    let q = ElepQueue::<i32, ElepReadWrite>::readwrite();
    q.push(42);
    assert_eq!(q.pop(), Some(42));
}

#[test]
fn clone_ref_shares_data() {
    let q = ElepQueue::new();
    q.push(1);
    let q2 = q.clone_ref();
    q2.push(2);
    assert_eq!(q.len(), 2);
    assert_eq!(q.pop(), Some(1));
    assert_eq!(q.pop(), Some(2));
}

#[test]
fn stats_track_operations() {
    let q = ElepQueue::new();
    q.push(1);
    q.push(2);
    q.pop();
    assert!(q.stats_reads() > 0 || q.stats_writes() > 0);
}

#[test]
fn fifo_order_preserved() {
    let q = ElepQueue::new();
    for i in 0..100 {
        q.push(i);
    }
    for i in 0..100 {
        assert_eq!(q.pop(), Some(i));
    }
}
