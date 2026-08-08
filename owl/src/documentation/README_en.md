# owl

> **Version:** 0.4.0 | **Edition:** Rust 2024 | **Tests:** 50 pass

Async task scheduler library for Rust. Set tasks, run automatically, forget.

---

## What is `owl`?

`owl` lets developers **schedule async tasks** that run automatically in the background — no user interaction needed. Everything is configured by the developer in code.

### Analogy

```
Think of owl as an assistant sitting at a desk:

1. You give them sticky notes with tasks:
   - "Clean cache every 5 minutes" → write, pin, they keep working
   - "Remind user A after 30 minutes" → write, pin, they work once then discard

2. They only work if there are sticky notes
   → If the desk is empty, they sleep (energy efficient)

3. If you pull a sticky note (stop) → they stop that task

4. If you pull all notes → they sleep permanently (shutdown)
```

---

## Features (14 Features)

| # | Feature | Description |
|---|---------|-------------|
| 1 | **set / set_once** | Recurring or one-shot task |
| 2 | **set_cron** | Cron expression-based schedule (5-field) |
| 3 | **TaskBuilder** | Builder pattern for per-task configuration |
| 4 | **Priority** | Execution ordering by priority |
| 5 | **Pause / Resume** | Pause and resume individual tasks |
| 6 | **Groups** | Group tasks for mass control |
| 7 | **History** | Record every task execution |
| 8 | **Dependencies** | Tasks that depend on other tasks |
| 9 | **Max Concurrent** | Limit parallel task count |
| 10 | **Dynamic Interval** | Change task interval at runtime |
| 11 | **Shutdown Variants** | shutdown_graceful, shutdown_timeout |
| 12 | **Error Handling** | OwlError with 8 variants |
| 13 | **Status Inspection** | list, names, status, count |
| 14 | **Sync & Async** | `set_once` accepts both sync (`Blocking`) and async closures in one API |

---

## Architecture

### Data Structure

```
Owl
  ├── registry: Arc<Registry>
  │               │
  │               ├── tasks: Mutex<Vec<TaskEntry>>
  │               │     └── TaskEntry { name, interval, kind, next_run, make_future,
  │               │                     priority, group, paused, history, retry, depends_on }
  │               │
  │               ├── groups: Mutex<GroupManager>
  │               ├── semaphore: Arc<Semaphore>  (max concurrent)
  │               └── notify: Notify             (wake scheduler)
  │
  ├── running: Arc<watch::Sender<bool>>
  │
  └── background: tokio::spawn → scheduler_loop
```

### Scheduler Flow

```
Developer calls owl.set("name", duration, fn) or owl.task("name", duration, fn).priority(High).spawn()
    │
    ▼
TaskEntry added to registry + notify scheduler
    │
    └── Scheduler loop:
            │
            ├── drain_due() → take tasks where next_run <= now
            │       │
            │       ├── Priority: Critical > High > Medium > Low
            │       ├── Dependency check: skip if depends_on not finished
            │       ├── Repeat/Cron → run, reset next_run, keep in registry
            │       └── Once → run, remove from registry
            │
            ├── Semaphore acquire → limit concurrency
            ├── tokio::spawn(task) → execute
            ├── Record history → success/error
            │
            └── Sleep until next task (dynamic: time_until_next)
```

---

## API

### Creating an Owl

```rust
use owl::Owl;

// Default: max 100 concurrent
let owl = Owl::new();

// Custom concurrency
let owl = Owl::builder().max_concurrent(50).build();
```

### set() — Repeat Task

```rust
owl.set("cleanup", Duration::from_secs(300), || async {
    clean_expired_cache().await;
}).await?;
```

### set_once() — One-Shot Task (Sync & Async)

`set_once` accepts **two closure types** in a single API — powered by the `MaybeAsync` trait:

```rust
use owl::Blocking;

// ═══ ASYNC — closure returns a Future ═══
owl.set_once("session-expire", Duration::from_mins(20), move || {
    let s = session.clone_ref();
    async move { s.remove(|x| x == &key); }
}).await?;

// ═══ SYNC — plain closure, wrap with Blocking() ═══
owl.set_once("cleanup", Duration::from_secs(5), Blocking(move || {
    println!("Cleaning up expired sessions");
    std::fs::remove_file("/tmp/old_cache.txt").ok();
})).await?;

// ═══ MIXED ═══
owl.set_once("a", dur, Blocking(|| { counter += 1; })).await?;
owl.set_once("b", dur, || async { req.get("url").await; }).await?;
```

**How `MaybeAsync` works:**

| Pattern | Closure Type | `MaybeAsync` |
|---------|-------------|-------------|
| `\|\| async { ... }` | `FnOnce() -> impl Future` | Blanket impl |
| `Blocking(\|\| { ... })` | `Blocking<FnOnce()>` | Specific impl |

`Blocking<F>` is a newtype wrapper — concise, no separate method needed.

### set_cron() — Cron Schedule

5-field cron expression: `minute hour day_of_month month day_of_week`

```rust
// Every day at 3 AM
owl.set_cron("daily_backup", "0 3 * * *", || async {
    backup_database().await;
}).await?;

// Every 15 minutes
owl.set_cron("health_check", "*/15 * * * *", || async {
    check_services().await;
}).await?;
```

### task() — TaskBuilder Pattern

Configure per-task details then `.spawn()`.

```rust
owl.task("critical_job", Duration::from_secs(60), || async {
    process_payment().await;
})
.priority(Priority::Critical)
.retry(3)
.retry_delay(Duration::from_secs(5))
.group("payments")
.spawn()
.await?;
```

**TaskBuilder Methods:**
| Method | Default | Description |
|--------|---------|-------------|
| `.priority(Priority)` | Medium | Low, Medium, High, Critical |
| `.group("name")` | None | Group tasks together |
| `.repeat()` | true | Recurring task |
| `.once()` | false | One-shot task |
| `.retry(max)` | 0 | Retry count on failure |
| `.retry_delay(Duration)` | 1s | Delay between retries |
| `.depends_on("name")` | None | Wait for another task first |
| `.spawn()` | - | Register the task |

### pause() / resume()

```rust
owl.pause("cleanup").await?;
// ... task paused ...
owl.resume("cleanup").await?;
```

### Groups — Mass Control

```rust
// Register tasks with a group
owl.task("worker_1", Duration::from_secs(10), || async { ... })
    .group("workers").spawn().await?;

owl.task("worker_2", Duration::from_secs(10), || async { ... })
    .group("workers").spawn().await?;

// Control all at once
owl.pause_group("workers").await?;
owl.resume_group("workers").await?;
let members = owl.list_group("workers").await;
let stopped = owl.stop_group("workers").await;
```

### History

```rust
let entries = owl.history("cleanup").await;
let last = owl.last_run("cleanup").await;
owl.clear_history("cleanup").await?;
```

### Dependencies

```rust
owl.set("schema", Duration::from_secs(1), || async {
    create_schema().await;
}).await?;

owl.task("seed", Duration::from_secs(1), || async {
    seed_data().await;
})
.depends_on("schema")
.once()
.spawn()
.await?;
```

### Dynamic Interval

```rust
// Start slow
owl.set("adaptive", Duration::from_secs(60), || async { ... }).await?;

// Speed up under load
owl.set_interval("adaptive", Duration::from_secs(5)).await?;
```

### Status Inspection

```rust
let count = owl.count().await;
let names = owl.names().await;
let info = owl.status("cleanup").await;     // Option<TaskInfo>
let running = owl.running_count().await;
let tasks = owl.list().await;
```

**TaskInfo Fields:**
| Field | Type |
|-------|------|
| `name` | String |
| `status` | TaskStatus (Scheduled / Running / Paused) |
| `kind` | TaskKind (Repeat / Once / Cron) |
| `priority` | Priority |
| `group` | Option\<String\> |
| `next_run` | Option\<Instant\> |
| `interval` | Option\<Duration\> |
| `run_count` | u64 |
| `last_run` | Option\<Instant\> |
| `last_error` | Option\<String\> |
| `retry_count` | u32 |
| `max_retry` | u32 |
| `depends_on` | Option\<String\> |

### Shutdown Variants

```rust
// Instant — clear & stop
owl.shutdown();

// Wait for all tasks to finish
owl.shutdown_graceful().await;

// Wait with timeout
match owl.shutdown_timeout(Duration::from_secs(10)).await {
    Ok(()) => println!("All tasks finished"),
    Err(OwlError::ShutdownTimeout) => println!("Timeout! Some tasks still running"),
    _ => {}
}
```

---

## Error Handling

### OwlError

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwlError {
    DuplicateTask(String),        // task with same name already exists
    TaskNotFound(String),         // task not found
    TaskAlreadyPaused(String),    // task already paused
    TaskNotPaused(String),        // task not paused
    MaxConcurrentReached,         // max concurrent tasks reached
    DependencyNotMet(String),     // dependency not met
    DependencyCycle(Vec<String>), // dependency cycle detected
    ShutdownTimeout,              // shutdown timeout exceeded
}
```

---

## Usage Examples

### 1. Session Cleanup per User (Sync & Async)

```rust
use owl::Blocking;

let owl = Owl::new();
let user_id = "user_abc123";

// Async: session expiry timer
owl.set_once(user_id, Duration::from_secs(1800), move || {
    let uid = user_id.to_string();
    async move {
        println!("Session {} expired", uid);
    }
}).await?;

// Sync: local file cleanup
owl.set_once("local_cleanup", Duration::from_secs(300), Blocking(move || {
    let _ = std::fs::remove_dir_all("/tmp/sessions");
}));

// User logs out → cancel
owl.stop(user_id).await?;
```

### 2. Worker Pool

```rust
let owl = Owl::new();

for i in 0..5 {
    let name = format!("worker_{}", i);
    owl.task(name, Duration::from_secs(10), || async {
        process_queue_item().await;
    })
    .group("workers")
    .priority(Priority::High)
    .spawn()
    .await?;
}

// Pause all workers
owl.pause_group("workers").await?;
```

### 3. Pipeline with Dependencies

```rust
owl.set("migrate", Duration::from_secs(1), || async {
    run_migrations().await;
}).await?;

owl.task("seed", Duration::from_secs(1), || async {
    seed_database().await;
}).depends_on("migrate").once().spawn().await?;

owl.task("verify", Duration::from_secs(1), || async {
    verify_data().await;
}).depends_on("seed").once().spawn().await?;
```

### 4. Mixed Sync & Async Tasks

```rust
use owl::Blocking;

// Logging (sync) — no async needed
owl.set_once("audit", Duration::from_secs(10), Blocking(|| {
    println!("Audit trail: user logged in");
}));

// HTTP call (async) — needs .await
owl.set_once("notify", Duration::from_secs(5), || async {
    reqwest::get("https://api.example.com/webhook").await.ok();
});

// Both use the SAME method: set_once
```

---

## Thread Safety

`Owl` is safe to use from multiple threads/tokio tasks:

- `Owl` implements **`Clone`** — cheap since all fields are `Arc`
- `registry` → `tokio::sync::Mutex<Vec<TaskEntry>>`
- `semaphore` → `Arc<Semaphore>` for concurrency limiting
- `notify` → `tokio::sync::Notify` for waking scheduler
- `running` → `tokio::sync::watch` for broadcast shutdown

### Clone & Pass to Other Functions

```rust
let owl = Owl::new();

// Clone to send into spawn
let owl2 = owl.clone();
tokio::spawn(async move {
    owl2.set("bg_task", Duration::from_secs(10), || async { ... }).await.unwrap();
});

// Clone to pass into async functions
async fn start_workers(owl: Owl) {
    owl.set("worker", Duration::from_secs(5), || async { ... }).await.unwrap();
}

start_workers(owl.clone()).await;

// Clone for use in multiple scopes
let owl_a = owl.clone();
let owl_b = owl.clone();
tokio::join!(
    async move { owl_a.set("task_a", Duration::from_secs(1), || async {}).await.unwrap(); },
    async move { owl_b.set("task_b", Duration::from_secs(1), || async {}).await.unwrap(); },
);
```

All clones share the **same state** — no data duplication.

---

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tokio` | 1 (full) | Async runtime, spawn, channels, sync |

---

## Tests

```bash
cargo test -p owl
```

50 tests covering:
- Core: set, set_once, stop, duplicate error, not found error, parallel, shutdown, is_empty, error display
- **Blocking (Sync):** set_once_blocking_executes, set_once_blocking_with_state, set_once_async_still_works, mixed_blocking_and_async
- Pause/Resume: pause, resume, double-pause, not-paused, nonexistent
- Status: list, names, count, status, nonexistent
- Dynamic: set_interval, nonexistent
- Groups: group_operations, pause/resume_group, list_group
- History: records, clear, nonexistent
- TaskBuilder: priority, group+retry, once, depends_on, depends_on_missing
- Cron: invalid expr, valid expr, parse (simple, range, step, invalid)
- Shutdown: graceful, timeout
- Concurrency: max_concurrent builder
- Unit: GroupManager, Priority ordering, HistoryLog capacity
