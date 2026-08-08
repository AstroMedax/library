use super::*;
use super::super::protocol::{Request, Response};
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

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    addr
}

#[tokio::test]
async fn test_pool_get_and_return() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let pool = ConnectionPool::new(&addr, 2, ClientConfig::default());

    let mut c1 = pool.get().await.unwrap();
    c1.client().request(Request::builder("ping").build()).await.unwrap();
    drop(c1);

    assert_eq!(pool.idle_count(), 1);

    let mut c2 = pool.get().await.unwrap();
    c2.client().request(Request::builder("ping").build()).await.unwrap();
    drop(c2);

    assert_eq!(pool.idle_count(), 1);
}

#[tokio::test]
async fn test_pool_concurrent_get() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let pool = Arc::new(ConnectionPool::new(&addr, 3, ClientConfig::default()));

    let mut handles = vec![];
    for _ in 0..5 {
        let pool = Arc::clone(&pool);
        handles.push(tokio::spawn(async move {
            let mut c = pool.get().await.unwrap();
            let res = c.client().request(Request::builder("ping").build()).await.unwrap();
            assert_eq!(res.status, 200);
        }));
    }

    for h in handles {
        h.await.unwrap();
    }
}

#[tokio::test]
async fn test_pool_client_take() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let addr = start_test_server(router).await;
    let pool = ConnectionPool::new(&addr, 2, ClientConfig::default());

    let c = pool.get().await.unwrap();
    let mut client = c.take();
    let res = client.request(Request::builder("ping").build()).await.unwrap();
    assert_eq!(res.status, 200);
}
