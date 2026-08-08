# owl

> **Versi:** 0.4.0 | **Edition:** Rust 2024 | **Tests:** 50 pass

Library task scheduler untuk Rust. Set tugas, jalankan otomatis, lupakan.

---

## Apa Itu `owl`?

`owl` memungkinkan developer **menjadwalkan tugas async** yang jalan otomatis di background — tanpa intervensi user. Semua sudah di-set oleh developer di code.

### Analogi

```
Bayangkan owl adalah seorang asisten yang duduk di meja:

1. Kamu beri dia sticky notes berisi tugas:
   - "Bersihin cache tiap 5 menit" → tulis, tempel, dia kerja terus
   - "Ingatkan user A setelah 30 menit" → tulis, tempel, dia kerja sekali lalu buang

2. Dia hanya bekerja kalau ada sticky notes
   → Kalau meja kosong, dia diam (tidur hemat energi)

3. Kalau kamu tarik sticky note (stop) → dia berhenti kerja tugas itu

4. Kalau kamu tarik semua → dia tidur total (shutdown)
```

---

## Fitur (14 Feature)

| # | Fitur | Deskripsi |
|---|-------|-----------|
| 1 | **set / set_once** | Task berulang atau satu kali |
| 2 | **set_cron** | Jadwal berbasis cron expression (5-field) |
| 3 | **TaskBuilder** | Builder pattern untuk konfigurasi per-task |
| 4 | **Priority** | Urutan eksekusi berdasarkan prioritas |
| 5 | **Pause / Resume** | Jeda dan lanjutkan task individual |
| 6 | **Groups** | Kelompokkan task, kontrol massal |
| 7 | **History** | Catat setiap eksekusi task |
| 8 | **Dependencies** | Task bergantung pada task lain |
| 9 | **Max Concurrent** | Batasi jumlah task parallel |
| 10 | **Dynamic Interval** | Ubah interval task saat runtime |
| 11 | **Shutdown Variants** | shutdown_graceful, shutdown_timeout |
| 12 | **Error Handling** | OwlError dengan 8 varian |
| 13 | **Status Inspection** | list, names, status, count |
| 14 | **Sync & Async** | `set_once` terima closure sync (`Blocking`) dan async dalam satu API |

---

## Arsitektur

### Struktur Data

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

### Alur Scheduler

```
Developer memanggil owl.set("name", durasi, fn) atau owl.task("name", durasi, fn).priority(High).spawn()
    │
    ▼
TaskEntry ditambahkan ke registry + notify scheduler
    │
    └── Scheduler loop:
            │
            ├── drain_due() → ambil task yang next_run <= now
            │       │
            │       ├── Prioritas: Critical > High > Medium > Low
            │       ├── Dependency check: skip jika depends_on belum selesai
            │       ├── Repeat/Cron → jalan, reset next_run, simpan lagi
            │       └── Once → jalan, hapus dari registry
            │
            ├── Semaphore acquire → batasi concurrent
            ├── tokio::spawn(task) → jalanin
            ├── Record history → success/error
            │
            └── Sleep sampai task berikutnya (dynamic: time_until_next)
```

---

## API

### Membuat Owl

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

`set_once` menerima **dua jenis closure** dalam satu API — berkat trait `MaybeAsync`:

```rust
use owl::Blocking;

// ═══ ASYNC — closure return Future ═══
owl.set_once("session-expire", Duration::from_mins(20), move || {
    let s = session.clone_ref();
    async move { s.remove(|x| x == &key); }
}).await?;

// ═══ SYNC — closure biasa, bungkus dengan Blocking() ═══
owl.set_once("cleanup", Duration::from_secs(5), Blocking(move || {
    println!("Cleaning up expired sessions");
    std::fs::remove_file("/tmp/old_cache.txt").ok();
})).await?;

// ═══ MIXED ═══
owl.set_once("a", dur, Blocking(|| { counter += 1; })).await?;
owl.set_once("b", dur, || async { req.get("url").await; }).await?;
```

**Cara kerja `MaybeAsync`:**

| Pola | Tipe Closure | `MaybeAsync` |
|------|-------------|-------------|
| `\|\| async { ... }` | `FnOnce() -> impl Future` | Blanket impl |
| `Blocking(\|\| { ... })` | `Blocking<FnOnce()>` | Specific impl |

`Blocking<F>` adalah newtype wrapper — cukup ringkas, tidak perlu buat method terpisah.

### set_cron() — Cron Schedule

5-field cron expression: `minute hour day_of_month month day_of_week`

```rust
// Setiap jam 3 pagi
owl.set_cron("daily_backup", "0 3 * * *", || async {
    backup_database().await;
}).await?;

// Setiap 15 menit
owl.set_cron("health_check", "*/15 * * * *", || async {
    check_services().await;
}).await?;
```

### task() — TaskBuilder Pattern

Konfigurasi detail per-task lalu `.spawn()`.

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
| Method | Default | Deskripsi |
|--------|---------|-----------|
| `.priority(Priority)` | Medium | Low, Medium, High, Critical |
| `.group("name")` | None | Kelompokkan task |
| `.repeat()` | true | Task berulang |
| `.once()` | false | Task satu kali |
| `.retry(max)` | 0 | Jumlah retry saat gagal |
| `.retry_delay(Duration)` | 1s | Delay antar retry |
| `.depends_on("name")` | None | Task lain harus selesai dulu |
| `.spawn()` | - | Daftarkan task |

### pause() / resume()

```rust
owl.pause("cleanup").await?;
// ... task berhenti sementara ...
owl.resume("cleanup").await?;
```

### Groups — Kontrol Massal

```rust
// Daftarkan task dengan group
owl.task("worker_1", Duration::from_secs(10), || async { ... })
    .group("workers").spawn().await?;

owl.task("worker_2", Duration::from_secs(10), || async { ... })
    .group("workers").spawn().await?;

// Kontrol semua sekaligus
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

### TaskBuilder dengan Dependencies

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
// Mulai lambat
owl.set("adaptive", Duration::from_secs(60), || async { ... }).await?;

// Percepat saat load tinggi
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
| Field | Tipe |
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

// Tunggu semua task selesai
owl.shutdown_graceful().await;

// Tunggu dengan batas waktu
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
    DuplicateTask(String),        // task dengan nama sama sudah ada
    TaskNotFound(String),         // task tidak ditemukan
    TaskAlreadyPaused(String),    // task sudah di-pause
    TaskNotPaused(String),        // task belum di-pause
    MaxConcurrentReached,         // batas concurrent tercapai
    DependencyNotMet(String),     // dependency belum selesai
    DependencyCycle(Vec<String>), // dependency cycle terdeteksi
    ShutdownTimeout,              // shutdown timeout terlampaui
}
```

---

## Contoh Penggunaan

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

// Sync: cleanup file lokal
owl.set_once("local_cleanup", Duration::from_secs(300), Blocking(move || {
    let _ = std::fs::remove_dir_all("/tmp/sessions");
}));

// User logout → batalkan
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

// Pause semua workers
owl.pause_group("workers").await?;
```

### 3. Pipeline dengan Dependencies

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

// Logging (sync) — tidak perlu async
owl.set_once("audit", Duration::from_secs(10), Blocking(|| {
    println!("Audit trail: user logged in");
}));

// HTTP call (async) — butuh .await
owl.set_once("notify", Duration::from_secs(5), || async {
    reqwest::get("https://api.example.com/webhook").await.ok();
});

// Keduanya menggunakan method yang SAMA: set_once
```

---

## Thread Safety

`Owl` aman digunakan dari multiple thread/tokio task:

- `Owl` implement **`Clone`** — murah karena semua field `Arc`
- `registry` → `tokio::sync::Mutex<Vec<TaskEntry>>`
- `semaphore` → `Arc<Semaphore>` untuk batasi concurrent
- `notify` → `tokio::sync::Notify` untuk wake scheduler
- `running` → `tokio::sync::watch` untuk broadcast shutdown

### Clone & Kirim ke Function Lain

```rust
let owl = Owl::new();

// Clone untuk dikirim ke spawn
let owl2 = owl.clone();
tokio::spawn(async move {
    owl2.set("bg_task", Duration::from_secs(10), || async { ... }).await.unwrap();
});

// Clone untuk dikirim ke async function
async fn start_workers(owl: Owl) {
    owl.set("worker", Duration::from_secs(5), || async { ... }).await.unwrap();
}

start_workers(owl.clone()).await;

// Clone untuk dipakai di multiple scope
let owl_a = owl.clone();
let owl_b = owl.clone();
tokio::join!(
    async move { owl_a.set("task_a", Duration::from_secs(1), || async {}).await.unwrap(); },
    async move { owl_b.set("task_b", Duration::from_secs(1), || async {}).await.unwrap(); },
);
```

Semua clone berbagi **state yang sama** — tidak ada duplikasi data.

---

## Dependensi

| Crate | Versi | Kegunaan |
|-------|-------|----------|
| `tokio` | 1 (full) | Async runtime, spawn, channels, sync |

---

## Tests

```bash
cargo test -p owl
```

50 tests mencakup:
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
