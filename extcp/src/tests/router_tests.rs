use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

#[tokio::test]
async fn test_router_dispatch() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let req = Request::builder("ping").build();
    let res = router.handle(req).await;
    assert_eq!(res.status, 200);
    assert_eq!(res.data, serde_json::json!("pong"));
}

#[tokio::test]
async fn test_router_not_found() {
    let router = Router::new();
    let req = Request::builder("unknown").build();
    let res = router.handle(req).await;
    assert_eq!(res.status, 404);
}

#[tokio::test]
async fn test_router_multiple_routes() {
    let mut router = Router::new();
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });
    router.on("hello", |req| async move {
        Response::ok(serde_json::json!(format!("hello {}", String::from_utf8_lossy(&req.data)))).build()
    });

    let r1 = router.handle(Request::builder("ping").build()).await;
    assert_eq!(r1.status, 200);

    let r2 = router.handle(Request::builder("hello").data(b"world").build()).await;
    assert_eq!(r2.status, 200);
    assert_eq!(r2.data, serde_json::json!("hello world"));
}

#[tokio::test]
async fn test_router_with_middleware() {
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();
    let mw: MiddlewareFn = Arc::new(move |req, next| {
        let c = c.clone();
        Box::pin(async move {
            c.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let mut router = Router::new();
    router.middleware(mw);
    router.on("ping", |_req| async { Response::ok(serde_json::json!("pong")).build() });

    let res = router.handle(Request::builder("ping").build()).await;
    assert_eq!(res.status, 200);
    assert_eq!(counter.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_router_mount() {
    let mut api = Router::new();
    api.on("list", |_req| async { Response::ok(serde_json::json!("list")).build() });
    api.on("create", |_req| async { Response::ok(serde_json::json!("created")).build() });

    let mut root = Router::new();
    root.on("health", |_req| async { Response::ok(serde_json::json!("ok")).build() });
    root.mount("/api", &api);

    assert_eq!(root.route_count(), 3);
    let routes: Vec<&str> = root.routes().collect();
    assert!(routes.contains(&"/api/list"));
    assert!(routes.contains(&"/api/create"));
    assert!(routes.contains(&"health"));

    let r1 = root.handle(Request::builder("health").build()).await;
    assert_eq!(r1.status, 200);

    let r2 = root.handle(Request::builder("/api/list").build()).await;
    assert_eq!(r2.status, 200);
    assert_eq!(r2.data, serde_json::json!("list"));
}

#[tokio::test]
async fn test_router_routes_list() {
    let mut router = Router::new();
    router.on("a", |_req| async { Response::ok(serde_json::json!(null)).build() });
    router.on("b", |_req| async { Response::ok(serde_json::json!(null)).build() });
    router.on("c", |_req| async { Response::ok(serde_json::json!(null)).build() });

    let mut routes: Vec<&str> = router.routes().collect();
    routes.sort();
    assert_eq!(routes, vec!["a", "b", "c"]);
}

// ==================== Scoped Middleware Tests ====================

#[tokio::test]
async fn test_middleware_scope_only_applies_to_target_routes() {
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();
    let mw: MiddlewareFn = Arc::new(move |req, next| {
        let c = c.clone();
        Box::pin(async move {
            c.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let mut router = Router::new();
    router.on("target", |_req| async { Response::ok(serde_json::json!("hit")).build() });
    router.on("other", |_req| async { Response::ok(serde_json::json!("miss")).build() });
    router.middleware_scope(&["target"], vec![mw]);

    router.handle(Request::builder("target").build()).await;
    assert_eq!(counter.load(Ordering::SeqCst), 1);

    router.handle(Request::builder("other").build()).await;
    assert_eq!(counter.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_middleware_scope_global_skipped_for_scoped_routes() {
    let global_counter = Arc::new(AtomicUsize::new(0));
    let scope_counter = Arc::new(AtomicUsize::new(0));

    let gc = global_counter.clone();
    let global_mw: MiddlewareFn = Arc::new(move |req, next| {
        let gc = gc.clone();
        Box::pin(async move {
            gc.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let sc = scope_counter.clone();
    let scope_mw: MiddlewareFn = Arc::new(move |req, next| {
        let sc = sc.clone();
        Box::pin(async move {
            sc.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let mut router = Router::new();
    router.on("scoped", |_req| async { Response::ok(serde_json::json!("ok")).build() });
    router.on("normal", |_req| async { Response::ok(serde_json::json!("ok")).build() });
    router.middleware(global_mw);
    router.middleware_scope(&["scoped"], vec![scope_mw]);

    router.handle(Request::builder("scoped").build()).await;
    assert_eq!(scope_counter.load(Ordering::SeqCst), 1);
    assert_eq!(global_counter.load(Ordering::SeqCst), 0);

    router.handle(Request::builder("normal").build()).await;
    assert_eq!(scope_counter.load(Ordering::SeqCst), 1);
    assert_eq!(global_counter.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_middleware_scope_multiple_routes() {
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();
    let mw: MiddlewareFn = Arc::new(move |req, next| {
        let c = c.clone();
        Box::pin(async move {
            c.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let mut router = Router::new();
    router.on("a", |_req| async { Response::ok(serde_json::json!("a")).build() });
    router.on("b", |_req| async { Response::ok(serde_json::json!("b")).build() });
    router.on("c", |_req| async { Response::ok(serde_json::json!("c")).build() });
    router.middleware_scope(&["a", "c"], vec![mw]);

    router.handle(Request::builder("a").build()).await;
    router.handle(Request::builder("b").build()).await;
    router.handle(Request::builder("c").build()).await;

    assert_eq!(counter.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn test_middleware_scope_chain_order() {
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));

    let l1 = log.clone();
    let mw1: MiddlewareFn = Arc::new(move |req, next| {
        let l = l1.clone();
        Box::pin(async move {
            l.lock().unwrap().push("mw1_before");
            let res = next(req).await;
            l.lock().unwrap().push("mw1_after");
            res
        })
    });

    let l2 = log.clone();
    let mw2: MiddlewareFn = Arc::new(move |req, next| {
        let l = l2.clone();
        Box::pin(async move {
            l.lock().unwrap().push("mw2_before");
            let res = next(req).await;
            l.lock().unwrap().push("mw2_after");
            res
        })
    });

    let mut router = Router::new();
    router.on("test", |_req| async {
        Response::ok(serde_json::json!("ok")).build()
    });
    router.middleware_scope(&["test"], vec![mw1, mw2]);

    router.handle(Request::builder("test").build()).await;

    let logs = log.lock().unwrap();
    assert_eq!(*logs, vec!["mw1_before", "mw2_before", "mw2_after", "mw1_after"]);
}

#[tokio::test]
async fn test_middleware_scope_with_mount() {
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();
    let mw: MiddlewareFn = Arc::new(move |req, next| {
        let c = c.clone();
        Box::pin(async move {
            c.fetch_add(1, Ordering::SeqCst);
            next(req).await
        })
    });

    let mut admin = Router::new();
    admin.on("users", |_req| async { Response::ok(serde_json::json!("users")).build() });
    admin.on("settings", |_req| async { Response::ok(serde_json::json!("settings")).build() });
    admin.middleware_scope(&["users"], vec![mw]);

    let mut root = Router::new();
    root.on("health", |_req| async { Response::ok(serde_json::json!("ok")).build() });
    root.mount("admin", &admin);

    root.handle(Request::builder("admin/users").build()).await;
    assert_eq!(counter.load(Ordering::SeqCst), 1);

    root.handle(Request::builder("admin/settings").build()).await;
    assert_eq!(counter.load(Ordering::SeqCst), 1);

    root.handle(Request::builder("health").build()).await;
    assert_eq!(counter.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_middleware_scope_blocks_request() {
    let block_mw: MiddlewareFn = Arc::new(move |_req, _next| {
        Box::pin(async move {
            Response::forbidden("blocked by scope").build()
        })
    });

    let mut router = Router::new();
    router.on("blocked", |_req| async { Response::ok(serde_json::json!("should not reach")).build() });
    router.on("free", |_req| async { Response::ok(serde_json::json!("ok")).build() });
    router.middleware_scope(&["blocked"], vec![block_mw]);

    let res = router.handle(Request::builder("blocked").build()).await;
    assert_eq!(res.status, 403);

    let res = router.handle(Request::builder("free").build()).await;
    assert_eq!(res.status, 200);
}
