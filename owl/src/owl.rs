use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::error::OwlResult;
use crate::priority::Priority;
use crate::registry::{TaskInfo, TaskKind};
use crate::scheduler::{BoxFuture, Registry};
use crate::task::MaybeAsync;

#[derive(Clone)]
pub struct Owl {
    registry: Arc<Registry>,
    running: Arc<tokio::sync::watch::Sender<bool>>,
}

impl Owl {
    pub fn new() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> OwlBuilder {
        OwlBuilder {
            max_concurrent: 100,
        }
    }

    pub async fn set<F, Fut>(
        &self,
        name: impl Into<String>,
        interval: Duration,
        f: F,
    ) -> OwlResult<()>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let make_future: Box<dyn Fn() -> BoxFuture + Send + Sync + 'static> =
            Box::new(move || Box::pin(f()));

        self.registry
            .insert(
                name.into(),
                interval,
                TaskKind::Repeat,
                make_future,
                Priority::Medium,
                None,
                0,
                Duration::from_secs(1),
                None,
            )
            .await
    }

    pub async fn set_once<T>(
        &self,
        name: impl Into<String>,
        interval: Duration,
        f: T,
    ) -> OwlResult<()>
    where
        T: MaybeAsync,
    {
        let f = std::sync::Arc::new(std::sync::Mutex::new(Some(f)));
        let make_future: Box<dyn Fn() -> BoxFuture + Send + Sync + 'static> = Box::new(move || {
            if let Some(f) = f.lock().unwrap().take() {
                Box::new(f).into_box_future()
            } else {
                Box::pin(async {})
            }
        });

        self.registry
            .insert(
                name.into(),
                interval,
                TaskKind::Once,
                make_future,
                Priority::Medium,
                None,
                0,
                Duration::from_secs(1),
                None,
            )
            .await
    }

    pub async fn set_cron<F, Fut>(
        &self,
        name: impl Into<String>,
        cron_expr: &str,
        f: F,
    ) -> OwlResult<()>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let expr = crate::cron::CronExpr::parse(cron_expr)
            .map_err(crate::error::OwlError::DependencyNotMet)?;
        let next = expr
            .next_run_after(Instant::now())
            .ok_or_else(|| crate::error::OwlError::DependencyNotMet("no next run found".into()))?;
        let duration = next.duration_since(Instant::now());

        let make_future: Box<dyn Fn() -> BoxFuture + Send + Sync + 'static> =
            Box::new(move || Box::pin(f()));

        self.registry
            .insert(
                name.into(),
                duration,
                TaskKind::Cron,
                make_future,
                Priority::Medium,
                None,
                0,
                Duration::from_secs(1),
                None,
            )
            .await
    }

    pub fn task<F, Fut>(
        &self,
        name: impl Into<String>,
        interval: Duration,
        f: F,
    ) -> TaskBuilder<'_>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let make_future: Box<dyn Fn() -> BoxFuture + Send + Sync + 'static> =
            Box::new(move || Box::pin(f()));

        TaskBuilder {
            owl: self,
            name: name.into(),
            interval,
            f: Some(make_future),
            priority: Priority::Medium,
            group: None,
            kind: TaskKind::Repeat,
            max_retry: 0,
            retry_delay: Duration::from_secs(1),
            depends_on: None,
        }
    }

    pub async fn stop(&self, name: &str) -> OwlResult<()> {
        self.registry.remove(name).await
    }

    pub async fn pause(&self, name: &str) -> OwlResult<()> {
        self.registry.pause(name).await
    }

    pub async fn resume(&self, name: &str) -> OwlResult<()> {
        self.registry.resume(name).await
    }

    pub async fn is_paused(&self, name: &str) -> Option<bool> {
        self.registry.is_paused(name).await
    }

    pub async fn set_interval(&self, name: &str, new_interval: Duration) -> OwlResult<()> {
        self.registry.set_interval(name, new_interval).await
    }

    pub async fn is_empty(&self) -> bool {
        self.registry.is_empty().await
    }

    pub async fn count(&self) -> usize {
        self.registry.count().await
    }

    pub async fn running_count(&self) -> usize {
        self.registry.running_count().await
    }

    pub async fn list(&self) -> Vec<TaskInfo> {
        self.registry.list().await
    }

    pub async fn names(&self) -> Vec<String> {
        self.registry.names().await
    }

    pub async fn status(&self, name: &str) -> Option<TaskInfo> {
        self.registry.status(name).await
    }

    pub async fn history(&self, name: &str) -> Vec<crate::history::HistoryEntry> {
        self.registry.history(name).await
    }

    pub async fn last_run(&self, name: &str) -> Option<crate::history::HistoryEntry> {
        self.registry.last_run(name).await
    }

    pub async fn clear_history(&self, name: &str) -> OwlResult<()> {
        self.registry.clear_history(name).await
    }

    pub async fn stop_group(&self, group: &str) -> Vec<String> {
        self.registry.stop_group(group).await
    }

    pub async fn pause_group(&self, group: &str) -> OwlResult<()> {
        self.registry.pause_group(group).await
    }

    pub async fn resume_group(&self, group: &str) -> OwlResult<()> {
        self.registry.resume_group(group).await
    }

    pub async fn list_group(&self, group: &str) -> Vec<TaskInfo> {
        self.registry.list_group(group).await
    }

    pub fn shutdown(&self) {
        let _ = self.running.send(false);
    }

    pub async fn shutdown_graceful(&self) {
        let _ = self.running.send(false);
        loop {
            let running = self.registry.running_count().await;
            if running == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        self.registry.clear().await;
    }

    pub async fn shutdown_timeout(&self, timeout: Duration) -> OwlResult<()> {
        let _ = self.running.send(false);
        let deadline = Instant::now() + timeout;
        loop {
            let running = self.registry.running_count().await;
            if running == 0 {
                break;
            }
            if Instant::now() >= deadline {
                return Err(crate::error::OwlError::ShutdownTimeout);
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        self.registry.clear().await;
        Ok(())
    }
}

impl Default for Owl {
    fn default() -> Self {
        Self::new()
    }
}

pub struct OwlBuilder {
    max_concurrent: usize,
}

impl OwlBuilder {
    pub fn max_concurrent(mut self, max: usize) -> Self {
        self.max_concurrent = max;
        self
    }

    pub fn build(self) -> Owl {
        let registry = Registry::new(self.max_concurrent);
        let (running, rx) = tokio::sync::watch::channel(true);
        let running = Arc::new(running);

        let reg_clone = Arc::clone(&registry);
        let run_clone = running.clone();

        tokio::spawn(scheduler_loop(reg_clone, rx));

        Owl {
            registry,
            running: run_clone,
        }
    }
}

pub struct TaskBuilder<'a> {
    owl: &'a Owl,
    name: String,
    interval: Duration,
    f: Option<Box<dyn Fn() -> BoxFuture + Send + Sync>>,
    priority: Priority,
    group: Option<String>,
    kind: TaskKind,
    max_retry: u32,
    retry_delay: Duration,
    depends_on: Option<String>,
}

impl<'a> TaskBuilder<'a> {
    pub fn priority(mut self, p: Priority) -> Self {
        self.priority = p;
        self
    }

    pub fn group(mut self, g: &str) -> Self {
        self.group = Some(g.to_string());
        self
    }

    pub fn repeat(mut self) -> Self {
        self.kind = TaskKind::Repeat;
        self
    }

    pub fn once(mut self) -> Self {
        self.kind = TaskKind::Once;
        self
    }

    pub fn retry(mut self, max: u32) -> Self {
        self.max_retry = max;
        self
    }

    pub fn retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    pub fn depends_on(mut self, dep: &str) -> Self {
        self.depends_on = Some(dep.to_string());
        self
    }

    pub async fn spawn(self) -> OwlResult<()> {
        let make_future = self.f.unwrap();

        self.owl
            .registry
            .insert(
                self.name,
                self.interval,
                self.kind,
                make_future,
                self.priority,
                self.group,
                self.max_retry,
                self.retry_delay,
                self.depends_on,
            )
            .await
    }
}

async fn scheduler_loop(registry: Arc<Registry>, mut shutdown: tokio::sync::watch::Receiver<bool>) {
    loop {
        if !*shutdown.borrow() {
            registry.clear().await;
            break;
        }

        let due = registry.drain_due().await;
        for (name, future, _priority) in due {
            let reg = Arc::clone(&registry);
            let permit = Arc::clone(&registry.semaphore)
                .acquire_owned()
                .await
                .unwrap();
            let name_clone = name.clone();

            tokio::spawn(async move {
                let _permit = permit;
                let start = Instant::now();
                future.await;
                let duration = start.elapsed();

                let mut tasks = reg.tasks.lock().await;
                if let Some(t) = tasks.iter_mut().find(|t| t.name == name_clone) {
                    t.history.record(crate::history::HistoryEntry {
                        started_at: start,
                        finished_at: Instant::now(),
                        duration,
                        result: Ok(()),
                    });
                }
            });
        }

        let sleep_duration = registry.time_until_next().await;

        tokio::select! {
            _ = registry.notify.notified() => {}
            _ = shutdown.changed() => {}
            _ = tokio::time::sleep(sleep_duration) => {}
        }
    }
}
