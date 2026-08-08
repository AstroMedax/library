use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ahash::AHashMap;

use super::middleware::{MiddlewareFn, Next};
use super::protocol::{Request, Response};

pub type HandlerFn = Arc<
    dyn Fn(Request) -> Pin<Box<dyn Future<Output = Response> + Send + 'static>> + Send + Sync,
>;

pub struct Router {
    routes: AHashMap<Arc<str>, HandlerFn>,
    middlewares: Vec<MiddlewareFn>,
    /// Route-specific middleware: route_name -> list of middlewares (O(1) lookup)
    route_middlewares: AHashMap<Arc<str>, Vec<MiddlewareFn>>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            routes: AHashMap::new(),
            middlewares: Vec::new(),
            route_middlewares: AHashMap::new(),
        }
    }

    pub fn on<F, Fut>(&mut self, route: &str, handler: F) -> &mut Self
    where
        F: Fn(Request) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        let handler: HandlerFn = Arc::new(move |req| Box::pin(handler(req)));
        self.routes.insert(Arc::from(route), handler);
        self
    }

    pub fn middleware(&mut self, mw: MiddlewareFn) -> &mut Self {
        self.middlewares.push(mw);
        self
    }

    pub fn middleware_scope(&mut self, routes: &[&str], middlewares: Vec<MiddlewareFn>) -> &mut Self {
        for route in routes {
            self.route_middlewares.insert(Arc::from(*route), middlewares.clone());
        }
        self
    }

    pub fn mount(&mut self, prefix: &str, sub: &Router) {
        for (route, handler) in &sub.routes {
            let full: Arc<str> = if prefix.is_empty() {
                route.clone()
            } else if route.is_empty() {
                Arc::from(prefix)
            } else {
                Arc::from(format!(
                    "{}/{}",
                    prefix.trim_end_matches('/'),
                    route.trim_start_matches('/')
                ))
            };
            self.routes.insert(full, handler.clone());
        }
        for mw in &sub.middlewares {
            self.middlewares.push(mw.clone());
        }
        for (route, mws) in &sub.route_middlewares {
            let full: Arc<str> = if prefix.is_empty() {
                route.clone()
            } else {
                Arc::from(format!(
                    "{}/{}",
                    prefix.trim_end_matches('/'),
                    route.trim_start_matches('/')
                ))
            };
            self.route_middlewares.insert(full, mws.clone());
        }
    }

    fn build_chain(handler: HandlerFn, mws: &[MiddlewareFn]) -> Next {
        let inner: Next = Arc::new(move |req: Request| handler(req));
        if mws.is_empty() {
            return inner;
        }
        let mut chain: Next = inner;
        for mw in mws.iter().rev() {
            let next = chain.clone();
            let mw = mw.clone();
            chain = Arc::new(move |req: Request| {
                let next = next.clone();
                let mw = mw.clone();
                Box::pin(async move { mw(req, next).await })
            });
        }
        chain
    }

    pub fn handle(&self, req: Request) -> Pin<Box<dyn Future<Output = Response> + Send + 'static>> {
        let route = &req.route;
        match self.routes.get(route) {
            Some(handler) => {
                let chain = match self.route_middlewares.get(route) {
                    Some(route_mws) => Self::build_chain(handler.clone(), route_mws),
                    None => Self::build_chain(handler.clone(), &self.middlewares),
                };
                chain(req)
            }
            None => {
                let route = req.route.clone();
                Box::pin(async move { Response::not_found(&route).build() })
            }
        }
    }

    pub fn routes(&self) -> impl Iterator<Item = &str> {
        self.routes.keys().map(|s| s.as_ref())
    }

    pub fn route_count(&self) -> usize {
        self.routes.len()
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "tests/router_tests.rs"]
mod tests;
