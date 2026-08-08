use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn make_handler() -> super::super::router::HandlerFn {
    Arc::new(|_req: Request| {
        Box::pin(async { Response::ok(serde_json::json!("ok")).build() })
    })
}

#[tokio::test]
async fn test_logging_middleware() {
    let mw = logging_middleware();
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("ping").build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 200);
}

#[tokio::test]
async fn test_auth_middleware_allowed_with_token() {
    let mw = auth_middleware(vec!["secret"]);
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("secret")
        .header("authorization", "Bearer tok")
        .build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 200);
}

#[tokio::test]
async fn test_auth_middleware_rejected() {
    let mw = auth_middleware(vec!["secret"]);
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("secret").build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 401);
}

#[tokio::test]
async fn test_auth_middleware_skips_unprotected() {
    let mw = auth_middleware(vec!["secret"]);
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("public").build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 200);
}

#[tokio::test]
async fn test_timeout_middleware_ok() {
    let mw = timeout_middleware(std::time::Duration::from_secs(5));
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("ping").build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 200);
}

#[tokio::test]
async fn test_timeout_middleware_fires() {
    let mw = timeout_middleware(std::time::Duration::from_millis(10));
    let handler: super::super::router::HandlerFn = Arc::new(|_req: Request| {
        Box::pin(async {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            Response::ok(serde_json::json!("never")).build()
        })
    });
    let next: Next = Arc::new(move |req| handler(req));
    let req = Request::builder("slow").build();
    let res = mw(req, next).await;
    assert_eq!(res.status, 500);
    assert!(res.data.as_str().unwrap_or("").contains("timeout"));
}

#[tokio::test]
async fn test_middleware_chain_order() {
    use std::future::Future;
    use std::pin::Pin;

    let order = Arc::new(AtomicUsize::new(0));
    let o1 = order.clone();
    let mw1: MiddlewareFn = Arc::new(move |req, next| {
        let o = o1.clone();
        Box::pin(async move {
            o.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });
    let o2 = order.clone();
    let mw2: MiddlewareFn = Arc::new(move |req, next| {
        let o = o2.clone();
        Box::pin(async move {
            o.fetch_add(10, Ordering::SeqCst);
            next(req).await
        })
    });
    let handler = make_handler();
    let next: Next = Arc::new(move |req| handler(req));
    let next = {
        let next = next.clone();
        let mw2 = mw2.clone();
        Arc::new(move |req: Request| {
            let next = next.clone();
            let mw2 = mw2.clone();
            Box::pin(async move { mw2(req, next).await }) as Pin<Box<dyn Future<Output = Response> + Send>>
        }) as Next
    };
    let req = Request::builder("test").build();
    mw1(req, next).await;
    assert_eq!(order.load(Ordering::SeqCst), 11);
}
