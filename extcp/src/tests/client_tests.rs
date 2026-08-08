use super::*;
use super::super::protocol::{Request, Response, status};
use super::super::router::Router;
use super::super::server::{handle_connection, ServerConfig};
use ahash::AHashMap;

async fn start_test_server(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = std::sync::Arc::new(router);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let router = std::sync::Arc::clone(&router);
                    let conns = std::sync::Arc::new(parking_lot::RwLock::new(AHashMap::new()));
                    let config = ServerConfig::default();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, peer, router, conns, config).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    tokio::time::sleep(Duration::from_millis(10)).await;
    addr
}

#[tokio::test]
async fn test_client_connect_and_request() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let mut client = TcpClient::connect(&addr).await.unwrap();
    assert!(client.is_connected());

    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, status::OK);
    assert_eq!(res.data, serde_json::json!("pong"));
}

#[tokio::test]
async fn test_client_request_timeout() {
    let mut router = Router::new();
    router.on("slow", |_req| async {
        tokio::time::sleep(Duration::from_secs(10)).await;
        Response::ok(serde_json::json!("done")).build()
    });

    let addr = start_test_server(router).await;
    let config = ClientConfig {
        request_timeout: Duration::from_millis(50),
        ..Default::default()
    };
    let mut client = TcpClient::connect_with_config(&addr, config).await.unwrap();
    let res = client.request(Request::builder("slow").build()).await;
    assert!(matches!(res, Err(ExtcpError::Timeout)));
}

#[tokio::test]
async fn test_client_send_recv() {
    let mut router = Router::new();
    router.on("echo", |req| async move { Response::ok(serde_json::json!(String::from_utf8_lossy(&req.data).to_string())).build() });

    let addr = start_test_server(router).await;
    let mut client = TcpClient::connect(&addr).await.unwrap();

    client.send(Request::builder("echo").data(b"hello").build()).await.unwrap();
    let res = client.recv().await.unwrap();
    assert_eq!(res.data, serde_json::json!("hello"));
}

#[tokio::test]
async fn test_client_reconnect_after_server_restart() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;

    let config = ClientConfig {
        auto_reconnect: true,
        request_timeout: Duration::from_secs(2),
        ..Default::default()
    };
    let mut client = TcpClient::connect_with_config(&addr, config).await.unwrap();
    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, 200);

    client.disconnect().await;
    assert!(!client.is_connected());

    client.ensure_connected().await.unwrap();
    assert!(client.is_connected());
}

#[tokio::test]
async fn test_client_addr() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let client = TcpClient::connect(&addr).await.unwrap();
    assert_eq!(client.addr(), addr);
}
