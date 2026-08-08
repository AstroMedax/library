use std::sync::Arc;

use super::protocol::{Request, Response};

pub type Next = Arc<
    dyn Fn(Request) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send + 'static>> + Send + Sync,
>;

pub type MiddlewareFn = Arc<
    dyn Fn(Request, Next) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send + 'static>> + Send + Sync,
>;

pub fn block(msg: &str) -> MiddlewareFn {
    let msg = msg.to_string();
    Arc::new(move |req: Request, _next: Next| {
        let msg = msg.clone();
        Box::pin(async move {
            println!("[middleware] blocked request ke route '{}'", req.route);
            Response::forbidden(&msg).build()
        })
    })
}

pub fn simple(f: impl Fn(Request) -> Response + Send + Sync + 'static) -> MiddlewareFn {
    Arc::new(move |req: Request, _next: Next| {
        let res = f(req);
        Box::pin(async move { res })
    })
}

pub fn custom<F, Fut>(f: F) -> MiddlewareFn
where
    F: Fn(Request, Next) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Response> + Send + 'static,
{
    Arc::new(move |req, next| Box::pin(f(req, next)))
}

pub fn logging_middleware() -> MiddlewareFn {
    Arc::new(|req: Request, next: Next| {
        Box::pin(async move {
            println!("[middleware] {} {}", req.route, String::from_utf8_lossy(&req.data));
            next(req).await
        })
    })
}

pub fn auth_middleware(allowed_routes: Vec<&str>) -> MiddlewareFn {
    let allowed: Vec<String> = allowed_routes.into_iter().map(String::from).collect();
    Arc::new(move |req: Request, next: Next| {
        let allowed = allowed.clone();
        Box::pin(async move {
            if allowed.iter().any(|r| r.as_str() == req.route.as_ref()) {
                return match req.get_header("authorization") {
                    Some(_) => next(req).await,
                    None => Response::unauthorized("missing authorization header").build(),
                };
            }
            next(req).await
        })
    })
}

pub fn timeout_middleware(duration: std::time::Duration) -> MiddlewareFn {
    Arc::new(move |req: Request, next: Next| {
        let dur = duration;
        Box::pin(async move {
            match tokio::time::timeout(dur, next(req)).await {
                Ok(res) => res,
                Err(_) => Response::internal_error("request timeout").build(),
            }
        })
    })
}

#[cfg(test)]
#[path = "tests/middleware_tests.rs"]
mod tests;
