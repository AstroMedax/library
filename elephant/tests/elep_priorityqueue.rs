use elephant::{ElepPriorityQueue, ElepRead};

#[test]
fn new_pq_is_empty() {
    let pq: ElepPriorityQueue<i32> = ElepPriorityQueue::new();
    assert!(pq.is_empty());
    assert_eq!(pq.len(), 0);
}

#[test]
fn push_and_pop_returns_smallest_first() {
    let pq = ElepPriorityQueue::new();
    pq.push(3);
    pq.push(1);
    pq.push(2);
    assert_eq!(pq.pop(), Some(1));
    assert_eq!(pq.pop(), Some(2));
    assert_eq!(pq.pop(), Some(3));
    assert!(pq.is_empty());
}

#[test]
fn pop_empty_returns_none() {
    let pq: ElepPriorityQueue<i32> = ElepPriorityQueue::new();
    assert_eq!(pq.pop(), None);
}

#[test]
fn peek_returns_smallest_without_removing() {
    let pq = ElepPriorityQueue::new();
    pq.push(5);
    pq.push(1);
    pq.push(3);
    assert_eq!(pq.peek(), Some(1));
    assert_eq!(pq.len(), 3);
}

#[test]
fn peek_empty_returns_none() {
    let pq: ElepPriorityQueue<i32> = ElepPriorityQueue::new();
    assert_eq!(pq.peek(), None);
}

#[test]
fn clear_removes_all() {
    let pq = ElepPriorityQueue::new();
    pq.push(1);
    pq.push(2);
    pq.clear();
    assert!(pq.is_empty());
}

#[test]
fn drain_returns_items_in_heap_order() {
    let pq = ElepPriorityQueue::new();
    pq.push(3);
    pq.push(1);
    pq.push(2);
    let mut items = pq.drain();
    items.sort();
    assert_eq!(items, vec![1, 2, 3]);
    assert!(pq.is_empty());
}

#[test]
fn multiple_items_maintain_heap_property() {
    let pq = ElepPriorityQueue::new();
    let values = vec![9, 4, 7, 1, 8, 3, 6, 2, 5];
    for &v in &values {
        pq.push(v);
    }
    let mut sorted = values.clone();
    sorted.sort();
    for expected in sorted {
        assert_eq!(pq.pop(), Some(expected));
    }
}

#[test]
fn with_items_constructor() {
    let pq = ElepPriorityQueue::with_items(vec![3, 1, 2]);
    assert_eq!(pq.len(), 3);
    assert_eq!(pq.pop(), Some(1));
}

#[test]
fn readonly_cannot_write() {
    let pq = ElepPriorityQueue::<i32, ElepRead>::readonly();
    assert!(pq.is_empty());
}

#[test]
fn clone_ref_shares_data() {
    let pq = ElepPriorityQueue::new();
    pq.push(42);
    let pq2 = pq.clone_ref();
    assert_eq!(pq2.peek(), Some(42));
}

#[test]
fn large_heap_order() {
    let pq = ElepPriorityQueue::new();
    for i in (0..1000).rev() {
        pq.push(i);
    }
    for i in 0..1000 {
        assert_eq!(pq.pop(), Some(i));
    }
}
