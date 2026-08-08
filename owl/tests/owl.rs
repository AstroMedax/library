use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use owl::{Blocking, Owl, OwlError, Priority, TaskKind, TaskStatus};

// ==================== Basic Core ====================

#[tokio::test]
async fn set_and_executes_task() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("t1", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    assert!(!owl.is_empty().await);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(counter.load(Ordering::Relaxed) >= 2);
    owl.shutdown();
}

#[tokio::test]
async fn set_once_executes_once() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set_once("once1", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(counter.load(Ordering::Relaxed), 1);
    assert!(owl.is_empty().await);
    owl.shutdown();
}

#[tokio::test]
async fn stop_removes_task() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("stoppable", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(30)).await;
    owl.stop("stoppable").await.unwrap();
    assert!(owl.is_empty().await);

    let count_before = counter.load(Ordering::Relaxed);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), count_before);
    owl.shutdown();
}

#[tokio::test]
async fn duplicate_task_returns_error() {
    let owl = Owl::new();
    owl.set("dup", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    let result = owl.set("dup", Duration::from_secs(1), || async {}).await;
    assert_eq!(result, Err(OwlError::DuplicateTask("dup".into())));
    owl.shutdown();
}

#[tokio::test]
async fn stop_nonexistent_returns_error() {
    let owl = Owl::new();
    let result = owl.stop("ghost").await;
    assert_eq!(result, Err(OwlError::TaskNotFound("ghost".into())));
    owl.shutdown();
}

#[tokio::test]
async fn multiple_tasks_parallel() {
    let owl = Owl::new();
    let c1 = Arc::new(AtomicUsize::new(0));
    let c2 = Arc::new(AtomicUsize::new(0));
    let a = c1.clone();
    let b = c2.clone();

    owl.set("a", Duration::from_millis(50), move || {
        let a = a.clone();
        async move {
            a.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    owl.set("b", Duration::from_millis(50), move || {
        let b = b.clone();
        async move {
            b.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(c1.load(Ordering::Relaxed) >= 2);
    assert!(c2.load(Ordering::Relaxed) >= 2);
    owl.shutdown();
}

#[tokio::test]
async fn shutdown_stops_all() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("t", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(80)).await;
    owl.shutdown();
    let count_at_shutdown = counter.load(Ordering::Relaxed);

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(counter.load(Ordering::Relaxed) <= count_at_shutdown + 1);
}

#[tokio::test]
async fn is_empty_initial() {
    let owl = Owl::new();
    assert!(owl.is_empty().await);
    owl.shutdown();
}

#[tokio::test]
async fn error_display() {
    let err = OwlError::DuplicateTask("test".into());
    assert!(err.to_string().contains("already exists"));

    let err = OwlError::TaskNotFound("test".into());
    assert!(err.to_string().contains("not found"));

    let err = OwlError::TaskAlreadyPaused("test".into());
    assert!(err.to_string().contains("already paused"));

    let err = OwlError::TaskNotPaused("test".into());
    assert!(err.to_string().contains("not paused"));

    let err = OwlError::MaxConcurrentReached;
    assert!(err.to_string().contains("max concurrent"));

    let err = OwlError::DependencyNotMet("dep".into());
    assert!(err.to_string().contains("not met"));

    let err = OwlError::DependencyCycle(vec!["a".into(), "b".into(), "a".into()]);
    assert!(err.to_string().contains("cycle"));

    let err = OwlError::ShutdownTimeout;
    assert!(err.to_string().contains("timeout"));
}

// ==================== Pause/Resume ====================

#[tokio::test]
async fn pause_and_resume() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("pausable", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(80)).await;
    let before = counter.load(Ordering::Relaxed);
    assert!(before >= 1);

    owl.pause("pausable").await.unwrap();
    assert_eq!(owl.is_paused("pausable").await, Some(true));

    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(counter.load(Ordering::Relaxed), before);

    owl.resume("pausable").await.unwrap();
    assert_eq!(owl.is_paused("pausable").await, Some(false));

    tokio::time::sleep(Duration::from_millis(250)).await;
    assert!(counter.load(Ordering::Relaxed) > before);
    owl.shutdown();
}

#[tokio::test]
async fn pause_already_paused_errors() {
    let owl = Owl::new();
    owl.set("t", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    owl.pause("t").await.unwrap();
    let result = owl.pause("t").await;
    assert_eq!(result, Err(OwlError::TaskAlreadyPaused("t".into())));
    owl.shutdown();
}

#[tokio::test]
async fn resume_not_paused_errors() {
    let owl = Owl::new();
    owl.set("t", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    let result = owl.resume("t").await;
    assert_eq!(result, Err(OwlError::TaskNotPaused("t".into())));
    owl.shutdown();
}

#[tokio::test]
async fn pause_nonexistent_errors() {
    let owl = Owl::new();
    assert_eq!(
        owl.pause("ghost").await,
        Err(OwlError::TaskNotFound("ghost".into()))
    );
    owl.shutdown();
}

// ==================== Status / Inspection ====================

#[tokio::test]
async fn list_tasks() {
    let owl = Owl::new();
    owl.set("a", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    owl.set("b", Duration::from_secs(1), || async {})
        .await
        .unwrap();

    let names = owl.names().await;
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"a".to_string()));
    assert!(names.contains(&"b".to_string()));
    owl.shutdown();
}

#[tokio::test]
async fn status_returns_info() {
    let owl = Owl::new();
    owl.set("check", Duration::from_secs(10), || async {})
        .await
        .unwrap();

    let info = owl.status("check").await.unwrap();
    assert_eq!(info.name, "check");
    assert_eq!(info.status, TaskStatus::Scheduled);
    assert_eq!(info.kind, TaskKind::Repeat);
    assert_eq!(info.priority, Priority::Medium);
    assert_eq!(info.max_retry, 0);
    owl.shutdown();
}

#[tokio::test]
async fn count_tasks() {
    let owl = Owl::new();
    assert_eq!(owl.count().await, 0);

    owl.set("a", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    owl.set("b", Duration::from_secs(1), || async {})
        .await
        .unwrap();
    assert_eq!(owl.count().await, 2);

    owl.stop("a").await.unwrap();
    assert_eq!(owl.count().await, 1);
    owl.shutdown();
}

#[tokio::test]
async fn status_nonexistent_returns_none() {
    let owl = Owl::new();
    assert!(owl.status("nope").await.is_none());
    owl.shutdown();
}

// ==================== Dynamic Interval ====================

#[tokio::test]
async fn set_interval_changes_speed() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("adjustable", Duration::from_millis(200), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), 0);

    owl.set_interval("adjustable", Duration::from_millis(50))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(counter.load(Ordering::Relaxed) >= 1);
    owl.shutdown();
}

#[tokio::test]
async fn set_interval_nonexistent_errors() {
    let owl = Owl::new();
    assert_eq!(
        owl.set_interval("nope", Duration::from_secs(1)).await,
        Err(OwlError::TaskNotFound("nope".into()))
    );
    owl.shutdown();
}

// ==================== Groups ====================

#[tokio::test]
async fn group_operations() {
    let owl = Owl::new();
    let c1 = Arc::new(AtomicUsize::new(0));
    let c2 = Arc::new(AtomicUsize::new(0));
    let c3 = Arc::new(AtomicUsize::new(0));
    let a = c1.clone();
    let b = c2.clone();
    let d = c3.clone();

    owl.task("g1_a", Duration::from_millis(50), move || {
        let a = a.clone();
        async move {
            a.fetch_add(1, Ordering::Relaxed);
        }
    })
    .group("workers")
    .spawn()
    .await
    .unwrap();

    owl.task("g1_b", Duration::from_millis(50), move || {
        let b = b.clone();
        async move {
            b.fetch_add(1, Ordering::Relaxed);
        }
    })
    .group("workers")
    .spawn()
    .await
    .unwrap();

    owl.task("g1_c", Duration::from_millis(50), move || {
        let d = d.clone();
        async move {
            d.fetch_add(1, Ordering::Relaxed);
        }
    })
    .group("other")
    .spawn()
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(c1.load(Ordering::Relaxed) >= 1);
    assert!(c2.load(Ordering::Relaxed) >= 1);

    let members = owl.list_group("workers").await;
    assert_eq!(members.len(), 2);

    let stopped = owl.stop_group("workers").await;
    assert_eq!(stopped.len(), 2);
    assert!(stopped.contains(&"g1_a".to_string()));
    assert!(stopped.contains(&"g1_b".to_string()));

    assert!(owl.status("g1_a").await.is_none());
    assert!(owl.status("g1_c").await.is_some());
    owl.shutdown();
}

#[tokio::test]
async fn pause_and_resume_group() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();
    let c2 = counter.clone();

    owl.task("gp1", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .group("batch")
    .spawn()
    .await
    .unwrap();

    owl.task("gp2", Duration::from_millis(50), move || {
        let c2 = c2.clone();
        async move {
            c2.fetch_add(1, Ordering::Relaxed);
        }
    })
    .group("batch")
    .spawn()
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(80)).await;
    let before = counter.load(Ordering::Relaxed);
    assert!(before >= 1);

    owl.pause_group("batch").await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), before);

    owl.resume_group("batch").await.unwrap();
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert!(counter.load(Ordering::Relaxed) > before);
    owl.shutdown();
}

// ==================== History ====================

#[tokio::test]
async fn history_records_runs() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("tracked", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;

    let history = owl.history("tracked").await;
    assert!(!history.is_empty());

    let last = owl.last_run("tracked").await;
    assert!(last.is_some());
    owl.shutdown();
}

#[tokio::test]
async fn clear_history_empties_log() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("to_clear", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(!owl.history("to_clear").await.is_empty());

    owl.clear_history("to_clear").await.unwrap();
    assert!(owl.history("to_clear").await.is_empty());
    owl.shutdown();
}

#[tokio::test]
async fn history_nonexistent_empty() {
    let owl = Owl::new();
    assert!(owl.history("ghost").await.is_empty());
    assert!(owl.last_run("ghost").await.is_none());
    owl.shutdown();
}

#[tokio::test]
async fn clear_history_nonexistent_errors() {
    let owl = Owl::new();
    assert_eq!(
        owl.clear_history("ghost").await,
        Err(OwlError::TaskNotFound("ghost".into()))
    );
    owl.shutdown();
}

// ==================== TaskBuilder ====================

#[tokio::test]
async fn task_builder_with_priority() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.task("built", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .priority(Priority::High)
    .spawn()
    .await
    .unwrap();

    let info = owl.status("built").await.unwrap();
    assert_eq!(info.priority, Priority::High);

    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(counter.load(Ordering::Relaxed) >= 1);
    owl.shutdown();
}

#[tokio::test]
async fn task_builder_with_group_and_retry() {
    let owl = Owl::new();

    owl.task("retry_task", Duration::from_secs(1), || async {})
        .group("retries")
        .retry(3)
        .retry_delay(Duration::from_millis(500))
        .spawn()
        .await
        .unwrap();

    let info = owl.status("retry_task").await.unwrap();
    assert_eq!(info.group, Some("retries".to_string()));
    assert_eq!(info.max_retry, 3);
    owl.shutdown();
}

#[tokio::test]
async fn task_builder_once() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.task("once_built", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .once()
    .spawn()
    .await
    .unwrap();

    let info = owl.status("once_built").await;
    assert!(info.is_some());

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(counter.load(Ordering::Relaxed), 1);
    assert!(owl.is_empty().await);
    owl.shutdown();
}

#[tokio::test]
async fn task_builder_depends_on() {
    let owl = Owl::new();

    owl.set("first", Duration::from_secs(1), || async {})
        .await
        .unwrap();

    owl.task("second", Duration::from_secs(1), || async {})
        .depends_on("first")
        .spawn()
        .await
        .unwrap();

    let info = owl.status("second").await.unwrap();
    assert_eq!(info.depends_on, Some("first".to_string()));
    owl.shutdown();
}

#[tokio::test]
async fn task_builder_depends_on_missing() {
    let owl = Owl::new();
    let result = owl
        .task("orphan", Duration::from_secs(1), || async {})
        .depends_on("nonexistent")
        .spawn()
        .await;
    assert_eq!(
        result,
        Err(OwlError::DependencyNotMet("nonexistent".into()))
    );
    owl.shutdown();
}

// ==================== Cron ====================

#[tokio::test]
async fn cron_invalid_expr_errors() {
    let owl = Owl::new();
    let result = owl
        .set_cron("bad", "only 3 fields", || async {})
        .await;
    assert!(result.is_err());
    owl.shutdown();
}

#[tokio::test]
async fn cron_valid_expr_registers() {
    let owl = Owl::new();
    let result = owl
        .set_cron("cron_task", "* * * * *", || async {})
        .await;
    assert!(result.is_ok());

    let info = owl.status("cron_task").await.unwrap();
    assert_eq!(info.kind, TaskKind::Cron);
    owl.shutdown();
}

// ==================== Shutdown Variants ====================

#[tokio::test]
async fn shutdown_graceful_waits() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set("grace", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(80)).await;
    owl.shutdown_graceful().await;

    let count = counter.load(Ordering::Relaxed);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), count);
}

#[tokio::test]
async fn shutdown_timeout_returns_ok_when_fast() {
    let owl = Owl::new();
    owl.set("fast", Duration::from_secs(10), || async {})
        .await
        .unwrap();

    let result = owl
        .shutdown_timeout(Duration::from_secs(5))
        .await;
    assert!(result.is_ok());
}

// ==================== Concurrency Limit ====================

#[tokio::test]
async fn max_concurrent_builder() {
    let owl = Owl::builder().max_concurrent(2).build();
    assert!(owl.is_empty().await);
    owl.shutdown();
}

// ==================== Cron module ====================

#[test]
fn cron_parse_simple() {
    let expr = owl::cron::CronExpr::parse("* * * * *").unwrap();
    assert_eq!(expr.minute.len(), 60);
    assert_eq!(expr.hour.len(), 24);
}

#[test]
fn cron_parse_range() {
    let expr = owl::cron::CronExpr::parse("0-5 9-17 * * *").unwrap();
    assert_eq!(expr.minute, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(expr.hour, vec![9, 10, 11, 12, 13, 14, 15, 16, 17]);
}

#[test]
fn cron_parse_step() {
    let expr = owl::cron::CronExpr::parse("*/15 * * * *").unwrap();
    assert_eq!(expr.minute, vec![0, 15, 30, 45]);
}

#[test]
fn cron_parse_invalid_field_count() {
    assert!(owl::cron::CronExpr::parse("* * *").is_err());
    assert!(owl::cron::CronExpr::parse("* * * * * *").is_err());
}

#[test]
fn cron_parse_invalid_value() {
    assert!(owl::cron::CronExpr::parse("60 * * * *").is_err());
    assert!(owl::cron::CronExpr::parse("* 24 * * *").is_err());
}

// ==================== GroupManager ====================

#[test]
fn group_manager_add_remove() {
    let mut gm = owl::group::GroupManager::new();
    gm.add("g1", "a");
    gm.add("g1", "b");
    gm.add("g2", "c");

    assert_eq!(gm.members("g1"), vec!["a", "b"]);
    assert_eq!(gm.members("g2"), vec!["c"]);
    assert_eq!(gm.groups().len(), 2);

    gm.remove("g1", "a");
    assert_eq!(gm.members("g1"), vec!["b"]);

    gm.remove("g1", "b");
    assert!(gm.members("g1").is_empty());
    assert_eq!(gm.groups(), vec!["g2".to_string()]);
}

#[test]
fn group_manager_clear() {
    let mut gm = owl::group::GroupManager::new();
    gm.add("g1", "a");
    gm.add("g2", "b");
    gm.clear();
    assert!(gm.groups().is_empty());
}

// ==================== Priority ====================

#[test]
fn priority_ordering() {
    assert!(Priority::Critical > Priority::High);
    assert!(Priority::High > Priority::Medium);
    assert!(Priority::Medium > Priority::Low);
    assert_eq!(Priority::default(), Priority::Medium);
}

// ==================== History ====================

#[test]
fn history_log_capacity() {
    let mut log = owl::history::HistoryLog::new(3);
    for i in 0..5 {
        log.record(owl::history::HistoryEntry {
            started_at: std::time::Instant::now(),
            finished_at: std::time::Instant::now(),
            duration: std::time::Duration::from_millis(i),
            result: Ok(()),
        });
    }
    assert_eq!(log.len(), 3);
    assert_eq!(log.entries().len(), 3);
}

#[test]
fn history_log_last() {
    let mut log = owl::history::HistoryLog::new(10);
    assert!(log.last().is_none());

    log.record(owl::history::HistoryEntry {
        started_at: std::time::Instant::now(),
        finished_at: std::time::Instant::now(),
        duration: std::time::Duration::from_millis(42),
        result: Ok(()),
    });
    assert!(log.last().is_some());
}

// ==================== OwlError is std::error::Error ====================

#[test]
fn owl_error_is_std_error() {
    let err: Box<dyn std::error::Error> =
        Box::new(OwlError::DuplicateTask("test".into()));
    assert!(err.to_string().contains("already exists"));
}

// ==================== Blocking (sync set_once) ====================

#[tokio::test]
async fn set_once_blocking_executes() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set_once("sync1", Duration::from_millis(50), Blocking(move || {
        c.fetch_add(1, Ordering::Relaxed);
    }))
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), 1);
    assert!(owl.is_empty().await);
    owl.shutdown();
}

#[tokio::test]
async fn set_once_blocking_with_state() {
    let owl = Owl::new();
    let result = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let r = result.clone();

    owl.set_once(
        "sync2",
        Duration::from_millis(50),
        Blocking(move || {
            r.lock().unwrap().push("done".to_string());
        }),
    )
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(*result.lock().unwrap(), vec!["done"]);
    owl.shutdown();
}

#[tokio::test]
async fn set_once_async_still_works() {
    let owl = Owl::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    owl.set_once("async1", Duration::from_millis(50), move || {
        let c = c.clone();
        async move {
            c.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(counter.load(Ordering::Relaxed), 1);
    owl.shutdown();
}

#[tokio::test]
async fn mixed_blocking_and_async() {
    let owl = Owl::new();
    let sync_count = Arc::new(AtomicUsize::new(0));
    let async_count = Arc::new(AtomicUsize::new(0));
    let s = sync_count.clone();
    let a = async_count.clone();

    owl.set_once("sync_task", Duration::from_millis(50), Blocking(move || {
        s.fetch_add(1, Ordering::Relaxed);
    }))
    .await
    .unwrap();

    owl.set_once("async_task", Duration::from_millis(50), move || {
        let a = a.clone();
        async move {
            a.fetch_add(1, Ordering::Relaxed);
        }
    })
    .await
    .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(sync_count.load(Ordering::Relaxed), 1);
    assert_eq!(async_count.load(Ordering::Relaxed), 1);
    owl.shutdown();
}
