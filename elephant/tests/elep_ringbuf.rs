use elephant::{ElepRingBuf, ElepRead};

#[test]
fn new_ringbuf_is_empty() {
    let b: ElepRingBuf<i32> = ElepRingBuf::new(5);
    assert!(b.is_empty());
    assert_eq!(b.len(), 0);
    assert_eq!(b.capacity(), 5);
}

#[test]
fn push_and_get() {
    let b = ElepRingBuf::new(3);
    b.push(10);
    b.push(20);
    b.push(30);
    assert_eq!(b.get(0), Some(10));
    assert_eq!(b.get(1), Some(20));
    assert_eq!(b.get(2), Some(30));
}

#[test]
fn push_overwrites_oldest_when_full() {
    let b = ElepRingBuf::new(3);
    b.push(1);
    b.push(2);
    b.push(3);
    b.push(4);
    assert_eq!(b.len(), 3);
    assert_eq!(b.get(0), Some(2));
    assert_eq!(b.get(1), Some(3));
    assert_eq!(b.get(2), Some(4));
    assert!(b.is_full());
}

#[test]
fn pop_removes_oldest() {
    let b = ElepRingBuf::new(3);
    b.push(1);
    b.push(2);
    b.push(3);
    assert_eq!(b.pop(), Some(1));
    assert_eq!(b.len(), 2);
    assert_eq!(b.pop(), Some(2));
    assert_eq!(b.pop(), Some(3));
    assert!(b.is_empty());
}

#[test]
fn pop_empty_returns_none() {
    let b: ElepRingBuf<i32> = ElepRingBuf::new(3);
    assert_eq!(b.pop(), None);
}

#[test]
fn get_out_of_range_returns_none() {
    let b = ElepRingBuf::new(3);
    b.push(1);
    assert_eq!(b.get(5), None);
}

#[test]
fn to_vec_returns_ordered_elements() {
    let b = ElepRingBuf::new(4);
    b.push(1);
    b.push(2);
    b.push(3);
    assert_eq!(b.to_vec(), vec![1, 2, 3]);
}

#[test]
fn clear_removes_all() {
    let b = ElepRingBuf::new(3);
    b.push(1);
    b.push(2);
    b.clear();
    assert!(b.is_empty());
    assert_eq!(b.pop(), None);
}

#[test]
fn wrap_around_correctly() {
    let b = ElepRingBuf::new(3);
    b.push(1);
    b.push(2);
    b.push(3);
    b.pop();
    b.push(4);
    assert_eq!(b.to_vec(), vec![2, 3, 4]);
    b.pop();
    b.push(5);
    b.push(6);
    assert_eq!(b.to_vec(), vec![4, 5, 6]);
}

#[test]
fn readonly_can_read() {
    let b = ElepRingBuf::<i32, ElepRead>::readonly(5);
    assert!(b.is_empty());
}

#[test]
fn clone_ref_shares_data() {
    let b = ElepRingBuf::new(5);
    b.push(42);
    let b2 = b.clone_ref();
    assert_eq!(b2.get(0), Some(42));
}
