use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{Mutex, Notify, OwnedSemaphorePermit, Semaphore};

use crate::error::{OwlError, OwlResult};
use crate::group::GroupManager;
use crate::history::{HistoryEntry, HistoryLog};
use crate::priority::Priority;
use crate::registry::{TaskInfo, TaskKind, TaskStatus};

pub(crate) type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;
pub(crate) type TaskFn = Box<dyn Fn() -> BoxFuture + Send + Sync + 'static>;

pub(crate) struct TaskEntry {
    pub name: String,
    pub interval: Duration,
    pub kind: TaskKind,
    pub next_run: Instant,
    pub make_future: TaskFn,
    pub priority: Priority,
    pub group: Option<String>,
    pub paused: bool,
    pub run_count: u64,
    pub last_run: Option<Instant>,
    pub last_error: Option<String>,
    pub retry_count: u32,
    pub max_retry: u32,
    pub retry_delay: Duration,
    pub depends_on: Option<String>,
    pub history: HistoryLog,
}

impl TaskEntry {
    pub fn to_info(&self) -> TaskInfo {
        TaskInfo {
            name: self.name.clone(),
            status: if self.paused {
                TaskStatus::Paused
            } else {
                TaskStatus::Scheduled
            },
            kind: self.kind.clone(),
            priority: self.priority,
            group: self.group.clone(),
            next_run: Some(self.next_run),
            interval: Some(self.interval),
            run_count: self.run_count,
            last_run: self.last_run,
            last_error: self.last_error.clone(),
            retry_count: self.retry_count,
            max_retry: self.max_retry,
            depends_on: self.depends_on.clone(),
        }
    }
}

pub(crate) struct Registry {
    pub tasks: Mutex<Vec<TaskEntry>>,
    pub groups: Mutex<GroupManager>,
    pub notify: Notify,
    pub semaphore: Arc<Semaphore>,
    pub max_concurrent: usize,
}

impl Registry {
    pub fn new(max_concurrent: usize) -> Arc<Self> {
        Arc::new(Self {
            tasks: Mutex::new(Vec::new()),
            groups: Mutex::new(GroupManager::new()),
            notify: Notify::new(),
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
            max_concurrent,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert(
        &self,
        name: String,
        interval: Duration,
        kind: TaskKind,
        make_future: TaskFn,
        priority: Priority,
        group: Option<String>,
        max_retry: u32,
        retry_delay: Duration,
        depends_on: Option<String>,
    ) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        if tasks.iter().any(|t| t.name == name) {
            return Err(OwlError::DuplicateTask(name));
        }

        if let Some(ref dep) = depends_on
            && !tasks.iter().any(|t| t.name == *dep)
        {
            return Err(OwlError::DependencyNotMet(dep.clone()));
        }

        if let Some(ref g) = group {
            let mut groups = self.groups.lock().await;
            groups.add(g, &name);
        }

        tasks.push(TaskEntry {
            name,
            interval,
            kind,
            next_run: Instant::now() + interval,
            make_future,
            priority,
            group,
            paused: false,
            run_count: 0,
            last_run: None,
            last_error: None,
            retry_count: 0,
            max_retry,
            retry_delay,
            depends_on,
            history: HistoryLog::new(100),
        });

        drop(tasks);
        self.notify.notify_one();
        Ok(())
    }

    pub async fn remove(&self, name: &str) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        let len_before = tasks.len();
        tasks.retain(|t| t.name != name);
        if tasks.len() == len_before {
            return Err(OwlError::TaskNotFound(name.to_string()));
        }

        let mut groups = self.groups.lock().await;
        for group_name in groups.groups() {
            groups.remove(&group_name, name);
        }

        Ok(())
    }

    pub async fn pause(&self, name: &str) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        let task = tasks.iter_mut().find(|t| t.name == name);
        match task {
            Some(t) if t.paused => Err(OwlError::TaskAlreadyPaused(name.to_string())),
            Some(t) => {
                t.paused = true;
                Ok(())
            }
            None => Err(OwlError::TaskNotFound(name.to_string())),
        }
    }

    pub async fn resume(&self, name: &str) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        let task = tasks.iter_mut().find(|t| t.name == name);
        match task {
            Some(t) if !t.paused => Err(OwlError::TaskNotPaused(name.to_string())),
            Some(t) => {
                t.paused = false;
                t.next_run = Instant::now() + t.interval;
                drop(tasks);
                self.notify.notify_one();
                Ok(())
            }
            None => Err(OwlError::TaskNotFound(name.to_string())),
        }
    }

    pub async fn is_paused(&self, name: &str) -> Option<bool> {
        let tasks = self.tasks.lock().await;
        tasks.iter().find(|t| t.name == name).map(|t| t.paused)
    }

    pub async fn set_interval(&self, name: &str, new_interval: Duration) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        let task = tasks.iter_mut().find(|t| t.name == name);
        match task {
            Some(t) => {
                t.interval = new_interval;
                t.next_run = Instant::now() + new_interval;
                drop(tasks);
                self.notify.notify_one();
                Ok(())
            }
            None => Err(OwlError::TaskNotFound(name.to_string())),
        }
    }

    pub async fn is_empty(&self) -> bool {
        self.tasks.lock().await.is_empty()
    }

    pub async fn count(&self) -> usize {
        self.tasks.lock().await.len()
    }

    pub async fn running_count(&self) -> usize {
        self.max_concurrent - self.semaphore.available_permits()
    }

    pub async fn list(&self) -> Vec<TaskInfo> {
        let tasks = self.tasks.lock().await;
        tasks.iter().map(|t| t.to_info()).collect()
    }

    pub async fn names(&self) -> Vec<String> {
        let tasks = self.tasks.lock().await;
        tasks.iter().map(|t| t.name.clone()).collect()
    }

    pub async fn status(&self, name: &str) -> Option<TaskInfo> {
        let tasks = self.tasks.lock().await;
        tasks.iter().find(|t| t.name == name).map(|t| t.to_info())
    }

    pub async fn history(&self, name: &str) -> Vec<HistoryEntry> {
        let tasks = self.tasks.lock().await;
        tasks
            .iter()
            .find(|t| t.name == name)
            .map(|t| t.history.entries().to_vec())
            .unwrap_or_default()
    }

    pub async fn last_run(&self, name: &str) -> Option<HistoryEntry> {
        let tasks = self.tasks.lock().await;
        tasks
            .iter()
            .find(|t| t.name == name)
            .and_then(|t| t.history.last().cloned())
    }

    pub async fn clear_history(&self, name: &str) -> OwlResult<()> {
        let mut tasks = self.tasks.lock().await;
        let task = tasks.iter_mut().find(|t| t.name == name);
        match task {
            Some(t) => {
                t.history.clear();
                Ok(())
            }
            None => Err(OwlError::TaskNotFound(name.to_string())),
        }
    }

    pub async fn stop_group(&self, group: &str) -> Vec<String> {
        let names = {
            let groups = self.groups.lock().await;
            groups.members(group)
        };

        let mut stopped = Vec::new();
        let mut tasks = self.tasks.lock().await;
        for name in &names {
            let len_before = tasks.len();
            tasks.retain(|t| t.name != *name);
            if tasks.len() < len_before {
                stopped.push(name.clone());
            }
        }

        let mut groups = self.groups.lock().await;
        groups.clear();

        stopped
    }

    pub async fn pause_group(&self, group: &str) -> OwlResult<()> {
        let names = {
            let groups = self.groups.lock().await;
            groups.members(group)
        };

        let mut tasks = self.tasks.lock().await;
        for name in &names {
            if let Some(t) = tasks.iter_mut().find(|t| t.name == *name) {
                t.paused = true;
            }
        }
        Ok(())
    }

    pub async fn resume_group(&self, group: &str) -> OwlResult<()> {
        let names = {
            let groups = self.groups.lock().await;
            groups.members(group)
        };

        let mut tasks = self.tasks.lock().await;
        for name in &names {
            if let Some(t) = tasks.iter_mut().find(|t| t.name == *name) {
                t.paused = false;
                t.next_run = Instant::now() + t.interval;
            }
        }
        drop(tasks);
        self.notify.notify_one();
        Ok(())
    }

    pub async fn list_group(&self, group: &str) -> Vec<TaskInfo> {
        let names = {
            let groups = self.groups.lock().await;
            groups.members(group)
        };

        let tasks = self.tasks.lock().await;
        tasks
            .iter()
            .filter(|t| names.contains(&t.name))
            .map(|t| t.to_info())
            .collect()
    }

    pub async fn drain_due(&self) -> Vec<(String, BoxFuture, Priority)> {
        let mut tasks = self.tasks.lock().await;
        let now = Instant::now();
        let mut result = Vec::new();

        let mut i = 0;
        while i < tasks.len() {
            if tasks[i].paused {
                i += 1;
                continue;
            }

            if tasks[i].next_run <= now {
                let dep_met = if let Some(ref dep) = tasks[i].depends_on {
                    !tasks.iter().any(|t| t.name == *dep)
                } else {
                    true
                };

                if !dep_met {
                    i += 1;
                    continue;
                }

                let mut entry = tasks.swap_remove(i);
                let future = (entry.make_future)();
                let name = entry.name.clone();
                let priority = entry.priority;
                entry.run_count += 1;
                entry.last_run = Some(now);

                match entry.kind {
                    TaskKind::Repeat | TaskKind::Cron => {
                        entry.next_run = now + entry.interval;
                        entry.retry_count = 0;
                        tasks.push(entry);
                    }
                    TaskKind::Once => {}
                }

                result.push((name, future, priority));
            } else {
                i += 1;
            }
        }

        result.sort_by_key(|b| std::cmp::Reverse(b.2));
        result
    }

    pub async fn time_until_next(&self) -> Duration {
        let tasks = self.tasks.lock().await;
        let now = Instant::now();

        tasks
            .iter()
            .filter(|t| !t.paused)
            .map(|t| {
                if t.next_run <= now {
                    Duration::ZERO
                } else {
                    t.next_run.duration_since(now)
                }
            })
            .min()
            .unwrap_or(Duration::from_secs(3600))
    }

    pub async fn clear(&self) {
        self.tasks.lock().await.clear();
        self.groups.lock().await.clear();
    }
}
