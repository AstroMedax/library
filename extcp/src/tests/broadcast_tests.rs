use super::*;

#[tokio::test]
async fn test_broadcast_subscribe_and_send() {
    let bc = Broadcast::new();
    let (id, mut rx) = bc.subscribe();
    assert_eq!(bc.subscriber_count(), 1);

    bc.send(b"hello").await;
    let msg = rx.recv().await.unwrap();
    assert_eq!(msg, b"hello");

    bc.unsubscribe(id);
    assert_eq!(bc.subscriber_count(), 0);
}

#[tokio::test]
async fn test_broadcast_multiple_subscribers() {
    let bc = Broadcast::new();
    let (_, mut rx1) = bc.subscribe();
    let (_, mut rx2) = bc.subscribe();

    bc.send(b"test").await;
    assert_eq!(rx1.recv().await.unwrap(), b"test");
    assert_eq!(rx2.recv().await.unwrap(), b"test");
}

#[tokio::test]
async fn test_broadcast_send_to() {
    let bc = Broadcast::new();
    let (id1, mut rx1) = bc.subscribe();
    let (id2, mut rx2) = bc.subscribe();

    bc.send_to(id1, b"for1");
    bc.send_to(id2, b"for2");

    assert_eq!(rx1.recv().await.unwrap(), b"for1");
    assert_eq!(rx2.recv().await.unwrap(), b"for2");

    assert!(!bc.send_to(999, b"nobody"));
}

#[tokio::test]
async fn test_broadcast_dead_subscriber_cleaned() {
    let bc = Broadcast::new();
    let (id, rx) = bc.subscribe();
    drop(rx);

    bc.send(b"msg").await;
    assert_eq!(bc.subscriber_count(), 0);
    assert!(!bc.send_to(id, b"x"));
}

#[tokio::test]
async fn test_broadcast_default() {
    let bc = Broadcast::default();
    assert_eq!(bc.subscriber_count(), 0);
}
