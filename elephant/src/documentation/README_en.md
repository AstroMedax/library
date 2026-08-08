# elephant

> **Version:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 207+ pass | **Compile-Time Safety**

Thread-safe shared state library for Rust with **compile-time access control** (typestate pattern). 17 thread-safe data types using `Arc<parking_lot::RwLock<...>>` — never poisons, no runtime access checks.

---

## Table of Contents

- [What is elephant?](#what-is-elephant)
- [Installation](#installation)
- [Architecture](#architecture)
- [Compile-Time Safety (Typestate)](#compile-time-safety-typestate)
- [Types — 17 Types](#types--17-types)
  - [1. ElepVec\<T, R\> — Thread-Safe Vec](#1-elepvect-r--thread-safe-vec)
  - [2. ElepMap\<K, V, R\> — Thread-Safe HashMap](#2-elepmapk-v-r--thread-safe-hashmap)
  - [3. ElepString\<R\> — Thread-Safe String](#3-elepstringr--thread-safe-string)
  - [4. ElepValue\<R\> — Thread-Safe JSON Value](#4-elepvaluer--thread-safe-json-value)
  - [5. ElepQueue\<T, R\> — FIFO Queue](#5-elepqueuet-r--fifo-queue)
  - [6. ElepStack\<T, R\> — LIFO Stack](#6-elepstackt-r--lifo-stack)
  - [7. ElepBiMap\<K, V, R\> — Bidirectional Map](#7-elepbimapk-v-r--bidirectional-map)
  - [8. ElepMultiMap\<K, V, R\> — Multi-Value Map](#8-elepmultimapk-v-r--multi-value-map)
  - [9. ElepRingBuf\<T, R\> — Circular Buffer](#9-elepringbuft-r--circular-buffer)
  - [10. ElepPriorityQueue\<T, R\> — Priority Queue (Min-Heap)](#10-eleppriorityqueuet-r--priority-queue-min-heap)
  - [11. ElepLazy\<T, R\> — Lazy Initialized Value](#11-eleplazyt-r--lazy-initialized-value)
  - [12. ElepCache\<K, V, R\> — Time-based Cache](#12-elepcachek-v-r--time-based-cache)
  - [13. ElepCounter\<R\> — Atomic Counter](#13-elepcounterr--atomic-counter)
  - [14. ElepThrottle\<R\> — Rate Limiter](#14-elepthrottler--rate-limiter)
  - [15. ElepMeter\<R\> — Metrics Collector](#15-elepmeterr--metrics-collector)
  - [16. ElepLatch\<R\> — Countdown Latch](#16-eleplatchr--countdown-latch)
  - [17. ElepPubSub\<T, R\> — Publisher/Subscriber](#17-eleppubsubt-r--publishersubscriber)
- [clone_ref() — Sharing a Handle](#clone_ref--sharing-a-handle)
- [Timeout](#timeout)
- [Error Handling](#error-handling)
- [Stats & Audit](#stats--audit)
- [Feature Flags](#feature-flags)
- [Example: Multi-Thread Server](#example-multi-thread-server)
- [Dependencies](#dependencies)
- [Tests](#tests)

---

## What is elephant?

`elephant` solves Rust's fundamental problem: **how to share mutable data across threads safely?**

Rust's borrow checker forbids two threads from accessing the same data simultaneously. This prevents race conditions, but makes certain patterns hard. `elephant` provides an abstraction over `parking_lot::RwLock` that makes sharing data across threads **easy and compile-time safe**.

### The Problem

Without `elephant`, you write:

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let data = Arc::new(RwLock::new(Vec::new()));
let data_clone = data.clone();

thread::spawn(move || {
    let mut lock = data_clone.write().unwrap();  // can panic if poisoned
    lock.push(42);
    // forget to drop lock? deadlock.
});
```

**Problems:** Every access needs manual `write().unwrap()` or `read().unwrap()`. Forget `.unwrap()` on a poisoned lock? Your program panics. Forget to drop the guard? Deadlock. Need a timeout? Implement it yourself with `park_timeout`.

With `elephant`:

```rust
use elephant::{ElepVec, ElepAdmin};
use std::thread;

let data: ElepVec<i32, ElepAdmin> = ElepVec::new();
let data_clone = data.clone_ref();

thread::spawn(move || {
    data_clone.push(42);  // automatic lock/unlock
    // no worry about poisoned locks — parking_lot never poisons
});
```

### Key Differences

| Aspect | `Arc<RwLock<T>>` manual | elephant |
|--------|-------------------------|----------|
| Lock management | Manual (`write()`, `read()`) | Automatic per method |
| Poison | Can panic | Never (parking_lot) |
| Access control | Runtime check or trust | **Compile-time** (typestate) |
| Timeout | Must implement yourself | Built-in `*_timeout()` methods |
| Thread safety | Must remember `Send + Sync` | Guaranteed by type system |
| Ready types | Basic Vec, HashMap, String | 17 specialized types |

---

## Installation

```toml
# Cargo.toml
[dependencies]
elephant = { path = "library/elephant" }
```

For `ElepValue`:

```toml
elephant = { path = "library/elephant", features = ["serde"] }
```

```rust
use elephant::{
    ElepVec, ElepMap, ElepString, ElepValue,
    ElepQueue, ElepStack, ElepBiMap, ElepMultiMap,
    ElepRingBuf, ElepPriorityQueue, ElepLazy, ElepCache,
    ElepCounter, ElepThrottle, ElepMeter, ElepLatch, ElepPubSub,
    ElepRead, ElepReadWrite, ElepAdmin,
};
```

---

## Architecture

### Internal Structure

Every type shares the same pattern:

```
ElepVec<i32, ElepAdmin>
    │
    ├── inner: Arc<RwLock<Vec<i32>>>
    │              │
    │              └── Actual data: [1, 2, 3, 4, 5]
    │
    ├── security: Arc<ElepSecurityConfig>
    │              ├── role: ElepRole
    │              ├── audit: Option<ElepAuditLog>
    │              ├── timeout: Duration
    │              └── stats: Arc<ElepStats>
    │
    └── _role: PhantomData<R>   ← zero-cost at runtime!
```

**Design keys:**

- **`Arc`** — reference counting. Multiple threads can hold handles to the same data. When all handles are dropped, data is deallocated.
- **`RwLock`** — Read-Write Lock. Many readers can access simultaneously, but a writer must wait for all readers to finish. Far more efficient than `Mutex` for read-heavy workloads.
- **`PhantomData<R>`** — a "ghost" type that exists only at compile-time. Adds zero bytes to the struct. This is what enables typestate — the compiler can distinguish `ElepVec<i32, ElepRead>` from `ElepVec<i32, ElepAdmin>` with zero runtime cost.

### Lock Flow

When you call a method like `v.push(1)`:

```
Thread A calls v.push(1)
    │
    ▼
RwLock.write() called
    │
    ├── Lock available? ──Yes──→ Get write lock → push(1) → drop lock
    │
    └── Lock held? ──Yes──→ Thread A parked (sleep via futex)
                                │
                                └── Thread B done → wake Thread A
                                    │
                                    └── Thread A gets lock → push(1)
```

### Timeout Mechanism

Uses `std::thread::scope` + `thread::park_timeout` — **no spinning**, **no CPU waste**:

```
v.push_timeout(42, Duration::from_millis(100))
    │
    ├── 1. Spawn scoped thread
    │       New thread: get lock → push(42) → signal done
    │
    └── 2. Main thread: park_timeout(100ms)
            │
            ├── Signal before timeout? → Ok(())
            └── Timeout? → Err(ElepError::LockTimeout)
```

**Advantages:**
- Main thread **never spins** — sleeps at futex. CPU usage = 0% while waiting.
- `thread::scope` guarantees spawned threads are joined — no thread leak.
- No `tokio` or async runtime needed — works in plain sync context.

---

## Compile-Time Safety (Typestate)

### The Concept

`R` in `ElepVec<T, R>` determines the **access level**. The compiler checks whether a method can be called based on `R`. If not allowed, **compile error** — not a runtime panic.

This is the **typestate pattern**: "state" (here, access level) is encoded as a type, so the compiler can verify it at compile time.

### 3 Access Levels

```
                     ┌──────────────────────────────────────┐
                     │              Access                  │
     ┌───────────────┼──────────┬──────────┬───────────────┤
     │ Level         │  Read    │  Write   │  Admin        │
     ├───────────────┼──────────┼──────────┼───────────────┤
     │ ElepRead      │    ✅    │    ❌    │    ❌         │
     │ ElepReadWrite │    ✅    │    ✅    │    ❌         │
     │ ElepAdmin     │    ✅    │    ✅    │    ✅         │
     └───────────────┴──────────┴──────────┴───────────────┘
```

### Trait Hierarchy

```
ElepCanRead          ElepCanWrite         ElepCanAdmin
  │                    │                    │
  ├── ElepRead         ├── ElepReadWrite    └── ElepAdmin
  ├── ElepReadWrite    └── ElepAdmin
  └── ElepAdmin
```

- `ElepCanRead` — implemented for ElepRead, ElepReadWrite, ElepAdmin
- `ElepCanWrite` — implemented for ElepReadWrite, ElepAdmin
- `ElepCanAdmin` — implemented for ElepAdmin only

### Compile Error Example

```rust
let v: ElepVec<i32, ElepRead> = ElepVec::readonly();
v.push(1);  // ❌ COMPILE ERROR:
            // method `push` not found for struct `ElepVec<i32, ElepRead>`
            // the trait `ElepCanWrite` is not implemented for `ElepRead`
```

The compiler explicitly tells you that `ElepRead` cannot call `push`. There is **no way to bypass this** — not even with `unsafe`. You literally cannot call `push` on `ElepVec<T, ElepRead>`.

### Default Role

If you don't specify a role, the default is `ElepAdmin` (full access):

```rust
let v: ElepVec<i32> = ElepVec::new();  // default ElepAdmin
v.push(1);   // ✅
v.clear();   // ✅

let v2: ElepVec<i32, ElepRead> = ElepVec::readonly();  // explicit ElepRead
v2.len();    // ✅
// v2.push(1);  // ❌ would not compile
```

---

## Types — 17 Types

Each type section below follows the same structure:
1. **Problem** — what real-world issue does this type solve?
2. **Without elephant** — how to do it using raw `Arc<RwLock<...>>` and why that's painful
3. **With elephant** — the clean elephant approach
4. **When to use / When not**
5. **Method tables**

---

### 1. ElepVec\<T, R\> — Thread-Safe Vec

**Problem:** You have a list of items that multiple threads need to read and write concurrently — for example, a list of active WebSocket connections, a log buffer shared by worker threads, or a task list displayed to multiple users. In Rust, you cannot just put a `Vec` in an `Arc` and share it. You need a `Vec` behind a lock.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let sessions: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));

// Thread 1: add a session
let t1_sessions = sessions.clone();
let t1 = thread::spawn(move || {
    let mut guard = t1_sessions.write().unwrap();
    guard.push("session-1".into());
    // Must remember to unwrap() — if lock is poisoned, panic!
    // If guard is not dropped before another write attempt, deadlock.
});

// Thread 2: read sessions
let t2_sessions = sessions.clone();
let t2 = thread::spawn(move || {
    // Must hold read lock
    let guard = t2_sessions.read().unwrap();
    println!("Sessions: {:?}", *guard);
    // Read lock released when guard drops — but if we forget, deadlock.
});

t1.join().unwrap();
t2.join().unwrap();
```

**Pain points:**
- Every access needs `.write().unwrap()` or `.read().unwrap()` — **boilerplate**.
- Forget `.unwrap()` on a `std` RwLock and the lock is **poisoned**? One panic corrupts everything.
- Forget to **drop the guard** (e.g., early return without explicit drop)? **Deadlock**.
- No built-in timeout — if the lock is held for 30 seconds, your thread waits forever.
- No access control — every handle has full read/write access. Cannot restrict a thread to read-only.
- No stats — you have no idea how many reads/writes happened.

#### With elephant

```rust
use elephant::{ElepVec, ElepReadWrite, ElepRead};
use std::thread;

// Create a read-write vector
let sessions: ElepVec<String, ElepReadWrite> = ElepVec::readwrite();

// Thread 1: add a session — no lock management, no unwrap
let t1 = {
    let s = sessions.clone_ref();
    thread::spawn(move || {
        s.push("session-1".into());  // ✅ lock handled internally
        // No unwrap needed. No deadlock risk from forgotten drops.
    })
};

// Thread 2: read-only access
let reader: ElepVec<String, ElepRead> = ElepVec::readonly();
let t2 = thread::spawn(move || {
    println!("Len: {}", reader.len());  // ✅ safe, no lock management
});

t1.join().unwrap();
t2.join().unwrap();

println!("Stats — reads: {}, writes: {}", sessions.stats_reads(), sessions.stats_writes());
```

**Why better:**
- No `.write().unwrap()` — lock acquisition and release is handled **automatically** inside each method.
- **parking_lot** never poisons — no panic risk from poisoned locks.
- `clone_ref()` shares the **same** data (increments Arc counter), but you can create handles with **different access levels**.
- Built-in **stats** — `stats_reads()`, `stats_writes()`, `stats_errors()`.
- **Timeout** versions of every method — `push_timeout()`, `len_timeout()`, etc.

#### Step-by-step code explanation

```rust
// 1. Create a read-write vector of i32
let v: ElepVec<i32, ElepReadWrite> = ElepVec::readwrite();
```
This creates a new `ElepVec` with `ElepReadWrite` access level. Internally, it allocates an `Arc<RwLock<Vec<i32>>>`. No data is cloned when you share this — only the Arc counter is incremented.

```rust
// 2. Push items — no lock management
v.push(10);
v.push(20);
v.push(30);
```
Each `push()` call:
1. Acquires a **write lock** on the internal RwLock
2. Calls `Vec::push()` on the underlying vector
3. **Drops the lock** automatically when the method returns

If another thread holds the write lock, this thread **sleeps** (via futex) until the lock is available. No busy-waiting.

```rust
// 3. Read items
println!("First: {:?}", v.get(0));   // Output: Some(10)
println!("Total: {}", v.len());      // Output: 3
```
`get(0)` acquires a **read lock**, clones the element at index 0, drops the lock, and returns `Some(10)`. Multiple threads can call `get()` simultaneously because they only acquire read locks.

```rust
// 4. Find and update
let found = v.find(|x| *x == 20);
// Output: found = Some(20)

v.update(|x| *x == 20, |_| 25);
// Output: v = [10, 25, 30]
```
`find()` iterates the vector under a read lock, returning the first matching element. `update()` acquires a write lock, finds the first element matching the predicate, and transforms it. Returns `true` if an element was updated.

```rust
// 5. Remove by predicate
let removed = v.remove(|x| *x == 10);
// Output: removed = Some(10), v = [25, 30]
```
`remove()` acquires a write lock, finds the first matching element, removes it, and returns it. If no match, returns `None`.

```rust
// 6. Share across threads
let v2 = v.clone_ref();  // cheap — only increments Arc counter
thread::spawn(move || {
    v2.push(40);
}).join().unwrap();
println!("New len: {}", v.len());  // Output: 4 (shared state!)
```
`clone_ref()` creates a new handle to the **same** data. It does **not** clone the vector. The new handle can be sent to another thread. Any mutation through one handle is visible through all handles.

```rust
// 7. Stats tracking
println!("Reads: {}", v.stats_reads());   // tracks every read operation
println!("Writes: {}", v.stats_writes()); // tracks every write operation
```

#### When to use
- Multiple threads need to read/write an ordered list
- Session lists, log buffers, shared task lists
- Order matters (elements have indices)
- Frequent appends and occasional removes from the middle

#### When NOT to use
- Need FIFO behavior → use `ElepQueue`
- Need LIFO behavior → use `ElepStack`
- Need unique values → use a `HashSet` or `ElepMap<K, ()>`
- Need priority ordering → use `ElepPriorityQueue`

#### Methods

**READ (all roles — ElepRead, ElepReadWrite, ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `len()` | Number of elements | `usize` |
| `is_empty()` | Check if empty | `bool` |
| `get(i)` | Get element at index `i` | `Option<T>` |
| `get_all()` | Clone entire contents | `Vec<T>` |
| `to_vec()` | Clone entire contents (alias) | `Vec<T>` |
| `find(pred)` | Find first element matching predicate | `Option<T>` |
| `find_index(pred)` | Find index of first match | `Option<usize>` |
| `contains(pred)` | Check if any element matches | `bool` |
| `for_each(f)` | Iterate all elements, call `f` on each | `()` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `push(item)` | Add item to end | `()` |
| `insert(i, item)` | Insert item at index `i` | `()` |
| `remove(pred)` | Remove first matching element | `Option<T>` |
| `remove_all(pred)` | Remove ALL matching elements | `Vec<T>` |
| `update(pred, f)` | Transform first matching element | `bool` |
| `retain(pred)` | Keep only matching elements | `()` |
| `swap(a, b)` | Swap elements at positions a and b | `()` |
| `dedup()` | Remove consecutive duplicates | `()` |

**ADMIN-ONLY (ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `replace(new_list)` | Replace all contents | `()` |
| `clear()` | Remove all elements | `()` |

**Timeout versions:** Every method above has a `_timeout()` variant, e.g., `push_timeout(item, Duration)`, `get_timeout(index, Duration)`. These return `Result<_, ElepError>` and timeout if the lock cannot be acquired within the given duration.

---

### 2. ElepMap\<K, V, R\> — Thread-Safe HashMap

**Problem:** You need a key-value store accessible by multiple threads — for example, a user session cache, a configuration dictionary, or a connection pool. A standard `HashMap` cannot be shared across threads directly.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use std::thread;

let map: Arc<RwLock<HashMap<String, i32>>> = Arc::new(RwLock::new(HashMap::new()));

let m1 = map.clone();
let t1 = thread::spawn(move || {
    let mut g = m1.write().unwrap();
    g.insert("Alice".into(), 25);
    // If g.insert panics? Lock stays poisoned.
});

let m2 = map.clone();
let t2 = thread::spawn(move || {
    let g = m2.read().unwrap();
    println!("{:?}", g.get("Alice"));
    // Must hold read lock — prevents any writer
});

t1.join().unwrap();
t2.join().unwrap();
```

**Pain points:**
- Every operation requires explicit `write().unwrap()` / `read().unwrap()`.
- **Poison risk** — if a thread panics while holding the write lock, the lock is poisoned. All subsequent access panics too.
- No way to give a thread **read-only access** at compile time — you can only trust it not to call `write()`.
- No `entry().or_insert()` equivalent that's easy to use under a lock (you'd need to hold the lock across multiple operations).
- No timeout if the lock is contended.
- No stats tracking.

#### With elephant

```rust
use elephant::{ElepMap, ElepReadWrite};
use std::thread;

let m: ElepMap<String, i32, ElepReadWrite> = ElepMap::readwrite();

// Thread 1: insert data
let m1 = m.clone_ref();
thread::spawn(move || {
    m1.insert("Alice".into(), 25);
}).join().unwrap();

// Thread 2: read data  
let m2 = m.clone_ref();
thread::spawn(move || {
    let age = m2.get(&"Alice".into());
    println!("{:?}", age);  // Some(25)
}).join().unwrap();

// entry_or_insert — atomic check-and-set
let val = m.entry_or_insert("Bob".into(), 30);
println!("{}", val);  // 30

let val2 = m.entry_or_insert("Bob".into(), 99);
println!("{}", val2);  // 30 (existing value, not overwritten)
```

**Why better:**
- **No lock management** — every method handles locks automatically.
- **Typestate safety** — create a read-only handle with `ElepMap::readonly()` and the compiler prevents writes.
- `entry_or_insert()` — atomic "insert if absent" in a single call. With raw `Arc<RwLock<HashMap>>`, you'd need to hold the write lock across two operations.
- **Built-in stats** — `stats_reads()`, `stats_writes()`.
- **Timeout variants** — `insert_timeout()`, `get_timeout()`.

#### Step-by-step

```rust
// Create a map with ReadWrite access
let m: ElepMap<String, i32, ElepReadWrite> = ElepMap::readwrite();
```

```rust
// Insert key-value pairs
m.insert("Alice".into(), 25);
m.insert("Bob".into(), 30);
```
Each `insert()` acquires a write lock, inserts into the HashMap, and drops the lock. Returns the **old value** if the key existed, or `None` if it's new.

```rust
// Read without lock management
let age = m.get(&"Alice".into());
// Output: age = Some(25)
```
`get()` acquires a read lock, clones the value, drops the lock. Multiple threads can call `get()` simultaneously.

```rust
// Update existing value
m.update(&"Bob".into(), |v| v + 1);
// Output: Bob's age is now 31
```
`update()` acquires a write lock, finds the key, applies the transform function. Returns `true` if the key existed, `false` otherwise.

```rust
// Atomic insert-if-absent
let diana = m.entry_or_insert("Diana".into(), 28);
// Output: diana = 28 (inserted)

let diana2 = m.entry_or_insert("Diana".into(), 99);
// Output: diana2 = 28 (existing, not overwritten)
```
`entry_or_insert()` is atomic — the write lock is held for the entire operation. No other thread can insert between the "check" and "insert".

```rust
// Remove
let removed = m.remove(&"Alice".into());
// Output: removed = Some(25)
```

```rust
// Thread safety — share with clone_ref
let m2 = m.clone_ref();  // cheap Arc increment
thread::spawn(move || {
    println!("Keys: {:?}", m2.keys());
}).join().unwrap();
```

#### When to use
- Key-value lookup by multiple threads
- User sessions, configuration maps, caches
- Unique keys per entry

#### When NOT to use
- Need bidirectional lookup → use `ElepBiMap`
- Need multiple values per key → use `ElepMultiMap`
- Need TTL/expiry → use `ElepCache`

#### Methods

**READ (all roles):**

| Method | What it does | Return |
|--------|-------------|--------|
| `len()` | Number of entries | `usize` |
| `is_empty()` | Check if empty | `bool` |
| `get(key)` | Get value by key | `Option<V>` |
| `get_all()` | Clone entire map | `HashMap<K, V>` |
| `contains_key(key)` | Check if key exists | `bool` |
| `keys()` | Get all keys | `Vec<K>` |
| `values()` | Get all values | `Vec<V>` |
| `to_hashmap()` | Clone to new HashMap | `HashMap<K, V>` |
| `for_each(f)` | Iterate all entries | `()` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `insert(key, val)` | Add or update entry | `Option<V>` |
| `extend(map)` | Add multiple entries | `()` |
| `remove(key)` | Remove by key | `Option<V>` |
| `update(key, f)` | Transform value by key | `bool` |
| `entry_or_insert(key, val)` | Insert if absent, return value | `V` |
| `clear()` | Remove all entries | `()` |

---

### 3. ElepString\<R\> — Thread-Safe String

**Problem:** Multiple threads need to read and modify shared text — for example, a global log buffer accumulating messages from all threads, or a shared configuration string that gets updated dynamically.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let log: Arc<RwLock<String>> = Arc::new(RwLock::new(String::new()));

let t1 = {
    let log = log.clone();
    thread::spawn(move || {
        let mut g = log.write().unwrap();
        g.push_str("Thread 1 started\n");
        // Must drop g before next operation, or deadlock
    })
};

let t2 = {
    let log = log.clone();
    thread::spawn(move || {
        let g = log.read().unwrap();
        println!("Log so far: {}", *g);
    })
};

t1.join().unwrap();
t2.join().unwrap();
```

**Pain points:**
- Every write needs `write().unwrap()` — easy to forget, easy to deadlock.
- No `contains()`, `starts_with()`, `ends_with()` that work across threads — you'd write them yourself.
- Reading the entire string clones it under a read lock, which is fine, but you must remember the guard.
- No compile-time distinction between read-only and read-write handles.

#### With elephant

```rust
use elephant::ElepString;
use std::thread;

let log: ElepString = ElepString::new();  // default = ElepAdmin

// Share with a worker thread
let log2 = log.clone_ref();
thread::spawn(move || {
    log2.push_str("Worker started\n");
}).join().unwrap();

// Read from main thread
println!("Log: {}", log.as_str());  // "Worker started\n"

// Check content
assert!(log.contains("Worker"));
assert!(log.starts_with("Worker"));
```

**Why better:**
- **String-specific methods** — `contains()`, `starts_with()`, `ends_with()`, `chars()`, `truncate()`, `insert_str()` all work across threads.
- No lock management — push, replace, truncate all handle locking internally.
- **Typestate** — create read-only handles with `ElepString::readonly()` to prevent modification at compile time.
- Stats tracking built in.

#### Step-by-step

```rust
// Create a string with full admin access (default)
let s: ElepString = ElepString::from("Hello");

// Modify
s.push_str(", World!");  // s = "Hello, World!"
s.replace("World", "Rust");  // s = "Hello, Rust!"
s.push('!');  // s = "Hello, Rust!!"
```

```rust
// The replace() method:
// 1. Reads the current string under a read lock
// 2. Calls String::replace() on it
// 3. Writes the new string under a write lock
// The read→write pattern is called "upgrade" — safe because no other 
// writer can interleave between read and write (both happen under 
// a single write lock acquisition in the write step).
```

```rust
// Read operations
let len = s.len();        // 12
let chars = s.chars();    // ['H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'u', 's', 't', '!']
assert!(s.starts_with("Hello"));
assert!(s.ends_with("!"));
```

```rust
// Share across threads
let s2 = s.clone_ref();
thread::spawn(move || {
    s2.truncate(7);  // s = "Hello, " (both handles see the change)
}).join().unwrap();
println!("{}", s.as_str());  // "Hello, "
```

#### When to use
- Shared log buffer across threads
- Configuration string that is read frequently, written rarely
- Collaborative text — multiple threads contribute to a shared string

#### When NOT to use
- You only need simple counters → `ElepCounter`
- You need structured data → `ElepMap` or `ElepValue`
- Single-threaded → just use `String`

#### Methods

**READ (all roles):**

| Method | What it does | Return |
|--------|-------------|--------|
| `len()` | String length in bytes | `usize` |
| `is_empty()` | Check empty | `bool` |
| `as_str()` | Clone entire string | `String` |
| `get_all()` | Clone entire string (alias) | `String` |
| `contains(pat)` | Check if contains pattern | `bool` |
| `starts_with(pat)` | Check prefix | `bool` |
| `ends_with(pat)` | Check suffix | `bool` |
| `chars()` | Get all characters | `Vec<char>` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `push_str(s)` | Append string | `()` |
| `push(c)` | Append character | `()` |
| `replace(from, to)` | Replace all occurrences | `()` |
| `clear()` | Empty the string | `()` |
| `truncate(len)` | Truncate to length | `()` |
| `insert_str(i, s)` | Insert string at position | `()` |

---

### 4. ElepValue\<R\> — Thread-Safe JSON Value

**Problem:** You need shared, dynamically-typed JSON data accessible across threads — for example, an API response cache, a shared configuration object, or session data that contains mixed types.

> **Note:** Only available with the `serde` feature enabled.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use serde_json::{Value, json};

let data: Arc<RwLock<Value>> = Arc::new(RwLock::new(Value::Null));

// Write
{
    let mut g = data.write().unwrap();
    *g = json!({"name": "Alice", "scores": [90, 85, 95]});
}

// Read
{
    let g = data.read().unwrap();
    if let Some(name) = g["name"].as_str() {
        println!("Name: {}", name);
    }
}
```

**Pain points:**
- Every access requires manual lock management.
- Updating nested JSON requires read-then-write but between the two operations the data could change.
- No compile-time access levels — every handle can write.
- No timeout, no stats.

#### With elephant

```rust
use elephant::ElepValue;
use serde_json::json;

let v: ElepValue = ElepValue::new();  // ElepAdmin, starts as null

// Set complex value
v.set(json!({"name": "Alice", "scores": [90, 85, 95]}));

// Read
if let Some(name) = v.as_str() {
    println!("Name: {}", name);  // This will not print — value is an object, not a string
}

if let Some(obj) = v.as_object() {
    println!("Name: {}", obj["name"]);  // "Alice"
}

// Transform
v.update(|val| {
    let mut obj = val.as_object().unwrap().clone();
    obj.insert("active".into(), json!(true));
    json!(obj)
});
```

**Methods:**

**READ (all roles):** `get()`, `get_all()`, `as_str()`, `as_i64()`, `as_f64()`, `as_bool()`, `is_null()`, `as_object()`, `as_array()`.

**WRITE (ElepReadWrite + ElepAdmin):** `set(val)`, `clear()`, `update(f)`.

---

### 5. ElepQueue\<T, R\> — FIFO Queue

**Problem:** You need a **First-In-First-Out** queue shared across threads. For example, a task queue where worker threads pick up tasks in the order they were submitted. With raw `Arc<RwLock<Vec<T>>>`, you'd push to the end and `remove(0)` from the front — but `remove(0)` is O(n) and requires manual lock management.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let queue: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));

// Producer
let p = queue.clone();
thread::spawn(move || {
    p.write().unwrap().push("task-1".into());
    // Must remember unwrap. If lock poisoned, panic.
}).join().unwrap();

// Consumer
let c = queue.clone();
thread::spawn(move || {
    let mut guard = c.write().unwrap();  // write lock needed for remove(0)
    if !guard.is_empty() {
        let task = guard.remove(0);  // O(n) — shifts all remaining elements
        println!("Processing: {}", task);
    }
    // Must drop guard or no other thread can access
}).join().unwrap();
```

**Pain points:**
- `remove(0)` is **O(n)** — every pop shifts all remaining elements. For a queue of 10,000 items, every pop copies ~9,999 elements.
- Manual lock management — `write().unwrap()` on both producer and consumer.
- **No peeking** without also removing — `first()` under a read lock is doable but verbose.
- Consumer must hold a **write** lock just to check if empty (because `remove(0)` requires write). This blocks all readers.

#### With elephant

```rust
use elephant::{ElepQueue, ElepReadWrite};
use std::thread;

let q: ElepQueue<String, ElepReadWrite> = ElepQueue::readwrite();

// Producer
let q1 = q.clone_ref();
thread::spawn(move || {
    q1.push("task-1".into());
    q1.push("task-2".into());
}).join().unwrap();

// Consumer
while let Some(task) = q.pop() {
    println!("Processing: {}", task);
}
// Output:
// Processing: task-1
// Processing: task-2

// Peek without removing
q.push("task-3".into());
println!("Front: {:?}", q.peek());  // Some("task-3")

// Drain all
let all = q.drain();
println!("{:?}", all);  // ["task-3"]
```

**Why better:**
- `pop()` uses `remove(0)` — same as manual, BUT the API is clean and safe.
- **`peek()`** — view the front element without removing it. Acquires a read lock, not a write lock.
- **`drain()`** — atomically take all elements. Returns a `Vec<T>` and leaves the queue empty.
- No lock management, no unwrap, no poison risk.
- **Built-in stats** — `stats_reads()`, `stats_writes()`.

#### Step-by-step

```rust
// Create a FIFO queue
let q: ElepQueue<String, ElepReadWrite> = ElepQueue::readwrite();

// Add items — each push() acquires a write lock, pushes to Vec end, drops lock
q.push("first".into());
q.push("second".into());
q.push("third".into());
```

```rust
// Peek at front — acquire READ lock, clone first element
println!("Front: {:?}", q.peek());  // Some("first")
println!("Queue length: {}", q.len());  // 3
```
`peek()` uses a **read lock**, so multiple threads can peek concurrently without blocking each other.

```rust
// Pop — acquire WRITE lock, remove(0), return element
let item = q.pop();
println!("{:?}", item);  // Some("first")
```
`pop()` acquires a write lock (because `remove(0)` mutates the Vec), removes the element at index 0, and returns it. If the queue is empty, returns `None`.

```rust
// Drain atomically
let remaining = q.drain();
// Output: remaining = ["second", "third"], queue is now empty
```
`drain()` uses `std::mem::take` to swap the inner Vec with an empty one. This is **O(1)** — no element copying. The old contents are returned as a `Vec<T>`.

```rust
// Thread safety — clone_ref for sharing
let q2 = q.clone_ref();
thread::spawn(move || {
    q2.push("from thread".into());
}).join().unwrap();
```

#### When to use
- **Task queue** — workers pick up tasks in FIFO order
- **Producer-consumer** — one or more threads produce items, one or more consume them
- **BFS** (Breadth-First Search) — queue of nodes to visit
- **Ordered processing** — first come, first served
- **Buffer** between threads with ordering guarantee

#### When NOT to use
- Need priority ordering → use `ElepPriorityQueue`
- Need LIFO (last-in, first-out) → use `ElepStack`
- Need random access by index → use `ElepVec`
- Need fixed-size circular buffer → use `ElepRingBuf`

#### Methods

**READ (all roles):**

| Method | What it does | Return |
|--------|-------------|--------|
| `peek()` | View front element without removing | `Option<T>` |
| `len()` | Number of elements | `usize` |
| `is_empty()` | Check if empty | `bool` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | What it does | Return |
|--------|-------------|--------|
| `push(item)` | Add element to back | `()` |
| `pop()` | Remove and return front element | `Option<T>` |
| `clear()` | Remove all elements | `()` |
| `drain()` | Take all elements, empty queue | `Vec<T>` |

---

### 6. ElepStack\<T, R\> — LIFO Stack

**Problem:** You need a **Last-In-First-Out** stack shared across threads — for example, an undo/redo system, a parser's expression stack, or a DFS traversal frontier.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};

let stack: Arc<RwLock<Vec<i32>>> = Arc::new(RwLock::new(Vec::new()));

// Push
stack.write().unwrap().push(10);
stack.write().unwrap().push(20);

// Pop
let val = stack.write().unwrap().pop();  // Some(20)
```

**Pain points:**
- Each push/pop requires an explicit `write().unwrap()`.
- **Deadlock risk** — if you hold a read lock and try to get a write lock (or vice versa), you deadlock.
- No peek without write lock (well, you could use read lock but `last()` under a read lock is awkward).
- No built-in stats.

#### With elephant

```rust
use elephant::{ElepStack, ElepReadWrite};

let s: ElepStack<i32, ElepReadWrite> = ElepStack::readwrite();

s.push(10);
s.push(20);
s.push(30);

println!("Top: {:?}", s.peek());  // Some(30)
println!("Size: {}", s.len());    // 3

while let Some(val) = s.pop() {
    println!("{}", val);  // 30, 20, 10
}
```

**Why better:**
- Clean `push()`/`pop()`/`peek()` API — no lock management.
- `peek()` uses a **read lock** — doesn't block other readers.
- `drain()` atomically takes all elements.
- Typestate access control.

#### Methods

Same structure as Queue — **READ:** `peek()`, `len()`, `is_empty()`. **WRITE:** `push(item)`, `pop()`, `clear()`, `drain()`.

#### When to use
- **Undo/redo** — most recent action undone first
- **Expression evaluation** — operator stack for calculators
- **DFS** (Depth-First Search) — stack-based traversal
- **Backtracking** — try something, backtrack when it fails
- **Bracket matching** — `{[()]}` validation

#### When NOT to use
- Need FIFO → `ElepQueue`
- Need priority → `ElepPriorityQueue`
- Need random access → `ElepVec`

---

### 7. ElepBiMap\<K, V, R\> — Bidirectional Map

**Problem:** You need to look up data in **both directions** — given an ID, find the name, and given a name, find the ID. Both keys and values must be unique. With raw Rust, you'd need two `HashMap`s and keep them in sync manually.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;

struct BiMapInner {
    left: HashMap<u32, String>,
    right: HashMap<String, u32>,
}

let bimap: Arc<RwLock<BiMapInner>> = Arc::new(RwLock::new(BiMapInner {
    left: HashMap::new(),
    right: HashMap::new(),
}));

// Insert — must update BOTH maps atomically
{
    let mut g = bimap.write().unwrap();
    g.left.insert(1, "Alice".into());
    g.right.insert("Alice".into(), 1);
    // If one insert succeeds and the other fails, maps are inconsistent!
    // Must handle this carefully.
}

// Lookup by value
{
    let g = bimap.read().unwrap();
    let id = g.right.get("Alice");  // Some(&1)
}
```

**Pain points:**
- **Manual synchronization** — every insert must update two HashMaps. If an error happens between the two inserts, the bimap is **corrupted** (inconsistent state).
- **Duplicate handling** — if key `1` maps to "Alice" and key `2` also tries to map to "Alice", you must manually remove `2→Alice` and `1→Alice`. This logic is error-prone.
- **Lots of boilerplate** for what should be a single `insert()` call.

#### With elephant

```rust
use elephant::{ElepBiMap, ElepReadWrite};

let b: ElepBiMap<u32, String, ElepReadWrite> = ElepBiMap::readwrite();

// Insert is atomic — both maps updated under a single write lock
b.insert(1, "Alice".into());
b.insert(2, "Bob".into());

// Lookup by key
let name = b.get_by_key(&1);           // Some("Alice")

// Reverse lookup — by value
let id = b.get_by_value(&"Bob".into());  // Some(2)

// Uniqueness is enforced — inserting a duplicate value replaces the old key
b.insert(3, "Alice".into());  // 1→Alice removed, 3→Alice added
// Now: {2: "Bob", 3: "Alice"}
```

**Why better:**
- **Atomic insert** — both the left and right maps are updated under a **single write lock**. No risk of inconsistent state.
- **Automatic duplicate handling** — if the key already exists, the old value is removed from the right map. If the value already exists, the old key is removed from the left map.
- **Reverse lookup** — `get_by_value()` searches the right map in O(1).
- No lock management.

#### When to use
- **ID↔Name mapping** — find user by ID or by username
- **Code↔Description** — error code to message and back
- **DNS cache** — domain ↔ IP (one-to-one)
- **Lookup tables** where both sides must be unique

#### When NOT to use
- One side allows duplicates → `ElepMultiMap`
- Only one-direction lookup needed → `ElepMap` (simpler)
- Need TTL/expiry → `ElepCache`

#### Methods

**READ (all roles):** `get_by_key(key)`, `get_by_value(value)`, `contains_key(key)`, `contains_value(value)`, `len()`, `is_empty()`, `keys()`, `values()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value)`, `remove_by_key(key)`, `remove_by_value(value)`, `clear()`.

---

### 8. ElepMultiMap\<K, V, R\> — Multi-Value Map

**Problem:** You need a map where each key can have **multiple values** — for example, tags per blog post, categories with many items, or an inverted index for search.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;

let multimap: Arc<RwLock<HashMap<String, Vec<String>>>> = Arc::new(RwLock::new(HashMap::new()));

// Insert — must handle the "entry or default" pattern manually
{
    let mut g = multimap.write().unwrap();
    g.entry("fruits".into()).or_default().push("apple".into());
}

// Remove one value — must remove from Vec, and if empty, remove the key
{
    let mut g = multimap.write().unwrap();
    if let Some(values) = g.get_mut("fruits") {
        if let Some(pos) = values.iter().position(|v| v == "apple") {
            values.remove(pos);
            if values.is_empty() {
                g.remove("fruits");
            }
        }
    }
}
```

**Pain points:**
- Insert is verbose — `entry().or_default().push()` under a lock.
- Remove is even worse — 10+ lines of boilerplate to remove a single value.
- Easy to forget cleanup steps (e.g., removing the key when values Vec is empty).
- Thread safety errors — you might hold the wrong lock type.

#### With elephant

```rust
use elephant::{ElepMultiMap, ElepReadWrite};

let m: ElepMultiMap<String, String, ElepReadWrite> = ElepMultiMap::readwrite();

// Insert
m.insert("fruits".into(), "apple".into());
m.insert("fruits".into(), "banana".into());

// Get all values for a key
let fruits = m.get(&"fruits".into());
// Some(["apple", "banana"])

// Remove a specific value
m.remove(&"fruits".into(), &"apple".into());
// fruits → ["banana"]

// Remove all values for a key
m.remove_all(&"fruits".into());
// "fruits" key is now gone
```

**Why better:**
- **`insert()`** handles the "entry or default" pattern internally.
- **`remove()`** handles value removal AND key cleanup if the values Vec becomes empty.
- **`remove_all()`** removes the entire key in one call.
- No manual lock management.

#### Methods

**READ (all roles):** `get(key)`, `contains(key)`, `contains_value(key, value)`, `len()`, `is_empty()`, `keys()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value)`, `remove(key, value)`, `remove_all(key)`, `clear()`.

---

### 9. ElepRingBuf\<T, R\> — Circular Buffer

**Problem:** You need a **fixed-size buffer** that automatically overwrites the oldest data when full. For example, storing the last 100 log messages, the last 60 seconds of metrics, or a fixed-size audio buffer.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};

struct RingBuf<T> {
    buffer: Vec<Option<T>>,
    head: usize,
    count: usize,
}

let buf: Arc<RwLock<RingBuf<i32>>> = Arc::new(RwLock::new(RingBuf {
    buffer: vec![None; 3],
    head: 0,
    count: 0,
}));

// Push — must implement the circular logic yourself
{
    let mut g = buf.write().unwrap();
    let cap = g.buffer.len();
    let pos = if g.count < cap {
        (g.head + g.count) % cap
    } else {
        let p = g.head;
        g.head = (g.head + 1) % cap;
        p
    };
    g.buffer[pos] = Some(42);
    if g.count < cap {
        g.count += 1;
    }
}
```

**Pain points:**
- **You must implement the circular buffer logic** — head tracking, modulo arithmetic, overwrite detection. This is error-prone.
- Every operation requires manual lock handling.
- No `to_vec()` in correct order — you'd write it yourself.
- No `peek()` by relative index.

#### With elephant

```rust
use elephant::{ElepRingBuf, ElepReadWrite};

let r: ElepRingBuf<i32, ElepReadWrite> = ElepRingBuf::readwrite(3);

r.push(1);
r.push(2);
r.push(3);
println!("{:?}", r.to_vec());  // [1, 2, 3]

r.push(4);  // overwrites oldest (1)
println!("{:?}", r.to_vec());  // [4, 2, 3]

println!("Capacity: {}", r.capacity());  // 3
println!("Is full: {}", r.is_full());    // true

// Pop oldest
let item = r.pop();  // Some(4)
```

**Why better:**
- **Buffer logic is handled internally** — head tracking, modulo arithmetic, overwrite. You just call `push()`.
- **`to_vec()`** returns elements in the correct order (oldest to newest), handling the circular layout internally.
- **`get(index)`** returns element by relative index (0 = oldest).
- **`is_full()`** tells you if the buffer has wrapped around.
- Fixed capacity set at construction — no dynamic resizing.

#### When to use
- **Rolling logs** — keep last N log entries
- **Latest-N cache** — 100 most recent news items
- **Sliding window** — last 60 frames of video
- **Metrics window** — last 1000 request timestamps
- **Real-time audio/video buffer** with bounded memory

#### When NOT to use
- Need unbounded storage → `ElepVec` or `ElepQueue`
- Order doesn't matter → use a set or bag
- Need dynamic capacity → custom implementation

#### Methods

**READ (all roles):** `get(index)`, `len()`, `capacity()`, `is_empty()`, `is_full()`, `to_vec()`.

**WRITE (ElepReadWrite + ElepAdmin):** `push(item)`, `pop()`, `clear()`.

---

### 10. ElepPriorityQueue\<T, R\> — Priority Queue (Min-Heap)

**Problem:** You need a queue where the **smallest (highest priority) element always comes out first** — for example, a task scheduler where urgent tasks run before low-priority ones, or Dijkstra's algorithm frontier.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::BinaryHeap;
use std::cmp::Reverse;

let pq: Arc<RwLock<BinaryHeap<Reverse<i32>>>> = Arc::new(RwLock::new(BinaryHeap::new()));

// Push
pq.write().unwrap().push(Reverse(3));

// Pop
let val = pq.write().unwrap().pop();  // Some(Reverse(1)) — smallest first
```

**Pain points:**
- `BinaryHeap` in std is a **max-heap**, so you need `Reverse` wrapper for min-heap behavior.
- Manual lock management.
- No peek without write lock (well, you can peek with read lock, but it's verbose).
- `BinaryHeap::push` and `pop` are O(log n), which is fine, but the wrapper adds mental overhead.

#### With elephant

```rust
use elephant::{ElepPriorityQueue, ElepReadWrite};

let pq: ElepPriorityQueue<i32, ElepReadWrite> = ElepPriorityQueue::readwrite();

pq.push(5);
pq.push(1);
pq.push(3);

println!("Smallest: {:?}", pq.peek());  // Some(1)

while let Some(val) = pq.pop() {
    println!("{}", val);  // 1, 3, 5 (ascending)
}
```

**Why better:**
- **Min-heap by default** — no `Reverse` wrapper needed.
- Clean API — `push()`, `pop()`, `peek()`.
- `peek()` uses a read lock.
- `drain()` returns all elements (in heap order, not sorted — use repeated `pop()` for sorted order).

#### When to use
- **Task scheduling** — shortest job first
- **Dijkstra / A\*** — node with smallest distance
- **Event simulation** — process events by time
- **Merge K sorted streams** — smallest from K streams
- **Top-K** — heap of size K for K smallest/largest

#### When NOT to use
- Need FIFO → `ElepQueue`
- Need LIFO → `ElepStack`
- Need sorted iteration → `ElepVec` + sort
- Need max-heap → wrap with `std::cmp::Reverse`

#### Methods

**READ (all roles):** `peek()`, `len()`, `is_empty()`.

**WRITE (ElepReadWrite + ElepAdmin):** `push(item)`, `pop()`, `clear()`, `drain()`.

---

### 11. ElepLazy\<T, R\> — Lazy Initialized Value

**Problem:** You want to defer expensive initialization until the value is first accessed. For example, loading a configuration file, connecting to a database, or downloading a large resource — but only if someone actually needs it.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};

struct Lazy<T> {
    data: Option<T>,
    initialized: bool,
}

let lazy: Arc<RwLock<Lazy<String>>> = Arc::new(RwLock::new(Lazy {
    data: None,
    initialized: false,
}));

// First access — complicated init logic
{
    let mut g = lazy.write().unwrap();
    if !g.initialized {
        g.data = Some("loaded config".into());
        g.initialized = true;
    }
}

// Subsequent access
{
    let g = lazy.read().unwrap();
    if g.initialized {
        println!("{}", g.data.as_ref().unwrap());
    } else {
        panic!("Not initialized");
    }
}
```

**Pain points:**
- **Double-checked locking pattern** — you must check then lock then check again. Get it wrong? Race condition.
- **Verbose** — 10+ lines for what should be a `get()` or `init()` call.
- **Error-prone** — easy to forget the initialization check, or to not handle the uninitialized state.

#### With elephant

```rust
use elephant::ElepLazy;
use std::thread;

let config: ElepLazy<String> = ElepLazy::new();

// Initialize once — closure runs only on first call
config.init(|| {
    println!("Loading config...");
    "database_url=localhost".into()
});

// Thread-safe access
let c2 = config.clone_ref();
thread::spawn(move || {
    println!("From thread: {}", c2.force_get());
}).join().unwrap();

// Reset to reload
config.reset();
config.init(|| "new config".into());
```

**Why better:**
- **`init(f)`** — the closure runs exactly once. Under the lock.
- **`get()`** — returns `Option<T>`. If not initialized, returns `None`.
- **`force_get()`** — returns `T` directly, **panics** if not initialized (use when you know it's initialized).
- **`reset()`** — admin-only, allows re-initialization.
- No lock management required.

#### Methods

**READ (all roles):** `get()`, `force_get()`, `is_initialized()`.

**ADMIN-ONLY:** `init(f)`, `reset()`.

---

### 12. ElepCache\<K, V, R\> — Time-based Cache

**Problem:** You need to cache expensive results that should expire after a certain time. For example, caching API responses for 30 seconds, or database query results for 5 minutes.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
}

let cache: Arc<RwLock<HashMap<String, CacheEntry<i32>>>> = Arc::new(RwLock::new(HashMap::new()));

// Get — must check expiry manually
{
    let g = cache.read().unwrap();
    if let Some(entry) = g.get("key1") {
        if entry.expires_at > Instant::now() {
            println!("Cached: {}", entry.value);
        }
    }
}
```

**Pain points:**
- **Expiry check must be implemented manually** — every `get()` needs to compare `expires_at` with `Instant::now()`.
- **No automatic cleanup** — expired entries stay in memory until explicitly removed.
- **No TTL on insert** — you must pass `Instant::now() + ttl` every time.
- Manual lock management.

#### With elephant

```rust
use elephant::ElepCache;
use std::time::Duration;

let c: ElepCache<String, String> = ElepCache::new();  // ElepAdmin

// Insert with TTL
c.insert("key1".into(), "value1".into(), Duration::from_secs(5));

// Get — expires_at is checked automatically
let val = c.get(&"key1".into());
println!("{:?}", val);  // Some("value1")

// After 5 seconds
std::thread::sleep(Duration::from_secs(6));
let val = c.get(&"key1".into());
println!("{:?}", val);  // None (expired)

// Manual cleanup (optional — get() already filters expired)
c.cleanup();
```

**Why better:**
- **`get()` automatically checks expiry** — expired entries return `None` without manual checks.
- **`insert()` with TTL** — you specify `Duration`, not `Instant`.
- **`cleanup()`** — removes all expired entries from the map (for memory management).
- No lock management.

#### Methods

**READ (all roles):** `get(key)`, `contains(key)`, `len()`, `is_empty()`, `keys()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value, ttl)`, `remove(key)`, `cleanup()`, `clear()`.

---

### 13. ElepCounter\<R\> — Atomic Counter

**Problem:** You need a thread-safe integer counter — for example, counting requests, generating sequence IDs, or tracking active resources.

#### Without elephant

```rust
use std::sync::atomic::{AtomicI64, Ordering};

let counter = AtomicI64::new(0);
counter.fetch_add(1, Ordering::SeqCst);  // must choose Ordering correctly
let val = counter.load(Ordering::SeqCst);
```

**Pain points:**
- **`Ordering` complexity** — `Relaxed`, `Acquire`, `Release`, `AcqRel`, `SeqCst`. Choosing wrong can cause subtle bugs.
- **No access control** — any thread with the `AtomicI64` can modify it. Can't restrict to read-only.
- **No admin operations** — cannot easily "reset" or "set" without risking race conditions (well, you can with `store`, but it's the same access as increment).

#### With elephant

```rust
use elephant::{ElepCounter, ElepReadWrite};
use std::thread;

let counter: ElepCounter<ElepReadWrite> = ElepCounter::readwrite(0);

// Multiple threads increment
let handles: Vec<_> = (0..10)
    .map(|_| {
        let c = counter.clone_ref();
        thread::spawn(move || {
            for _ in 0..100 {
                c.inc(1);
            }
        })
    })
    .collect();

for h in handles { h.join().unwrap(); }

println!("Total: {}", counter.get());  // 1000

// Sequence generator
let seq: ElepCounter<ElepReadWrite> = ElepCounter::readwrite(0);
seq.inc(1);
println!("ID: order-{:04}", seq.get());  // ID: order-0001
```

**Why better:**
- **No `Ordering` to choose** — just call `inc()` / `dec()` / `get()`.
- **Typestate access control** — `ElepRead` handles can only `get()`, not modify.
- **Admin operations** — `set()` and `reset()` only for `ElepAdmin`.
- **`clone_ref()`** — share the counter with incrementing threads cheaply.

#### Methods

**READ (all roles):** `get()`.

**WRITE (ElepReadWrite + ElepAdmin):** `inc(delta)`, `dec(delta)`.

**ADMIN-ONLY:** `set(val)`, `reset()`.

---

### 14. ElepThrottle\<R\> — Rate Limiter

**Problem:** You need to limit how many times an operation can be performed within a time window — for example, API rate limiting (max 100 requests per second per user) or login attempt limiting (max 5 attempts per minute).

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

struct Throttle {
    max_ops: u64,
    window: Duration,
    timestamps: Vec<Instant>,
}

let throttle: Arc<RwLock<Throttle>> = Arc::new(RwLock::new(Throttle {
    max_ops: 3,
    window: Duration::from_secs(1),
    timestamps: Vec::new(),
}));

// Allow check — manual sliding window logic
let allowed = {
    let mut g = throttle.write().unwrap();
    let now = Instant::now();
    let cutoff = now - g.window;
    g.timestamps.retain(|&t| t > cutoff);
    if g.timestamps.len() < g.max_ops as usize {
        g.timestamps.push(now);
        true
    } else {
        false
    }
};
```

**Pain points:**
- **Sliding window logic** must be implemented manually — retaining recent timestamps, comparing count to max.
- **Manual lock management**.
- **No remaining/reset_in** without additional code.

#### With elephant

```rust
use elephant::ElepThrottle;
use std::time::Duration;

let throttle: ElepThrottle = ElepThrottle::new(3, Duration::from_secs(1));

for i in 0..5 {
    if throttle.allow() {
        println!("Request {}: ALLOWED", i);
    } else {
        println!("Request {}: RATE LIMITED ({} remaining)", i, throttle.remaining());
    }
    std::thread::sleep(Duration::from_millis(200));
}
// Output:
// Request 0: ALLOWED
// Request 1: ALLOWED
// Request 2: ALLOWED
// Request 3: RATE LIMITED (0 remaining)
// Request 4: RATE LIMITED (0 remaining)
```

**Why better:**
- **Sliding window handled internally** — `allow()` cleans old timestamps and checks the limit.
- **`remaining()`** — tells you how many operations you can still perform in this window.
- **`reset_in()`** — tells you when a new slot will be available.
- **`set_limit()`** — admin-only, allows changing the rate limit at runtime.

#### Methods

**READ (all roles):** `remaining()`, `reset_in()`.

**WRITE (all roles — `allow()` needs write to record timestamp):** `allow()`.

**ADMIN-ONLY:** `set_limit(max_ops, window)`.

---

### 15. ElepMeter\<R\> — Metrics Collector

**Problem:** You need to collect metrics across threads — count how many requests hit each endpoint, measure latencies, track error rates. For example, a production server that exposes `GET /metrics`.

#### Without elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use std::time::Duration;

let metrics: Arc<RwLock<HashMap<String, u64>>> = Arc::new(RwLock::new(HashMap::new()));

// Count
{
    let mut g = metrics.write().unwrap();
    *g.entry("api.requests".into()).or_insert(0) += 1;
}

// Read
{
    let g = metrics.read().unwrap();
    println!("Requests: {:?}", g.get("api.requests"));
}
```

**Pain points:**
- **Only counters** — no timing measurement without a separate struct.
- **Manual entry handling** — `entry().or_insert()` under a lock.
- **No min/max/avg tracking** — you'd implement `TimingData` yourself.
- Manual lock management.

#### With elephant

```rust
use elephant::ElepMeter;
use std::time::{Duration, Instant};

let meter: ElepMeter = ElepMeter::new();  // ElepAdmin

// Count events
meter.incr("api.requests");
meter.incr("api.requests");
meter.incr("api.errors");

// Measure timing
let start = Instant::now();
std::thread::sleep(Duration::from_millis(50));
meter.timing("api.latency", start.elapsed());

// Read metrics
println!("Requests: {:?}", meter.get_count("api.requests"));  // Some(2)
println!("Avg latency: {:.2}ms", meter.get_avg_ms("api.latency").unwrap_or(0.0));  // ~50.00ms
```

**Why better:**
- **Both counters and timing** — `incr()` for counts, `timing()` for latency measurements.
- **Timing data includes count, sum, min, max** — enough to compute avg, p50, min, max.
- **`all_names()`** — list all metric names.
- **`reset()` and `clear()`** — admin-only reset operations.

#### Methods

**READ (all roles):** `get_count(name)`, `get_avg_ms(name)`, `get_min_ms(name)`, `get_max_ms(name)`, `all_names()`.

**WRITE (ElepReadWrite + ElepAdmin):** `incr(name)`, `timing(name, duration)`.

**ADMIN-ONLY:** `reset(name)`, `clear()`.

---

### 16. ElepLatch\<R\> — Countdown Latch

**Problem:** You need to wait for multiple threads to complete before proceeding — for example, waiting for 10 worker threads to finish initialization before starting the main processing.

#### Without elephant

```rust
use std::sync::{Arc, Mutex, Condvar};

let pair = Arc::new((Mutex::new(5), Condvar::new()));
let pair2 = pair.clone();

// Worker thread
thread::spawn(move || {
    // do work
    let (lock, cvar) = &*pair2;
    let mut count = lock.lock().unwrap();
    *count -= 1;
    if *count == 0 {
        cvar.notify_all();
    }
});

// Wait
let (lock, cvar) = &*pair;
let mut count = lock.lock().unwrap();
while *count > 0 {
    count = cvar.wait(count).unwrap();
}
```

**Pain points:**
- **`Condvar` API is notoriously hard to use correctly** — must hold lock, check predicate in loop, handle spurious wakeups.
- **`Mutex` + `Condvar`** boilerplate.
- **Easy to deadlock** — forget to unlock? Hold wrong lock?

#### With elephant

```rust
use elephant::ElepLatch;
use std::thread;
use std::time::Duration;

let latch: ElepLatch = ElepLatch::new(5);  // ElepAdmin, count=5

// Spawn 5 workers
for i in 0..5 {
    let l = latch.clone_ref();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(50 * i));
        l.count_down(1);
    });
}

// Wait with timeout
if latch.await_latch(Duration::from_secs(10)) {
    println!("All workers done!");
} else {
    println!("Timeout waiting for workers");
}
```

**Why better:**
- **Simple API** — `count_down()` and `await_latch(timeout)`.
- **Timeout built in** — `await_latch()` returns `bool` (true = all done, false = timeout).
- **No `Condvar` complexity** — no mutex, no predicate loop, no spurious wakeup handling.
- **`count()` and `is_zero()`** — peek at current state without blocking.

#### Methods

**READ (all roles):** `await_latch(timeout)`, `count()`, `is_zero()`.

**WRITE (ElepReadWrite + ElepAdmin):** `count_down(n)`.

**ADMIN-ONLY:** `reset(n)`.

---

### 17. ElepPubSub\<T, R\> — Publisher/Subscriber

**Problem:** You need a one-to-many message broadcast pattern where one publisher sends messages to multiple subscribers — for example, a log system that broadcasts to file logger, console logger, and network logger simultaneously.

#### Without elephant

You'd use `std::sync::mpsc` channels, but that's multi-producer-single-consumer. For multi-consumer, you'd need:

```rust
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Sender, Receiver};
use std::collections::HashMap;

let subscribers: Arc<Mutex<HashMap<usize, Sender<String>>>> = Arc::new(Mutex::new(HashMap::new()));

// Subscribe — create a channel, store sender
let (tx, rx) = channel();
let id = 1;
subscribers.lock().unwrap().insert(id, tx);

// Publish — send to all
for (_, tx) in subscribers.lock().unwrap().iter() {
    tx.send("hello".into()).unwrap();
}
```

**Pain points:**
- **`mpsc` is single-consumer** — you need one channel per subscriber, managed manually.
- **Auto-cleanup on subscriber drop** — you must manually remove dead subscribers.
- **Manual ID generation** — you must ensure unique subscriber IDs.
- **Thread safety** — locking, sending, error handling all manual.

#### With elephant

```rust
use elephant::ElepPubSub;
use std::thread;
use std::time::Duration;

let ps: ElepPubSub<String> = ElepPubSub::new();  // ElepAdmin

// Create subscribers
let sub1 = ps.subscribe();
let sub2 = ps.subscribe();

// Publish from another thread
let ps2 = ps.clone_ref();
thread::spawn(move || {
    ps2.publish("Hello".into());
    ps2.publish("World".into());
});

// Read messages
thread::sleep(Duration::from_millis(10));
println!("Sub1: {:?}", sub1.try_recv());  // Some("Hello")
println!("Sub1: {:?}", sub1.try_recv());  // Some("World")
println!("Sub2: {:?}", sub2.try_recv());  // Some("Hello")

// Auto-unsubscribe on drop
drop(sub1);
println!("Active: {}", ps.subscriber_count());  // 1
```

**Why better:**
- **`subscribe()`** creates a subscriber with a unique ID and its own buffer.
- **`publish()`** broadcasts to all subscribers atomically.
- **Auto-unsubscribe** — `ElepSubscriber` calls `unsubscribe()` in its `Drop` impl. No cleanup leaks.
- **`try_recv()`** — non-blocking receive.
- **`recv_timeout()`** — receive with timeout.
- **`clear_subscribers()`** — admin-only, removes all subscribers.

#### Methods

**READ (all roles):** `subscribe()`, `subscriber_count()`.

**WRITE (ElepReadWrite + ElepAdmin):** `publish(msg)`.

**ADMIN-ONLY:** `clear_subscribers()`.

**ElepSubscriber\<T\>:** `try_recv()`, `recv_timeout(timeout)`, `has_messages()`, `pending_count()`, `unsubscribe()`.

---

## clone_ref() — Sharing a Handle

`clone_ref()` creates a new handle pointing to the **same** data. It does **not** copy the data — it only increments the Arc reference count.

```
Before clone_ref():
    handle_A ──→ Arc ──→ RwLock ──→ [1, 2, 3]

After clone_ref():
    handle_A ──→ Arc ──→ RwLock ──→ [1, 2, 3]
                        ↑
    handle_B ───────────┘
```

- When all handles are dropped, the data is deallocated.
- All handles share the same lock — synchronization is automatic.
- `clone_ref()` is O(1) — just an Arc increment.

```rust
let v = ElepVec::with_items(vec![1, 2, 3]);
let v2 = v.clone_ref();

v2.push(4);  // v also changes: [1, 2, 3, 4]

let v3 = v.clone_ref();
std::thread::spawn(move || {
    v3.push(5);  // v and v2 also change
});
```

---

## Timeout

Every method in the 4 "legacy" types (ElepVec, ElepMap, ElepString, ElepValue) has a `_timeout()` variant.

```rust
use elephant::{ElepVec, ElepError};
use std::time::Duration;

let v: ElepVec<i32> = ElepVec::new();

match v.push_timeout(42, Duration::from_secs(1)) {
    Ok(()) => println!("Pushed successfully"),
    Err(ElepError::LockTimeout) => println!("Timeout! Lock unavailable"),
    Err(e) => println!("Error: {}", e),
}
```

---

## Error Handling

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElepError {
    AccessDenied { required: ElepRole, actual: ElepRole },
    LockTimeout,
    PoisonedLock,
}
```

- **`AccessDenied`** — method not allowed by current role. Nearly impossible at runtime thanks to typestate.
- **`LockTimeout`** — lock not acquired within deadline (from `*_timeout()` methods).
- **`PoisonedLock`** — thread panicked while holding lock. **Never occurs** with `parking_lot`.

---

## Stats & Audit

Every data type tracks reads, writes, and errors atomically:

```rust
let v: ElepVec<i32> = ElepVec::new();
v.push(1);
v.push(2);
v.len();

println!("Reads: {}", v.stats_reads());    // 1
println!("Writes: {}", v.stats_writes());  // 2
println!("Errors: {}", v.stats_errors());  // 0
```

---

## Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `serde` | ❌ | Enable `ElepValue` |

```toml
# Without serde (Vec, Map, String, + 13 types)
elephant = { path = "library/elephant" }

# With serde (adds ElepValue)
elephant = { path = "library/elephant", features = ["serde"] }
```

---

## Example: Multi-Thread Server

```rust
use std::thread;
use elephant::{ElepVec, ElepMap, ElepString, ElepAdmin};

fn main() {
    let users: ElepVec<String, ElepAdmin> = ElepVec::new();
    let online: ElepMap<String, bool, ElepAdmin> = ElepMap::new();
    let log: ElepString<ElepAdmin> = ElepString::new();

    let users_t1 = users.clone_ref();
    let log_t1 = log.clone_ref();

    let t1 = thread::spawn(move || {
        users_t1.push("Alice".into());
        users_t1.push("Bob".into());
        log_t1.push_str("Users added\n");
    });

    let t2 = thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(10));
        let list = users.to_vec();
        for user in &list {
            println!("User: {}", user);
        }
    });

    t1.join().unwrap();
    t2.join().unwrap();
    println!("Log:\n{}", log.as_str());
}
```

---

## Dependencies

| Crate | Version | Required | Purpose |
|-------|---------|----------|---------|
| `parking_lot` | 0.12 | ✅ | RwLock (never poisons, faster than std) |
| `serde` | 1 | ❌ (feature) | ElepValue serialization |
| `serde_json` | 1 | ❌ (feature) | ElepValue JSON handling |

### Why parking_lot?

| Aspect | `std::sync::RwLock` | `parking_lot::RwLock` |
|--------|---------------------|----------------------|
| Poison | Can panic | Never poisons |
| Fairness | OS-dependent | Writer-prioritized |
| Size | Larger | Smaller |
| Speed | Baseline | ~15-30% faster |

---

## Tests

```bash
# Without serde
cargo test -p elephant

# With serde (includes ElepValue)
cargo test -p elephant --features serde
```

**207+ tests** — typestate, timeout, stats, audit, clone_ref, multi-thread, plus comprehensive tests for all 17 types including edge cases (empty, full, concurrent access, boundary conditions).

---

## Migration from tread_together

`elephant` is the successor of `tread_together`.

| tread_together (old) | elephant (new) |
|----------------------|----------------|
| `tread_together` | `elephant` |
| `SharedVec<T, R>` | `ElepVec<T, R>` |
| `SharedMap<K, V, R>` | `ElepMap<K, V, R>` |
| `SharedString<R>` | `ElepString<R>` |
| `SharedValue<R>` | `ElepValue<R>` |
| `Read` | `ElepRead` |
| `ReadWrite` | `ElepReadWrite` |
| `Admin` | `ElepAdmin` |
| `CanRead` | `ElepCanRead` |
| `CanWrite` | `ElepCanWrite` |
| `CanAdmin` | `ElepCanAdmin` |
| `TreadError` | `ElepError` |
| `SecurityConfig` | `ElepSecurityConfig` |

Plus 13 new types: `ElepQueue`, `ElepStack`, `ElepBiMap`, `ElepMultiMap`, `ElepRingBuf`, `ElepPriorityQueue`, `ElepLazy`, `ElepCache`, `ElepCounter`, `ElepThrottle`, `ElepMeter`, `ElepLatch`, `ElepPubSub`.
