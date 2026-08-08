use std::time::{Duration, Instant};

pub use crate::priority::Priority;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskStatus {
    Scheduled,
    Running,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskKind {
    Repeat,
    Once,
    Cron,
}

#[derive(Clone, Debug)]
pub struct TaskInfo {
    pub name: String,
    pub status: TaskStatus,
    pub kind: TaskKind,
    pub priority: Priority,
    pub group: Option<String>,
    pub next_run: Option<Instant>,
    pub interval: Option<Duration>,
    pub run_count: u64,
    pub last_run: Option<Instant>,
    pub last_error: Option<String>,
    pub retry_count: u32,
    pub max_retry: u32,
    pub depends_on: Option<String>,
}
