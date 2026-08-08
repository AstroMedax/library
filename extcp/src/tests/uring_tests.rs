#![cfg(target_os = "linux")]

//! Tests for io_uring backend (monoio runtime).
//! Automatically compiled on Linux.

use crate::protocol::{Request, Response};
use crate::router::Router;
use crate::server::ServerConfig;
use crate::uring_client::UringClient;
use crate::uring_server;

#[test]
fn test_uring_config_constructors() {
    let config = ServerConfig::extreme();
    assert!(config.tcp_nodelay);
    assert_eq!(config.compress_threshold, usize::MAX);

    let config = ServerConfig::default();
    assert_eq!(config.max_pipeline, 1);
}

#[test]
fn test_uring_client_config() {
    let config = crate::client::ClientConfig::extreme();
    assert!(config.tcp_nodelay);
    assert!(config.auto_reconnect);
}

#[monoio::test]
async fn test_uring_server_responds_to_ping() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let listener = monoio::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let router = std::sync::Arc::new(router);
    let connections = std::sync::Arc::new(parking_lot::RwLock::new(ahash::AHashMap::new()));
    let config = ServerConfig::extreme();

    monoio::spawn(async move {
        loop {
            if let Ok((stream, peer)) = listener.accept().await {
                let router = std::sync::Arc::clone(&router);
                let conns = std::sync::Arc::clone(&connections);
                let cfg = config.clone();
                monoio::spawn(async move {
                    let _ = uring_server::handle_uring_connection(
                        stream, peer, router, conns, cfg,
                    ).await;
                });
            }
        }
    });

    monoio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = UringClient::connect(&addr.to_string()).await.unwrap();
    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));
}

#[monoio::test]
async fn test_uring_client_send_recv() {
    let mut router = Router::new();
    router.on("echo", |req| async move {
        Response::ok(serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)).build()
    });

    let listener = monoio::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let router = std::sync::Arc::new(router);
    let connections = std::sync::Arc::new(parking_lot::RwLock::new(ahash::AHashMap::new()));
    let config = ServerConfig::extreme();

    monoio::spawn(async move {
        loop {
            if let Ok((stream, peer)) = listener.accept().await {
                let router = std::sync::Arc::clone(&router);
                let conns = std::sync::Arc::clone(&connections);
                let cfg = config.clone();
                monoio::spawn(async move {
                    let _ = uring_server::handle_uring_connection(
                        stream, peer, router, conns, cfg,
                    ).await;
                });
            }
        }
    });

    monoio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = UringClient::connect(&addr.to_string()).await.unwrap();

    let req = Request::builder("echo").data(b"\"hello uring\"").build();
    client.send(&req).await.unwrap();
    let res = client.recv().await.unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("hello uring"));
}

#[monoio::test]
async fn test_uring_protocol_roundtrip() {
    let router = std::sync::Arc::new({
        let mut r = Router::new();
        r.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });
        r
    });

    let listener = monoio::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let connections = std::sync::Arc::new(parking_lot::RwLock::new(ahash::AHashMap::new()));
    let config = ServerConfig::extreme();

    monoio::spawn(async move {
        loop {
            if let Ok((stream, peer)) = listener.accept().await {
                let router = std::sync::Arc::clone(&router);
                let conns = std::sync::Arc::clone(&connections);
                let cfg = config.clone();
                monoio::spawn(async move {
                    let _ = uring_server::handle_uring_connection(
                        stream, peer, router, conns, cfg,
                    ).await;
                });
            }
        }
    });

    monoio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut stream = monoio::net::TcpStream::connect(addr).await.unwrap();
    let _ = stream.set_nodelay(true);

    let req = Request::builder("ping").build();
    crate::uring_protocol::send_request(&mut stream, &req, usize::MAX).await.unwrap();

    let res = crate::uring_protocol::recv_response(&mut stream, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));
}

#[monoio::test]
async fn test_uring_multiple_requests() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let listener = monoio::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let router = std::sync::Arc::new(router);
    let connections = std::sync::Arc::new(parking_lot::RwLock::new(ahash::AHashMap::new()));
    let config = ServerConfig::extreme();

    monoio::spawn(async move {
        loop {
            if let Ok((stream, peer)) = listener.accept().await {
                let router = std::sync::Arc::clone(&router);
                let conns = std::sync::Arc::clone(&connections);
                let cfg = config.clone();
                monoio::spawn(async move {
                    let _ = uring_server::handle_uring_connection(
                        stream, peer, router, conns, cfg,
                    ).await;
                });
            }
        }
    });

    monoio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = UringClient::connect(&addr.to_string()).await.unwrap();

    for _ in 0..5 {
        let res = client.request(Request::builder("ping").build()).await.unwrap();
        assert_eq!(res.status, 200);
        assert_eq!(res.data, serde_json::json!("pong"));
    }
}

#[monoio::test]
async fn test_uring_route_not_found() {
    let listener = monoio::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let router = std::sync::Arc::new(Router::new());
    let connections = std::sync::Arc::new(parking_lot::RwLock::new(ahash::AHashMap::new()));
    let config = ServerConfig::extreme();

    monoio::spawn(async move {
        loop {
            if let Ok((stream, peer)) = listener.accept().await {
                let router = std::sync::Arc::clone(&router);
                let conns = std::sync::Arc::clone(&connections);
                let cfg = config.clone();
                monoio::spawn(async move {
                    let _ = uring_server::handle_uring_connection(
                        stream, peer, router, conns, cfg,
                    ).await;
                });
            }
        }
    });

    monoio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = UringClient::connect(&addr.to_string()).await.unwrap();
    let res = client.request(Request::builder("nope").build()).await.unwrap();
    assert_eq!(res.status, 404);
}
