use std::future::Future;

use crate::scheduler::BoxFuture;

pub trait MaybeAsync: Send + Sync + 'static {
    fn into_box_future(self: Box<Self>) -> BoxFuture;
}

impl<F, Fut> MaybeAsync for F
where
    F: FnOnce() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    fn into_box_future(self: Box<Self>) -> BoxFuture {
        Box::pin((*self)())
    }
}

pub struct Blocking<F>(pub F);

impl<F: FnOnce() + Send + Sync + 'static> MaybeAsync for Blocking<F> {
    fn into_box_future(self: Box<Self>) -> BoxFuture {
        Box::pin(async move { (self.0)() })
    }
}
