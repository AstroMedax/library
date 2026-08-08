use super::*;
use super::super::client::TcpClient;
use super::super::protocol::{Request, Response};
use ahash::AHashMap;

async fn start_test_server(router: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = Arc::new(router);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let router = Arc::clone(&router);
                    let conns = Arc::new(parking_lot::RwLock::new(AHashMap::new()));
                    let config = ServerConfig::default();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, config).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    addr
}

#[tokio::test]
async fn test_server_responds_to_ping() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client
        .request(Request::builder("ping").build())
        .await
        .unwrap();

    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));
}

#[tokio::test]
async fn test_server_route_not_found() {
    let router = Router::new();
    let addr = start_test_server(router).await;

    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client
        .request(Request::builder("nope").build())
        .await
        .unwrap();

    assert_eq!(res.status, 404);
}

#[tokio::test]
async fn test_server_echo() {
    let mut router = Router::new();
    router.on("echo", |req| async move { Response::ok(serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)).build() });

    let addr = start_test_server(router).await;
    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client
        .request(Request::builder("echo").data(b"\"hello extcp\"").build())
        .await
        .unwrap();

    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("hello extcp"));
}

#[tokio::test]
async fn test_server_multiple_requests_same_connection() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let mut client = TcpClient::connect(&addr).await.unwrap();

    for _ in 0..5 {
        let res = client
            .request(Request::builder("ping").build())
            .await
            .unwrap();
        assert_eq!(res.status, 200);
        assert_eq!(res.data, serde_json::json!("pong"));
    }
}

#[tokio::test]
async fn test_server_concurrent_clients() {
    let mut router = Router::new();
    router.on("echo", |req| async move { Response::ok(serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)).build() });

    let addr = start_test_server(router).await;

    let mut handles = vec![];
    for i in 0..10 {
        let addr = addr.clone();
        handles.push(tokio::spawn(async move {
            let mut client = TcpClient::connect(&addr).await.unwrap();
            let data = serde_json::json!(format!("msg_{}", i));
            let raw = serde_json::to_vec(&data).unwrap();
            let res = client
                .request(Request::builder("echo").data(raw.clone()).build())
                .await
                .unwrap();
            assert_eq!(res.status, 200);
            assert_eq!(res.data, data);
        }));
    }

    for h in handles {
        h.await.unwrap();
    }
}

#[tokio::test]
async fn test_server_with_graceful_shutdown() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = Arc::new(router);

    let (tx, rx) = tokio::sync::watch::channel(false);

    let server_handle = tokio::spawn(async move {
        loop {
            let mut shutdown_rx = rx.clone();
            tokio::select! {
                result = listener.accept() => {
                    if let Ok((stream, peer)) = result {
                        let router = Arc::clone(&router);
                        let conns = Arc::new(parking_lot::RwLock::new(AHashMap::new()));
                        let config = ServerConfig::default();
                        tokio::spawn(async move {
                            let _ = handle_connection(stream, peer, router, conns, config).await;
                        });
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client
        .request(Request::builder("ping").build())
        .await
        .unwrap();
    assert_eq!(res.status, 200);

    let _ = tx.send(true);
    server_handle.await.unwrap();
}

#[tokio::test]
async fn test_server_max_connections() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = Arc::new(Router::new());
    let conns = Arc::new(parking_lot::RwLock::new(AHashMap::new()));

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let router = Arc::clone(&router);
                    let conns = Arc::clone(&conns);
                    let cfg = ServerConfig {
                        max_connections: Some(1),
                        ..Default::default()
                    };
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, cfg).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut c1 = TcpClient::connect(&addr).await.unwrap();
    let res1 = c1.request(Request::builder("ping").build()).await;
    assert!(res1.is_ok());

    let mut c2 = TcpClient::connect(&addr).await.unwrap();
    let res2 = c2.request(Request::builder("ping").build()).await;
    assert!(res2.is_ok());
}

#[tokio::test]
async fn test_server_request_timeout() {
    let mut router = Router::new();
    router.on("slow", |_req| async {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        Response::ok(serde_json::json!("done")).build()
    });

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let r = Arc::new(router);
    let c = Arc::new(parking_lot::RwLock::new(AHashMap::new()));

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let r2 = Arc::clone(&r);
                    let c2 = Arc::clone(&c);
                    let cfg = ServerConfig {
                        request_timeout: Some(std::time::Duration::from_millis(50)),
                        ..Default::default()
                    };
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, r2, c2, cfg).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client.request(Request::builder("slow").build()).await.unwrap();
    assert_eq!(res.status, 500);
    assert!(res.data.as_str().unwrap_or("").contains("timeout"));
}

#[tokio::test]
async fn test_thread_per_core_server() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });
    router.on("echo", |req| async move {
        Response::ok(serde_json::from_slice(&req.data).unwrap_or(serde_json::Value::Null)).build()
    });

    // Create a reuseport socket, bind, and listen
    let std_addr: std::net::SocketAddr = "127.0.0.1:0".parse().unwrap();
    let socket = super::create_reuseport_socket(&std_addr, &LinuxTcpOptions::new()).unwrap();
    let port = socket.local_addr().unwrap().as_socket().unwrap().port();
    let addr = format!("127.0.0.1:{port}");

    let router = Arc::new(router);
    let connections = Arc::new(parking_lot::RwLock::new(AHashMap::new()));
    let config = ServerConfig::thread_per_core(1);

    let std_listener: std::net::TcpListener = socket.into();
    std_listener.set_nonblocking(true).unwrap();
    let listener = TcpListener::from_std(std_listener).unwrap();

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let router = Arc::clone(&router);
                    let conns = Arc::clone(&connections);
                    let cfg = config.clone();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, cfg).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));

    let mut client2 = TcpClient::connect(&addr).await.unwrap();
    let res2 = client2
        .request(Request::builder("echo").data(b"\"hello\"").build())
        .await
        .unwrap();
    assert_eq!(res2.status, 200);
    assert_eq!(res2.data, serde_json::json!("hello"));
}

#[test]
fn test_thread_per_core_config_constructors() {
    let config = ServerConfig::thread_per_core(4);
    assert_eq!(config.thread_per_core, Some(4));
    assert!(config.tcp_nodelay);
    assert_eq!(config.max_pipeline, 1);

    let config = ServerConfig::extreme_thread_per_core(8);
    assert_eq!(config.thread_per_core, Some(8));
    assert_eq!(config.compress_threshold, usize::MAX);
    assert_eq!(config.max_pipeline, 128);

    let config = ServerConfig::default();
    assert_eq!(config.thread_per_core, None);
}

// ─── LinuxTcpOptions tests ───────────────────────────────────────────────────

#[test]
fn test_linux_tcp_options_defaults() {
    let opts = LinuxTcpOptions::new();
    assert!(!opts.tcp_cork);
    assert!(!opts.tcp_quickack);
    assert!(opts.so_busy_poll.is_none());
    assert!(!opts.tcp_fastopen);
    assert!(!opts.tcp_defer_accept);
}

#[test]
fn test_linux_tcp_options_auto() {
    let opts = LinuxTcpOptions::auto();
    // auto() behavior depends on platform:
    // Linux: quickack=true, fastopen=true, rest off
    // Windows/macOS: all off
    #[cfg(target_os = "linux")]
    {
        assert!(!opts.tcp_cork);
        assert!(opts.tcp_quickack);
        assert!(opts.so_busy_poll.is_none());
        assert!(opts.tcp_fastopen);
        assert!(!opts.tcp_defer_accept);
    }
    #[cfg(not(target_os = "linux"))]
    {
        assert!(!opts.tcp_cork);
        assert!(!opts.tcp_quickack);
        assert!(opts.so_busy_poll.is_none());
        assert!(!opts.tcp_fastopen);
        assert!(!opts.tcp_defer_accept);
    }
}

#[test]
fn test_linux_tcp_options_ultra_low_latency() {
    let opts = LinuxTcpOptions::ultra_low_latency();
    assert!(!opts.tcp_cork);
    assert!(opts.tcp_quickack);
    assert_eq!(opts.so_busy_poll, Some(50));
    assert!(opts.tcp_fastopen);
    assert!(!opts.tcp_defer_accept);
}

#[test]
fn test_linux_tcp_options_high_throughput() {
    let opts = LinuxTcpOptions::high_throughput();
    assert!(opts.tcp_cork);
    assert!(!opts.tcp_quickack);
    assert!(opts.so_busy_poll.is_none());
    assert!(opts.tcp_fastopen);
    assert!(opts.tcp_defer_accept);
}

#[test]
fn test_server_config_with_linux_tcp_options() {
    let linux_tcp = LinuxTcpOptions::ultra_low_latency();
    let config = ServerConfig {
        linux_tcp: linux_tcp.clone(),
        ..ServerConfig::extreme()
    };
    assert!(config.linux_tcp.tcp_quickack);
    assert_eq!(config.linux_tcp.so_busy_poll, Some(50));
}

#[test]
fn test_client_config_with_linux_tcp_options() {
    let linux_tcp = LinuxTcpOptions::high_throughput();
    let config = super::super::client::ClientConfig {
        linux_tcp,
        ..Default::default()
    };
    assert!(config.linux_tcp.tcp_cork);
    assert!(config.linux_tcp.tcp_fastopen);
}

#[tokio::test]
async fn test_server_with_linux_tcp_options() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = Arc::new(router);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let router = Arc::clone(&router);
                    let conns = Arc::new(parking_lot::RwLock::new(AHashMap::new()));
                    let cfg = ServerConfig {
                        linux_tcp: LinuxTcpOptions::new(),
                        ..ServerConfig::extreme()
                    };
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, cfg).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let mut client = TcpClient::connect(&addr).await.unwrap();
    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));
}
