use std::time::Duration;

use elephant::{ElepPubSub, ElepRead};

#[test]
fn subscribe_and_publish() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    ps.publish(42);
    assert_eq!(sub.try_recv(), Some(42));
}

#[test]
fn multiple_subscribers_all_receive() {
    let ps: ElepPubSub<&str> = ElepPubSub::new();
    let sub1 = ps.subscribe();
    let sub2 = ps.subscribe();
    ps.publish("hello");
    assert_eq!(sub1.try_recv(), Some("hello"));
    assert_eq!(sub2.try_recv(), Some("hello"));
}

#[test]
fn try_recv_empty_returns_none() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    assert_eq!(sub.try_recv(), None);
}

#[test]
fn recv_timeout_returns_message() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    ps.publish(99);
    assert_eq!(sub.recv_timeout(Duration::from_millis(100)), Some(99));
}

#[test]
fn recv_timeout_returns_none_on_empty() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    assert_eq!(sub.recv_timeout(Duration::from_millis(10)), None);
}

#[test]
fn has_messages_returns_true_when_pending() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    assert!(!sub.has_messages());
    ps.publish(1);
    assert!(sub.has_messages());
}

#[test]
fn pending_count_tracks_messages() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    ps.publish(1);
    ps.publish(2);
    assert_eq!(sub.pending_count(), 2);
    sub.try_recv();
    assert_eq!(sub.pending_count(), 1);
}

#[test]
fn subscriber_count() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    assert_eq!(ps.subscriber_count(), 0);
    let _sub1 = ps.subscribe();
    assert_eq!(ps.subscriber_count(), 1);
    let _sub2 = ps.subscribe();
    assert_eq!(ps.subscriber_count(), 2);
}

#[test]
fn clear_subscribers_removes_all() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let _sub = ps.subscribe();
    assert_eq!(ps.subscriber_count(), 1);
    ps.clear_subscribers();
    assert_eq!(ps.subscriber_count(), 0);
}

#[test]
fn unsubscribe_removes_from_pubsub() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    assert_eq!(ps.subscriber_count(), 1);
    sub.unsubscribe();
    assert_eq!(ps.subscriber_count(), 0);
}

#[test]
fn drop_subscriber_auto_unsubscribes() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    {
        let _sub = ps.subscribe();
        assert_eq!(ps.subscriber_count(), 1);
    }
    assert_eq!(ps.subscriber_count(), 0);
}

#[test]
fn readonly_can_subscribe() {
    let ps: ElepPubSub<i32, ElepRead> = ElepPubSub::readonly();
    let sub = ps.subscribe();
    assert_eq!(sub.try_recv(), None);
}

#[test]
fn clone_ref_shares_channel() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let ps2 = ps.clone_ref();
    let sub = ps2.subscribe();
    ps.publish(77);
    assert_eq!(sub.try_recv(), Some(77));
}

#[test]
fn messages_fifo_per_subscriber() {
    let ps: ElepPubSub<i32> = ElepPubSub::new();
    let sub = ps.subscribe();
    ps.publish(1);
    ps.publish(2);
    ps.publish(3);
    assert_eq!(sub.try_recv(), Some(1));
    assert_eq!(sub.try_recv(), Some(2));
    assert_eq!(sub.try_recv(), Some(3));
}
