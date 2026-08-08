# elephant

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 207+ pass | **Compile-Time Safety**

Pustaka shared state thread-safe untuk Rust dengan **17 tipe data** dan **kontrol akses di compile-time** (typestate pattern).

Setiap tipe menggunakan `Arc<parking_lot::RwLock<...>>` di dalamnya — aman, cepat, dan tidak pernah poison.

---

## Daftar Isi

- [Apa Itu elephant?](#apa-itu-elephant)
- [Instalasi](#instalasi)
- [Arsitektur](#arsitektur)
- [Compile-Time Safety (Typestate)](#compile-time-safety-typestate)
- [Tipe Data — 17 Types](#tipe-data--17-types)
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
- [clone_ref() — Berbagi Handle](#clone_ref--berbagi-handle)
- [Timeout](#timeout)
- [Error Handling](#error-handling)
- [Stats & Audit](#stats--audit)
- [Feature Flag](#feature-flag)
- [Contoh: Multi-Thread Server](#contoh-multi-thread-server)
- [Thread Safety Analogy](#thread-safety-analogy)
- [Dependensi](#dependensi)
- [Tests](#tests)
- [Migrasi dari tread_together](#migrasi-dari-tread_together)

---

## Apa Itu elephant?

`elephant` menyelesaikan masalah fundamental di Rust: **bagaimana cara berbagi data mutable antar thread dengan aman?**

Rust memiliki aturan ketat — tidak boleh ada dua thread yang mengakses data yang sama secara bersamaan. Ini mencegah race condition, tapi membuat beberapa pola menjadi sulit. `elephant` menyediakan abstraction di atas `parking_lot::RwLock` yang membuat berbagi data antar thread menjadi mudah dan **aman di compile-time**.

### Masalah yang Diselesaikan

Tanpa `elephant`, kamu harus:

```rust
use std::sync::{Arc, RwLock};
use std::thread;

// Manual Arc + RwLock — mudah salah
let data = Arc::new(RwLock::new(Vec::new()));
let data_clone = data.clone();

thread::spawn(move || {
    let mut lock = data_clone.write().unwrap();  // bisa panic jika lock poisoned
    lock.push(42);
    // lupa drop lock? → deadlock
});
```

**Masalah:**
- Setiap akses butuh `write().unwrap()` atau `read().unwrap()` — **boilerplate**.
- Lupa `.unwrap()` dan lock **poisoned**? Program panic.
- Lupa **drop guard**? Deadlock.
- Tidak ada **timeout** — kalau lock di-hold 30 detik, thread menunggu forever.
- Tidak ada **access control** — semua handle punya akses penuh.
- Tidak ada **stats** — tidak tahu berapa kali baca/tulis terjadi.

Dengan `elephant`:

```rust
use elephant::{ElepVec, ElepAdmin};
use std::thread;

let data: ElepVec<i32, ElepAdmin> = ElepVec::new();
let data_clone = data.clone_ref();

thread::spawn(move || {
    data_clone.push(42);  // automatic lock/unlock, tidak perlu manual
    // tidak perlu worry tentang poisoned lock — parking_lot tidak pernah poison
});
```

### Perbedaan Utama

| Aspek | `Arc<RwLock<T>>` manual | elephant |
|-------|--------------------------|----------|
| Lock management | Manual (`write()`, `read()`) | Automatic per method |
| Poison | Bisa panic | Tidak pernah (parking_lot) |
| Access control | Runtime check atau trust | **Compile-time** (typestate) |
| Timeout | Harus implement sendiri | Built-in `*_timeout()` methods |
| Thread safety | Harus ingat `Send + Sync` | Dijamin oleh type system |
| Tipe data siap pakai | Vec, HashMap, String dasar | 17 tipe khusus (queue, stack, bimap, cache, pub/sub, dll) |

---

## Instalasi

```toml
# Cargo.toml
[dependencies]
elephant = { path = "library/elephant" }
```

Untuk `ElepValue` (butuh serde):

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

## Arsitektur

### Bagaimana Data Disimpan

Setiap tipe dalam `elephant` memiliki struktur internal yang sama:

```
ElepVec<i32, ElepAdmin>
    │
    ├── inner: Arc<RwLock<Vec<i32>>>
    │              │
    │              └── Data aktual: [1, 2, 3, 4, 5]
    │
    ├── security: Arc<ElepSecurityConfig>
    │              ├── role: ElepRole
    │              ├── audit: Option<ElepAuditLog>
    │              ├── timeout: Duration
    │              └── stats: Arc<ElepStats>
    │                           ├── reads: AtomicUsize
    │                           ├── writes: AtomicUsize
    │                           └── errors: AtomicUsize
    │
    └── _role: PhantomData<R>   ← tidak menambah ukuran runtime!
```

**Kunci desain:**

- **`Arc`** — reference counting. Banyak thread bisa memiliki "handle" ke data yang sama. Ketika semua handle di-drop, data baru benar-benar dihapus.
- **`RwLock`** — Read-Write Lock. Banyak reader boleh akses bersamaan, tapi writer harus tunggu semua reader selesai. Ini jauh lebih efisien dari Mutex untuk banyak-banyak baca.
- **`PhantomData<R>`** — "ghost" tipe yang ada hanya di compile-time. Tidak menambah bytes ke struct. Ini yang memungkinkan typestate — compiler bisa bedakan `ElepVec<i32, ElepRead>` dari `ElepVec<i32, ElepAdmin>` tanpa biaya runtime.

### Alur Lock

Ketika kamu memanggil method seperti `v.push(1)`, yang terjadi:

```
Thread A memanggil v.push(1)
    │
    ▼
RwLock.write() dipanggil
    │
    ├── Lock tersedia? ──Ya──→ Dapat write lock → push(1) → drop lock
    │
    └── Lock sedang di-hold? ──Ya──→ Thread A di-park (sleep via futex)
                                        │
                                        └── Thread B selesai → wake Thread A
                                            │
                                            └── Thread A dapat lock → push(1)
```

### Alur Timeout

Method `*_timeout()` menggunakan `std::thread::scope` + `thread::park_timeout`:

```
v.push_timeout(42, Duration::from_millis(100))
    │
    ├── Spawn thread baru (scope = otomatis join)
    │       │
    │       └── Thread baru: push(42) → selesai → signal done
    │
    └── Thread utama: park_timeout(100ms)
            │
            ├── Signal diterima sebelum timeout? → Ok(())
            └── Timeout tanpa signal? → Err(ElepError::LockTimeout)
```

**Keuntungan approach ini:**
- Thread utama **tidak spin** (tidak coba-coba terus). Tidur di futex — CPU usage = 0% saat menunggu.
- `thread::scope` menjamin thread spawned otomatis di-join — tidak ada thread leak.
- Tidak perlu `tokio` atau async runtime — bekerja di context sync biasa.

---

## Compile-Time Safety (Typestate Pattern)

### Konsep

`R` di `ElepVec<T, R>` menentukan **level akses**. Compiler memeriksa apakah method boleh dipanggil berdasarkan `R`. Jika tidak boleh, **compile error** — bukan runtime panic.

Ini disebut **typestate pattern**: "state" (dalam hal ini, level akses) di-encode sebagai tipe, sehingga compiler bisa memeriksanya.

### 3 Level Akses

```
                     ┌──────────────────────────────────────┐
                     │              Akses                   │
     ┌───────────────┼──────────┬──────────┬───────────────┤
     │ Level         │  Baca    │  Tulis   │  Admin        │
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

- `ElepCanRead` — implementasi untuk ElepRead, ElepReadWrite, ElepAdmin
- `ElepCanWrite` — implementasi untuk ElepReadWrite, ElepAdmin
- `ElepCanAdmin` — implementasi untuk ElepAdmin saja

### Contoh Compile Error

```rust
let v: ElepVec<i32, ElepRead> = ElepVec::readonly();
v.push(1);  // ❌ COMPILE ERROR:
            // method `push` not found for struct `ElepVec<i32, ElepRead>`
            // the trait `ElepCanWrite` is not implemented for `ElepRead`
```

Compiler secara eksplisit memberitahu bahwa `ElepRead` tidak memiliki akses `push`. Tidak ada cara untuk bypass ini — bahkan dengan `unsafe` sekalipun, kamu tidak bisa memanggil `push` pada `ElepVec<T, ElepRead>`.

### Default Role

Jika tidak specify role, default = `ElepAdmin` (full access):

```rust
let v: ElepVec<i32> = ElepVec::new();  // default ElepAdmin
v.push(1);   // ✅
v.clear();   // ✅

let v2: ElepVec<i32, ElepRead> = ElepVec::readonly();  // explicit ElepRead
v2.len();    // ✅
// v2.push(1);  // ❌
```

---

## Tipe Data — 17 Types

Setiap bagian tipe di bawah mengikuti struktur yang sama:
1. **Masalah** — masalah dunia nyata apa yang diselesaikan tipe ini?
2. **Tanpa elephant** — bagaimana cara manual pakai `Arc<RwLock<...>>` dan kenapa itu menyakitkan
3. **Dengan elephant** — pendekatan bersih dengan elephant
4. **Penjelasan kode** — langkah demi langkah, apa yang dilakukan setiap baris
5. **Kapan pakai / Kapan tidak**
6. **Tabel method**

---

### 1. ElepVec\<T, R\> — Thread-Safe Vec

**Masalah:** Kamu punya list data yang perlu diakses banyak thread — misalnya, daftar session WebSocket yang aktif, buffer log yang diisi oleh worker thread, atau daftar task yang ditampilkan ke banyak user. Di Rust, kamu tidak bisa begitu saja menaruh `Vec` di dalam `Arc` dan membaginya. Kamu butuh `Vec` di belakang lock.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let sessions: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));

// Thread 1: tambah session — harus ingat write() dan unwrap()
let t1_sessions = sessions.clone();
let t1 = thread::spawn(move || {
    let mut guard = t1_sessions.write().unwrap();  // write lock
    guard.push("session-1".into());
    // Kalau lupa unwrap? Lock poisoned → panic.
    // Kalau guard tidak di-drop sebelum write berikutnya? Deadlock.
});

// Thread 2: baca session — harus pegang read lock
let t2_sessions = sessions.clone();
let t2 = thread::spawn(move || {
    let guard = t2_sessions.read().unwrap();  // read lock
    println!("Sessions: {:?}", *guard);
    // Read lock di-drop otomatis, tapi kalau lupa? Deadlock.
});

t1.join().unwrap();
t2.join().unwrap();
```

**Masalah:**
- Setiap akses butuh `.write().unwrap()` atau `.read().unwrap()` — **banyak boilerplate**.
- Lupa `.unwrap()` dan lock `std` yang **poisoned**? Satu panic merusak semuanya.
- Lupa **drop guard** (misalnya early return tanpa explicit drop)? **Deadlock**.
- Tidak ada **timeout** — kalau lock di-hold 30 detik, thread menunggu forever.
- Tidak ada **access control** — semua handle bisa nulis.
- Tidak ada **stats** — tidak tahu berapa kali baca/tulis.

#### Dengan elephant

```rust
use elephant::{ElepVec, ElepReadWrite, ElepRead};
use std::thread;

// Buat vector dengan akses read-write
let sessions: ElepVec<String, ElepReadWrite> = ElepVec::readwrite();

// Thread 1: tambah session — tidak perlu lock management
let t1 = {
    let s = sessions.clone_ref();
    thread::spawn(move || {
        s.push("session-1".into());  // ✅ lock otomatis, drop otomatis
        // Tidak perlu unwrap. Tidak ada risiko deadlock dari forgotten drops.
    })
};

// Thread 2: akses read-only
let reader: ElepVec<String, ElepRead> = ElepVec::readonly();
let t2 = thread::spawn(move || {
    println!("Len: {}", reader.len());  // ✅ aman, tidak perlu lock manual
});

t1.join().unwrap();
t2.join().unwrap();

println!("Stats — reads: {}, writes: {}", sessions.stats_reads(), sessions.stats_writes());
```

**Kenapa lebih baik:**
- Tidak ada `.write().unwrap()` — lock acquisition dan release **otomatis** di dalam setiap method.
- **parking_lot** tidak pernah poison — tidak ada risiko panic dari poisoned lock.
- `clone_ref()` berbagi data yang **sama**, tapi kamu bisa buat handle dengan **level akses berbeda**.
- **Stats built-in** — `stats_reads()`, `stats_writes()`, `stats_errors()`.
- **Timeout** — setiap method punya versi `_timeout()`.

#### Penjelasan kode langkah demi langkah

```rust
// Langkah 1: Buat ElepVec dengan akses ReadWrite
let v: ElepVec<i32, ElepReadWrite> = ElepVec::readwrite();
```
Baris ini membuat `ElepVec` baru dengan level akses `ElepReadWrite`. Di dalamnya, Rust mengalokasikan `Arc<RwLock<Vec<i32>>>`. Saat kamu `clone_ref()`, data tidak di-copy — hanya Arc counter yang di-increment.

```rust
// Langkah 2: Push item — tidak perlu lock manual
v.push(10);
v.push(20);
v.push(30);
```
Setiap `push()` melakukan:
1. **Acquire write lock** pada RwLock internal
2. Panggil `Vec::push()` pada vector di dalamnya
3. **Drop lock** otomatis saat method selesai

Jika thread lain sedang hold write lock, thread ini **tidur** (via futex) sampai lock tersedia. Tidak ada busy-waiting.

**Output setelah ini:** `v` berisi `[10, 20, 30]`

```rust
// Langkah 3: Baca item
println!("Pertama: {:?}", v.get(0));   // Output: Some(10)
println!("Total: {}", v.len());        // Output: 3
```
`get(0)` acquire **read lock**, clone elemen di index 0, drop lock, return `Some(10)`. Multiple thread bisa panggil `get()` bersamaan karena mereka hanya butuh read lock.

```rust
// Langkah 4: Cari dan update
let found = v.find(|x| *x == 20);
// Output: found = Some(20)

v.update(|x| *x == 20, |_| 25);
// Output: v = [10, 25, 30]
```
`find()` iterate vector di bawah read lock, return elemen pertama yang cocok. `update()` acquire write lock, temukan elemen pertama yang cocok dengan predicate, lalu transform pakai closure. Return `true` jika ada yang di-update.

```rust
// Langkah 5: Hapus berdasarkan predicate
let removed = v.remove(|x| *x == 10);
// Output: removed = Some(10), v = [25, 30]
```
`remove()` acquire write lock, cari elemen pertama yang cocok, hapus dan return. Kalau tidak cocok, return `None`.

```rust
// Langkah 6: Clone ref — berbagi data, bukan clone data
let v2 = v.clone_ref();  // murah — hanya increment Arc counter
thread::spawn(move || {
    v2.push(40);
}).join().unwrap();
println!("Len baru: {}", v.len());  // Output: 4 (data yang sama!)
```
`clone_ref()` membuat handle baru ke data yang **sama**. Tidak meng-clone vector. Handle baru bisa dikirim ke thread lain. Mutasi melalui satu handle terlihat di semua handle.

```rust
// Langkah 7: Stats tracking
println!("Reads: {}", v.stats_reads());   // Output: 4 (get, len, find, find)
println!("Writes: {}", v.stats_writes()); // Output: 4 (3x push, 1x update, 1x remove = 5)
```
Setiap operasi baca/tulis tercatat secara atomic. Berguna untuk debugging dan monitoring.

#### Kapan pakai
- Banyak thread perlu baca/tulis list yang terurut
- Daftar session, buffer log, daftar task bersama
- Order penting (ada index)
- Sering append, kadang remove dari tengah

#### Kapan TIDAK pakai
- Butuh FIFO → gunakan `ElepQueue`
- Butuh LIFO → gunakan `ElepStack`
- Butuh unique values → gunakan `HashSet` (atau `ElepMap<K, ()>`)
- Butuh prioritas → gunakan `ElepPriorityQueue`

#### Method

**READ (semua role — ElepRead, ElepReadWrite, ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `len()` | Menghitung jumlah elemen | `usize` |
| `is_empty()` | Mengecek apakah kosong | `bool` |
| `get(i)` | Mengambil elemen di index `i` | `Option<T>` |
| `get_all()` | Clone seluruh isi ke Vec baru | `Vec<T>` |
| `to_vec()` | Clone seluruh isi ke Vec baru | `Vec<T>` |
| `find(pred)` | Cari elemen pertama yang cocok | `Option<T>` |
| `find_index(pred)` | Cari index elemen pertama yang cocok | `Option<usize>` |
| `contains(pred)` | Cek apakah ada elemen yang cocok | `bool` |
| `for_each(f)` | Iterasi semua elemen, panggil `f` untuk setiap | `()` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `push(item)` | Tambah item di akhir | `()` |
| `insert(i, item)` | Sisipkan item di index `i` | `()` |
| `remove(pred)` | Hapus elemen PERTAMA yang cocok | `Option<T>` |
| `remove_all(pred)` | Hapus SEMUA elemen yang cocok | `Vec<T>` |
| `update(pred, f)` | Transform elemen yang cocok | `bool` |
| `retain(pred)` | Pertahankan hanya yang cocok | `()` |
| `swap(a, b)` | Tukar posisi elemen | `()` |
| `dedup()` | Hapus duplikat bersebelahan | `()` |

**ADMIN-ONLY (ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `replace(new_list)` | Ganti seluruh isi | `()` |
| `clear()` | Hapus semua elemen | `()` |

**Versi timeout:** Setiap method di atas punya versi `_timeout()`, contoh: `push_timeout(item, Duration)`, `get_timeout(index, Duration)`. Return `Result<_, ElepError>` dan timeout jika lock tidak bisa diambil dalam durasi yang diberikan.

---

### 2. ElepMap\<K, V, R\> — Thread-Safe HashMap

**Masalah:** Kamu butuh key-value store yang diakses banyak thread — misalnya, cache session user, konfigurasi bersama, atau connection pool. `HashMap` standar tidak bisa dibagi langsung antar thread.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use std::thread;

let map: Arc<RwLock<HashMap<String, i32>>> = Arc::new(RwLock::new(HashMap::new()));

let m1 = map.clone();
let t1 = thread::spawn(move || {
    let mut g = m1.write().unwrap();
    g.insert("Alice".into(), 25);
    // Kalau g.insert panic? Lock tetap poisoned.
});

let m2 = map.clone();
let t2 = thread::spawn(move || {
    let g = m2.read().unwrap();
    println!("{:?}", g.get("Alice"));
    // Harus hold read lock — mencegah writer manapun
});

t1.join().unwrap();
t2.join().unwrap();
```

**Masalah:**
- Setiap operasi butuh `write().unwrap()` / `read().unwrap()` eksplisit.
- **Poison risk** — kalau thread panic sambil hold write lock, lock poisoned. Semua akses berikutnya panic juga.
- Tidak bisa kasih thread **akses read-only** di compile time — cuma bisa percaya dia tidak akan panggil `write()`.
- Tidak ada `entry().or_insert()` yang mudah dipakai di bawah lock (kamu harus hold lock di beberapa operasi).
- Tidak ada timeout kalau lock contended.
- Tidak ada stats.

#### Dengan elephant

```rust
use elephant::{ElepMap, ElepReadWrite};
use std::thread;

let m: ElepMap<String, i32, ElepReadWrite> = ElepMap::readwrite();

// Thread 1: insert data
let m1 = m.clone_ref();
thread::spawn(move || {
    m1.insert("Alice".into(), 25);
}).join().unwrap();

// Thread 2: baca data
let m2 = m.clone_ref();
thread::spawn(move || {
    let age = m2.get(&"Alice".into());
    println!("{:?}", age);  // Some(25)
}).join().unwrap();

// entry_or_insert — atomic check-and-set
let val = m.entry_or_insert("Bob".into(), 30);
println!("{}", val);  // 30

let val2 = m.entry_or_insert("Bob".into(), 99);
println!("{}", val2);  // 30 (existing value, tidak ditimpa)
```

**Kenapa lebih baik:**
- **Tidak ada lock management** — setiap method handle lock otomatis.
- **Typestate safety** — buat handle read-only dengan `ElepMap::readonly()` dan compiler mencegah write.
- `entry_or_insert()` — atomic "insert if absent" dalam satu panggilan. Dengan raw `Arc<RwLock<HashMap>>`, kamu harus hold write lock di dua operasi.
- **Built-in stats** — `stats_reads()`, `stats_writes()`.
- **Timeout variants** — `insert_timeout()`, `get_timeout()`.

#### Penjelasan kode langkah demi langkah

```rust
// Langkah 1: Buat map dengan ReadWrite access
let m: ElepMap<String, i32, ElepReadWrite> = ElepMap::readwrite();
```
Ini mengalokasikan `Arc<RwLock<HashMap<String, i32>>>` kosong di heap. Handle ini bisa baca dan tulis.

```rust
// Langkah 2: Insert key-value pairs
m.insert("Alice".into(), 25);
m.insert("Bob".into(), 30);
```
Setiap `insert()`:
1. Acquire **write lock**
2. Insert ke HashMap internal
3. **Drop lock**

Return `Option<V>` — `Some(old_value)` jika key sudah ada, `None` jika baru.

```rust
// Langkah 3: Baca tanpa lock management
let age = m.get(&"Alice".into());
// Output: age = Some(25)
```
`get()` acquire **read lock**, clone value, drop lock. Multiple thread bisa panggil `get()` bersamaan.

```rust
// Langkah 4: Update existing value
m.update(&"Bob".into(), |v| v + 1);
// Output: Bob sekarang 31
```
`update()` acquire **write lock**, cari key, apply transform function. Return `true` jika key ada, `false` jika tidak.

```rust
// Langkah 5: Atomic insert-if-absent
let diana = m.entry_or_insert("Diana".into(), 28);
// Output: diana = 28 (di-insert)

let diana2 = m.entry_or_insert("Diana".into(), 99);
// Output: diana2 = 28 (existing, tidak ditimpa)
```
`entry_or_insert()` atomic — write lock di-hold untuk seluruh operasi. Tidak ada thread lain yang bisa insert di antara "check" dan "insert".

```rust
// Langkah 6: Remove
let removed = m.remove(&"Alice".into());
// Output: removed = Some(25)
```

```rust
// Langkah 7: Thread safety — clone_ref untuk sharing
let m2 = m.clone_ref();  // murah — Arc increment
thread::spawn(move || {
    println!("Keys: {:?}", m2.keys());
}).join().unwrap();
```

#### Kapan pakai
- Key-value lookup oleh banyak thread
- Session user, config map, cache
- Key unik per entry

#### Kapan TIDAK pakai
- Butuh bidirectional lookup → gunakan `ElepBiMap`
- Butuh multiple values per key → gunakan `ElepMultiMap`
- Butuh TTL/expiry → gunakan `ElepCache`

#### Method

**READ (semua role):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `len()` | Jumlah pasangan | `usize` |
| `is_empty()` | Cek kosong | `bool` |
| `get(key)` | Ambil value berdasarkan key | `Option<V>` |
| `get_all()` | Clone seluruh map | `HashMap<K, V>` |
| `contains_key(key)` | Cek apakah key ada | `bool` |
| `keys()` | Ambil semua key | `Vec<K>` |
| `values()` | Ambil semua value | `Vec<V>` |
| `to_hashmap()` | Clone ke HashMap baru | `HashMap<K, V>` |
| `for_each(f)` | Iterasi semua pasangan | `()` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `insert(key, val)` | Tambah/update value | `Option<V>` |
| `extend(map)` | Tambah banyak pasangan | `()` |
| `remove(key)` | Hapus berdasarkan key | `Option<V>` |
| `update(key, f)` | Ubah value dengan function `f` | `bool` |
| `entry_or_insert(key, val)` | Insert jika belum ada | `V` |
| `clear()` | Hapus semua | `()` |

---

### 3. ElepString\<R\> — Thread-Safe String

**Masalah:** Multiple thread perlu baca dan tulis teks bersama — misalnya, buffer log global yang menampung pesan dari semua thread, atau string konfigurasi yang di-update secara dinamis.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let log: Arc<RwLock<String>> = Arc::new(RwLock::new(String::new()));

let t1 = {
    let log = log.clone();
    thread::spawn(move || {
        let mut g = log.write().unwrap();
        g.push_str("Thread 1 started\n");
        // Harus drop g sebelum operasi berikutnya, atau deadlock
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

**Masalah:**
- Setiap write butuh `write().unwrap()` — gampang lupa, gampang deadlock.
- Tidak ada `contains()`, `starts_with()`, `ends_with()` yang bekerja antar thread — kamu harus tulis sendiri.
- Tidak ada perbedaan di compile-time antara handle read-only dan read-write.

#### Dengan elephant

```rust
use elephant::ElepString;
use std::thread;

let log: ElepString = ElepString::new();  // default = ElepAdmin

// Share dengan worker thread
let log2 = log.clone_ref();
thread::spawn(move || {
    log2.push_str("Worker started\n");
}).join().unwrap();

// Baca dari main thread
println!("Log: {}", log.as_str());  // "Worker started\n"

// Cek konten
assert!(log.contains("Worker"));
assert!(log.starts_with("Worker"));
```

**Kenapa lebih baik:**
- **Method spesifik String** — `contains()`, `starts_with()`, `ends_with()`, `chars()`, `truncate()`, `insert_str()` semuanya bekerja antar thread.
- Tidak ada lock management — push, replace, truncate semua handle locking internal.
- **Typestate** — buat handle read-only dengan `ElepString::readonly()` untuk mencegah modifikasi di compile time.
- Stats tracking built-in.

#### Penjelasan kode langkah demi langkah

```rust
// Langkah 1: Buat string dengan akses penuh (default)
let s: ElepString = ElepString::from("Hello");
```
Membuat `ElepString` dengan `ElepAdmin` (default). Isi: "Hello".

```rust
// Langkah 2: Modifikasi — push_str, replace, push
s.push_str(", World!");  // s = "Hello, World!"
s.replace("World", "Rust");  // s = "Hello, Rust!"
s.push('!');  // s = "Hello, Rust!!"
```
Method `replace()` bekerja dengan:
1. Baca string saat ini di bawah **read lock**
2. Panggil `String::replace()` pada clone
3. Tulis string baru di bawah **write lock**

Pola read→write ini aman karena tidak ada writer lain yang bisa menyela (write lock di-hold pada langkah 3).

```rust
// Langkah 3: Baca — semua method aman
let len = s.len();        // 12
let chars = s.chars();    // ['H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'u', 's', 't', '!']
assert!(s.starts_with("Hello"));
assert!(s.ends_with("!"));
```

```rust
// Langkah 4: Clone ref untuk sharing
let s2 = s.clone_ref();
thread::spawn(move || {
    s2.truncate(7);  // s menjadi "Hello, " (kedua handle melihat perubahan)
}).join().unwrap();
println!("{}", s.as_str());  // "Hello, "
```

#### Kapan pakai
- Buffer log bersama antar thread
- String konfigurasi yang sering dibaca, jarang ditulis
- Teks kolaboratif — banyak thread berkontribusi ke string yang sama

#### Kapan TIDAK pakai
- Cuma butuh counter sederhana → `ElepCounter`
- Butuh data terstruktur → `ElepMap` atau `ElepValue`
- Single-threaded → cukup pakai `String`

#### Method

**READ (semua role):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `len()` | Panjang string (bytes) | `usize` |
| `is_empty()` | Cek kosong | `bool` |
| `as_str()` | Clone isi string | `String` |
| `get_all()` | Clone seluruh isi | `String` |
| `contains(pat)` | Cek apakah mengandung pola | `bool` |
| `starts_with(pat)` | Cek prefix | `bool` |
| `ends_with(pat)` | Cek suffix | `bool` |
| `chars()` | Ambil semua karakter | `Vec<char>` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `push_str(s)` | Tambah string di akhir | `()` |
| `push(c)` | Tambah satu karakter | `()` |
| `replace(from, to)` | Ganti semua kemunculan `from` | `()` |
| `clear()` | Kosongkan string | `()` |
| `truncate(len)` | Potong hingga `len` bytes | `()` |
| `insert_str(i, s)` | Sisipkan string di posisi `i` | `()` |

---

### 4. ElepValue\<R\> — Thread-Safe JSON Value (serde)

**Masalah:** Kamu butuh data JSON yang bisa diakses banyak thread — misalnya, cache response API, konfigurasi bersama dalam format JSON, atau session data dengan tipe campuran.

> **Catatan:** Hanya tersedia dengan feature `serde`.

#### Tanpa elephant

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

**Masalah:** Setiap akses butuh lock manual. Update nested JSON butuh read lalu write — di antara dua operasi itu, data bisa berubah. Tidak ada compile-time access levels.

#### Dengan elephant

```rust
use elephant::ElepValue;
use serde_json::json;

let v: ElepValue = ElepValue::new();  // ElepAdmin, mulai sebagai null

// Set nilai kompleks
v.set(json!({"name": "Alice", "scores": [90, 85, 95]}));

// Baca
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

#### Method

**READ (semua role):** `get()`, `get_all()`, `as_str()`, `as_i64()`, `as_f64()`, `as_bool()`, `is_null()`, `as_object()`, `as_array()`.

**WRITE (ElepReadWrite + ElepAdmin):** `set(val)`, `clear()`, `update(f)`.

---

### 5. ElepQueue\<T, R\> — FIFO Queue

**Masalah:** Kamu butuh antrian **First-In-First-Out** yang dibagi antar thread. Misalnya, task queue di mana worker thread mengambil task sesuai urutan masuk. Dengan raw `Arc<RwLock<Vec<T>>>`, kamu harus push di akhir dan `remove(0)` dari depan — tapi `remove(0)` adalah O(n) dan butuh lock manual.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::thread;

let queue: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));

// Producer — harus ingat write() dan unwrap()
let p = queue.clone();
thread::spawn(move || {
    p.write().unwrap().push("task-1".into());
    // Kalau lupa unwrap? Lock poisoned → panic
}).join().unwrap();

// Consumer — harus baca dan hapus manual
let c = queue.clone();
thread::spawn(move || {
    let mut guard = c.write().unwrap();  // write lock needed untuk remove(0)
    if !guard.is_empty() {
        let task = guard.remove(0);  // O(n) — menggeser semua elemen
        println!("Processing: {}", task);
    }
    // Guard harus di-drop atau thread lain tidak bisa akses
}).join().unwrap();
```

**Masalah:**
- `remove(0)` adalah **O(n)** — setiap pop menggeser semua elemen. Untuk queue 10.000 item, setiap pop meng-copy ~9.999 elemen.
- Lock management manual — `write().unwrap()` di producer dan consumer.
- **Tidak bisa peek** tanpa juga remove — `first()` di bawah read lock bisa dilakukan tapi verbose.
- Consumer harus hold **write lock** cuma untuk cek kosong (karena `remove(0)` butuh write). Ini memblokir semua reader.

#### Dengan elephant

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

// Peek tanpa remove
q.push("task-3".into());
println!("Depan: {:?}", q.peek());  // Some("task-3")

// Drain semua
let all = q.drain();
println!("{:?}", all);  // ["task-3"]
```

**Kenapa lebih baik:**
- `pop()` menggunakan `remove(0)` — sama dengan manual, TAPI API-nya bersih dan aman.
- **`peek()`** — lihat elemen depan tanpa menghapus. Acquire **read lock**, bukan write lock.
- **`drain()`** — ambil semua elemen secara atomic. Return `Vec<T>` dan queue jadi kosong.
- Tidak ada lock management, tidak ada unwrap, tidak ada poison risk.
- **Built-in stats** — `stats_reads()`, `stats_writes()`.

#### Penjelasan kode langkah demi langkah

```rust
// Langkah 1: Buat FIFO queue
let q: ElepQueue<String, ElepReadWrite> = ElepQueue::readwrite();

// Langkah 2: Tambah item
q.push("first".into());
q.push("second".into());
q.push("third".into());
```
Setiap `push()` acquire **write lock**, push ke Vec, drop lock. Elemen baru selalu di akhir.

```rust
// Langkah 3: Peek — lihat depan tanpa hapus
println!("Depan: {:?}", q.peek());  // Some("first")
println!("Panjang: {}", q.len());   // 3
```
`peek()` menggunakan **read lock** — banyak thread bisa peek bersamaan tanpa saling blokir.

```rust
// Langkah 4: Pop — ambil dan hapus dari depan
let item = q.pop();
println!("{:?}", item);  // Some("first")
// Queue sekarang: ["second", "third"]
```
`pop()` acquire **write lock** (karena `remove(0)` memutasi Vec), hapus elemen index 0, return dia. Kalau queue kosong, return `None`.

```rust
// Langkah 5: Drain — ambil semua secara atomic
let remaining = q.drain();
// Output: remaining = ["second", "third"], queue kosong
```
`drain()` menggunakan `std::mem::take` — menukar Vec internal dengan Vec kosong. Ini **O(1)** — tidak ada copy elemen. Isi lama di-return sebagai `Vec<T>`.

```rust
// Langkah 6: Thread safety
let q2 = q.clone_ref();
thread::spawn(move || {
    q2.push("from thread".into());
}).join().unwrap();
```

#### Kapan pakai
- **Task queue** — worker ambil task sesuai urutan FIFO
- **Producer-consumer** — satu/lebih thread produksi, satu/lebih konsumsi
- **BFS** (Breadth-First Search) — antrian node
- **Ordered processing** — first come, first served
- **Buffer antar thread** dengan jaminan urutan

#### Kapan TIDAK pakai
- Butuh prioritas → gunakan `ElepPriorityQueue`
- Butuh LIFO → gunakan `ElepStack`
- Butuh random access by index → gunakan `ElepVec`
- Butuh buffer tetap → gunakan `ElepRingBuf`

#### Method

**READ (semua role):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `peek()` | Lihat elemen depan tanpa menghapus | `Option<T>` |
| `len()` | Jumlah elemen dalam queue | `usize` |
| `is_empty()` | Cek apakah queue kosong | `bool` |

**WRITE (ElepReadWrite + ElepAdmin):**

| Method | Apa yang Dilakukan | Return |
|--------|-------------------|--------|
| `push(item)` | Tambah elemen di belakang queue | `()` |
| `pop()` | Ambil dan hapus elemen depan | `Option<T>` |
| `clear()` | Hapus semua elemen | `()` |
| `drain()` | Ambil semua elemen, kosongkan queue | `Vec<T>` |

---

### 6. ElepStack\<T, R\> — LIFO Stack

**Masalah:** Kamu butuh stack **Last-In-First-Out** yang dibagi antar thread — misalnya, sistem undo/redo, stack expression untuk parser, atau frontier traversal DFS.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};

let stack: Arc<RwLock<Vec<i32>>> = Arc::new(RwLock::new(Vec::new()));

// Push
stack.write().unwrap().push(10);
stack.write().unwrap().push(20);

// Pop
let val = stack.write().unwrap().pop();  // Some(20)
```

**Masalah:** Setiap push/pop butuh `write().unwrap()` eksplisit. **Deadlock risk** — kalau kamu hold read lock dan coba dapat write lock (atau sebaliknya), deadlock. Tidak ada peek tanpa write lock.

#### Dengan elephant

```rust
use elephant::{ElepStack, ElepReadWrite};

let s: ElepStack<i32, ElepReadWrite> = ElepStack::readwrite();

s.push(10);
s.push(20);
s.push(30);

println!("Puncak: {:?}", s.peek());  // Some(30)
println!("Ukuran: {}", s.len());     // 3

while let Some(val) = s.pop() {
    println!("{}", val);  // 30, 20, 10
}
```

**Kenapa lebih baik:** API `push()`/`pop()`/`peek()` bersih. `peek()` pakai **read lock**. `drain()` atomic. Typestate access control.

#### Penjelasan kode

```rust
let s: ElepStack<i32, ElepReadWrite> = ElepStack::readwrite();
s.push(10);
s.push(20);
s.push(30);
// Stack: [10, 20, 30] — 30 adalah puncak
```

```rust
println!("Puncak: {:?}", s.peek());   // Some(30)
// peek() menggunakan read lock — tidak blokir reader lain
```

```rust
// Pop LIFO
println!("{}", s.pop().unwrap());  // 30
println!("{}", s.pop().unwrap());  // 20
println!("{}", s.pop().unwrap());  // 10
// Stack kosong, s.pop() = None
```
`pop()` menggunakan `Vec::pop()` yang O(1) — cukup hapus elemen terakhir. Tidak ada shifting seperti Queue.

```rust
// Simulasi Undo/Redo
let undo: ElepStack<String, ElepReadWrite> = ElepStack::readwrite();
undo.push("insert 'a'".into());
undo.push("delete 'b'".into());
let last = undo.pop();  // Some("delete 'b'") — undo yang paling terakhir
```

#### Kapan pakai
- **Undo/redo** — aksi terakhir di-undo duluan
- **Expression evaluation** — operator stack untuk calculator/parser
- **DFS** — stack-based traversal
- **Backtracking** — coba sesuatu, backtrack saat gagal
- **Bracket matching** — `{[()]}` validation

#### Kapan TIDAK pakai
- Butuh FIFO → `ElepQueue`
- Butuh prioritas → `ElepPriorityQueue`
- Butuh random access → `ElepVec`

#### Method

**READ (semua role):** `peek()`, `len()`, `is_empty()`.

**WRITE (ElepReadWrite + ElepAdmin):** `push(item)`, `pop()`, `clear()`, `drain()`.

---

### 7. ElepBiMap\<K, V, R\> — Bidirectional Map

**Masalah:** Kamu butuh lookup di **dua arah** — given ID, cari nama; given nama, cari ID. Key dan value harus unique. Dengan Rust biasa, kamu butuh dua `HashMap` dan menjaga sinkronisasi manual.

#### Tanpa elephant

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

// Insert — harus update KEDUA map secara atomic
{
    let mut g = bimap.write().unwrap();
    g.left.insert(1, "Alice".into());
    g.right.insert("Alice".into(), 1);
    // Kalau satu insert sukses dan satunya gagal, map jadi inkonsisten!
}

// Lookup dari value
{
    let g = bimap.read().unwrap();
    let id = g.right.get("Alice");  // Some(&1)
}
```

**Masalah:**
- **Sinkronisasi manual** — setiap insert harus update dua HashMap. Kalau error di antara dua insert, bimap **corrupted**.
- **Duplicate handling** — kalau key 1 → "Alice" dan key 2 juga → "Alice", kamu harus hapus manual. Logika ini rawan error.
- **Banyak boilerplate** untuk yang seharusnya sekali panggil `insert()`.

#### Dengan elephant

```rust
use elephant::{ElepBiMap, ElepReadWrite};

let b: ElepBiMap<u32, String, ElepReadWrite> = ElepBiMap::readwrite();

// Insert atomic — kedua map diupdate di bawah satu write lock
b.insert(1, "Alice".into());
b.insert(2, "Bob".into());

// Lookup by key
let name = b.get_by_key(&1);           // Some("Alice")

// Reverse lookup — by value
let id = b.get_by_value(&"Bob".into());  // Some(2)

// Uniqueness — insert duplicate value akan replace key lama
b.insert(3, "Alice".into());  // 1→Alice dihapus, 3→Alice ditambah
// Sekarang: {2: "Bob", 3: "Alice"}
```

**Kenapa lebih baik:**
- **Insert atomic** — kedua map diupdate di bawah **satu write lock**. Tidak ada risiko inkonsistensi.
- **Duplicate handling otomatis** — kalau key sudah ada, value lama dihapus dari right map. Kalau value sudah ada, key lama dihapus dari left map.
- **Reverse lookup** — `get_by_value()` cari di right map O(1).
- Tidak ada lock management.

#### Penjelasan kode

```rust
let b: ElepBiMap<u32, String, ElepReadWrite> = ElepBiMap::readwrite();

// Insert pasangan ID↔Nama
b.insert(1, "Alice".into());
b.insert(2, "Bob".into());
```
`insert()` bekerja secara atomic:
1. Acquire **write lock**
2. Jika key 1 sudah punya value (misalnya "Charlie"), hapus "Charlie" dari right map
3. Jika value "Alice" sudah punya key (misalnya 5), hapus key 5 dari left map
4. Insert (1, "Alice") di left map
5. Insert ("Alice", 1) di right map
6. Drop lock

Dengan jaminan atomic ini, tidak mungkin left dan right tidak sinkron.

```rust
// Cari dari ID
let name = b.get_by_key(&1);  // Some("Alice")

// Cari dari Nama (reverse!)
let id = b.get_by_value(&"Bob".into());  // Some(2)
```
`get_by_key()` cari di left map. `get_by_value()` cari di right map. Keduanya O(1) — hashmap lookup.

```rust
// Duplicate value — otomatis handle
b.insert(3, "Alice".into());
// Sebelum: {1→Alice, 2→Bob}
// Sesudah: {3→Alice, 2→Bob}
// 1→Alice dihapus karena "Alice" sudah terdaftar
```

```rust
// Remove by key
b.remove_by_key(&3);  // true — hapus 3→Alice
// Sekarang: {2: "Bob"}

// Remove by value
b.remove_by_value(&"Bob".into());  // true
// Sekarang: kosong
```

#### Kapan pakai
- **ID↔Name mapping** — cari user dari ID atau username
- **Code↔Description** — kode error ↔ pesan error
- **DNS cache** — domain ↔ IP (one-to-one)
- **Lookup table** di mana kedua sisi harus unique

#### Kapan TIDAK pakai
- Satu sisi boleh duplikat → `ElepMultiMap`
- Hanya butuh lookup satu arah → `ElepMap` (lebih sederhana)
- Butuh TTL/expiry → `ElepCache`

#### Method

**READ (semua role):** `get_by_key(key)`, `get_by_value(value)`, `contains_key(key)`, `contains_value(value)`, `len()`, `is_empty()`, `keys()`, `values()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value)`, `remove_by_key(key)`, `remove_by_value(value)`, `clear()`.

---

### 8. ElepMultiMap\<K, V, R\> — Multi-Value Map

**Masalah:** Kamu butuh map di mana setiap key bisa punya **banyak value** — misalnya, tags per artikel, kategori dengan banyak item, atau inverted index untuk search.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;

let mmap: Arc<RwLock<HashMap<String, Vec<String>>>> = Arc::new(RwLock::new(HashMap::new()));

// Insert — harus handle "entry or default" manual
{
    let mut g = mmap.write().unwrap();
    g.entry("fruits".into()).or_default().push("apple".into());
}

// Remove satu value — hapus dari Vec, kalau kosong hapus key
{
    let mut g = mmap.write().unwrap();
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

**Masalah:**
- Insert verbose — `entry().or_default().push()` di bawah lock.
- Remove lebih parah — 10+ baris boilerplate untuk hapus satu value.
- Gampang lupa cleanup (misal hapus key kalau Vec kosong).

#### Dengan elephant

```rust
use elephant::{ElepMultiMap, ElepReadWrite};

let m: ElepMultiMap<String, String, ElepReadWrite> = ElepMultiMap::readwrite();

// Insert
m.insert("fruits".into(), "apple".into());
m.insert("fruits".into(), "banana".into());

// Get semua value untuk key
let fruits = m.get(&"fruits".into());
// Some(["apple", "banana"])

// Hapus satu value spesifik
m.remove(&"fruits".into(), &"apple".into());
// fruits → ["banana"]

// Hapus semua value untuk key
m.remove_all(&"fruits".into());
// Key "fruits" hilang
```

**Kenapa lebih baik:**
- `insert()` handle "entry or default" secara internal.
- `remove()` handle hapus value DAN cleanup key kalau Vec kosong.
- `remove_all()` hapus seluruh key dalam satu panggilan.
- Tidak ada lock management manual.

#### Method

**READ (semua role):** `get(key)`, `contains(key)`, `contains_value(key, value)`, `len()`, `is_empty()`, `keys()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value)`, `remove(key, value)`, `remove_all(key)`, `clear()`.

---

### 9. ElepRingBuf\<T, R\> — Circular Buffer

**Masalah:** Kamu butuh buffer **ukuran tetap** yang otomatis menimpa data terlama saat penuh. Misalnya, menyimpan 100 log entry terakhir, 60 detik metrics terakhir, atau buffer audio real-time.

#### Tanpa elephant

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

// Push — harus implement logika circular sendiri!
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

**Masalah:**
- **Kamu harus implement logika circular buffer sendiri** — head tracking, modulo arithmetic, overwrite detection. Ini rawan error.
- Setiap operasi butuh lock manual.
- Tidak ada `to_vec()` dalam urutan benar — harus tulis sendiri.
- Tidak ada `peek()` by relative index.

#### Dengan elephant

```rust
use elephant::{ElepRingBuf, ElepReadWrite};

let r: ElepRingBuf<i32, ElepReadWrite> = ElepRingBuf::readwrite(3);

r.push(1);
r.push(2);
r.push(3);
println!("{:?}", r.to_vec());  // [1, 2, 3]

r.push(4);  // timpa yang tertua (1)
println!("{:?}", r.to_vec());  // [4, 2, 3]

println!("Kapasitas: {}", r.capacity());  // 3
println!("Penuh: {}", r.is_full());      // true

// Pop yang tertua
let item = r.pop();  // Some(4)
```

**Kenapa lebih baik:**
- **Logika buffer ditangani internal** — head tracking, modulo arithmetic, overwrite. Kamu tinggal panggil `push()`.
- **`to_vec()`** return elemen dalam urutan benar (terlama ke terbaru).
- **`get(index)`** return elemen berdasarkan index relatif (0 = terlama).
- **`is_full()`** memberi tahu apakah buffer sudah penuh.
- Kapasitas tetap di set di konstruktor.

#### Penjelasan kode

```rust
let r: ElepRingBuf<i32, ElepReadWrite> = ElepRingBuf::readwrite(3);
// Buffer internal: [None, None, None], head=0, count=0
```

```rust
r.push(1);  // [1, None, None], head=0, count=1
r.push(2);  // [1, 2, None], head=0, count=2
r.push(3);  // [1, 2, 3], head=0, count=3
```
Setiap push menempatkan elemen di posisi `(head + count) % capacity`. Selama count < capacity, tidak ada overwrite.

```rust
r.push(4);  // [4, 2, 3], head=1, count=3
```
Buffer penuh. `push(4)` menimpa posisi head (index 0, nilai 1) dan head bergerak ke 1.
Sekarang urutan benar: [4, 2, 3] — 4 adalah yang termuda (baru masuk), 2 adalah yang tertua.

```rust
println!("{:?}", r.to_vec());  // [4, 2, 3]
```
`to_vec()` iterate dari head, wrapping around, return elemen dalam urutan yang benar.

```rust
// Sliding window — simpan 5 metric terakhir
let metrics: ElepRingBuf<f64, ElepReadWrite> = ElepRingBuf::readwrite(5);
for i in 0..100 {
    metrics.push(i as f64);
}
println!("Window: {:?}", metrics.to_vec());  // [95, 96, 97, 98, 99]
```
Hanya 5 nilai terakhir yang disimpan. Ini pattern umum untuk sliding window metrics.

#### Kapan pakai
- **Rolling logs** — simpan N log entry terakhir
- **Latest-N cache** — 100 berita terbaru
- **Sliding window** — 60 frame terakhir
- **Metrics window** — 1000 request timestamp terakhir
- **Audio/video buffer** real-time dengan memori terbatas

#### Kapan TIDAK pakai
- Butuh penyimpanan tak terbatas → `ElepVec` atau `ElepQueue`
- Urutan tidak penting → set atau bag
- Butuh kapasitas dinamis → implementasi custom

#### Method

**READ (semua role):** `get(index)`, `len()`, `capacity()`, `is_empty()`, `is_full()`, `to_vec()`.

**WRITE (ElepReadWrite + ElepAdmin):** `push(item)`, `pop()`, `clear()`.

---

### 10. ElepPriorityQueue\<T, R\> — Priority Queue (Min-Heap)

**Masalah:** Kamu butuh antrian di mana **elemen terkecil (prioritas tertinggi) selalu keluar pertama** — misalnya, task scheduler di mana task urgent jalan sebelum task low-priority.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::BinaryHeap;
use std::cmp::Reverse;

let pq: Arc<RwLock<BinaryHeap<Reverse<i32>>>> = Arc::new(RwLock::new(BinaryHeap::new()));

// Push
pq.write().unwrap().push(Reverse(3));

// Pop — harus unwrap Reverse
let val = pq.write().unwrap().pop();  // Some(Reverse(1))
```

**Masalah:**
- `BinaryHeap` di std adalah **max-heap**, jadi butuh `Reverse` wrapper untuk min-heap. Ini membingungkan dan mudah salah.
- Lock management manual.
- Tidak ada peek tanpa write (well, bisa dengan read lock tapi verbose).
- `Reverse` wrapper membuat API tidak intuitif — `pq.write().unwrap().pop()` return `Option<Reverse<i32>>`, bukan `Option<i32>`.

#### Dengan elephant

```rust
use elephant::{ElepPriorityQueue, ElepReadWrite};

let pq: ElepPriorityQueue<i32, ElepReadWrite> = ElepPriorityQueue::readwrite();

pq.push(5);
pq.push(1);
pq.push(3);

println!("Terkecil: {:?}", pq.peek());  // Some(1)

while let Some(val) = pq.pop() {
    println!("{}", val);  // 1, 3, 5 (ascending)
}
```

**Kenapa lebih baik:**
- **Min-heap by default** — tidak perlu `Reverse` wrapper. API langsung return `i32`.
- API bersih — `push()`, `pop()`, `peek()`.
- `peek()` menggunakan read lock.
- `drain()` return semua elemen (tapi tidak sorted — gunakan `pop()` berulang untuk sorted order).

#### Penjelasan kode

```rust
let pq: ElepPriorityQueue<i32, ElepReadWrite> = ElepPriorityQueue::readwrite();
```

```rust
pq.push(5);
pq.push(1);
pq.push(3);
pq.push(2);
pq.push(4);
```
Setiap `push()`:
1. Acquire **write lock**
2. Push item ke Vec
3. **Sift-up** — bandingkan dengan parent, swap jika lebih kecil, ulangi sampai heap property terpenuhi

Heap internal setelah push: `[1, 2, 3, 5, 4]` — elemen terkecil (1) selalu di index 0.

```rust
println!("Terkecil: {:?}", pq.peek());  // Some(1)
```
`peek()` lihat index 0 tanpa menghapus. O(1).

```rust
while let Some(val) = pq.pop() {
    println!("{}", val);  // 1, 2, 3, 4, 5
}
```
Setiap `pop()`:
1. Acquire **write lock**
2. Swap index 0 dengan index terakhir
3. Pop elemen terakhir (yang tadinya di index 0)
4. **Sift-down** — bandingkan parent dengan children, swap dengan yang lebih kecil, ulangi

Item keluar dalam urutan ascending (min-heap).

```rust
// Task scheduling dengan prioritas
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq)]
struct Task {
    priority: u32,
    name: String,
}

let scheduler: ElepPriorityQueue<Task, ElepReadWrite> = ElepPriorityQueue::readwrite();
scheduler.push(Task { priority: 3, name: "low".into() });
scheduler.push(Task { priority: 1, name: "critical".into() });
scheduler.push(Task { priority: 2, name: "normal".into() });

while let Some(task) = scheduler.pop() {
    println!("{}: {}", task.priority, task.name);
    // 1: critical, 2: normal, 3: low
}
```
Implementasi `Ord` pada Task menentukan prioritas. Task dengan `priority` lebih kecil di-pop duluan.

#### Kapan pakai
- **Task scheduling** — shortest job first
- **Dijkstra / A\*** — node dengan jarak terkecil
- **Event simulation** — proses event berdasarkan waktu
- **Merge K sorted streams** — smallest dari K streams
- **Top-K** — heap ukuran K untuk K terbesar/terkecil

#### Kapan TIDAK pakai
- Butuh FIFO → `ElepQueue`
- Butuh LIFO → `ElepStack`
- Butuh sorted iteration → `ElepVec` + sort
- Butuh max-heap → gunakan `std::cmp::Reverse` wrapper

#### Method

**READ (semua role):** `peek()`, `len()`, `is_empty()`.

**WRITE (ElepReadWrite + ElepAdmin):** `push(item)`, `pop()`, `clear()`, `drain()`.

---

### 11. ElepLazy\<T, R\> — Lazy Initialized Value

**Masalah:** Kamu ingin menunda inisialisasi mahal sampai nilai benar-benar diakses. Misalnya, loading file konfigurasi, koneksi database, atau download resource besar — tapi hanya jika seseorang benar-benar membutuhkannya.

#### Tanpa elephant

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

// Akses pertama — logika init yang rumit
{
    let mut g = lazy.write().unwrap();
    if !g.initialized {
        g.data = Some("loaded config".into());
        g.initialized = true;
    }
}

// Akses berikutnya
{
    let g = lazy.read().unwrap();
    if g.initialized {
        println!("{}", g.data.as_ref().unwrap());
    } else {
        panic!("Not initialized");
    }
}
```

**Masalah:**
- **Double-checked locking pattern** — harus check, lock, check lagi. Salah? Race condition.
- **Verbose** — 10+ baris untuk yang seharusnya `get()` atau `init()`.
- **Rawan error** — gampang lupa check initialization, atau tidak handle uninitialized state.

#### Dengan elephant

```rust
use elephant::ElepLazy;
use std::thread;

let config: ElepLazy<String> = ElepLazy::new();

// Inisialisasi sekali — closure jalan hanya sekali
config.init(|| {
    println!("Loading config...");
    "database_url=localhost".into()
});

// Thread-safe access
let c2 = config.clone_ref();
thread::spawn(move || {
    println!("From thread: {}", c2.force_get());
}).join().unwrap();

// Reset untuk reload
config.reset();
config.init(|| "new config".into());
```

**Kenapa lebih baik:**
- **`init(f)`** — closure jalan **tepat sekali** di bawah lock.
- **`get()`** — return `Option<T>`. Kalau belum init, return `None`.
- **`force_get()`** — return `T` langsung, **panic** kalau belum init (pakai kalau kamu yakin sudah init).
- **`reset()`** — admin-only, untuk re-inisialisasi.
- Tidak ada lock management.

#### Method

**READ (semua role):** `get()`, `force_get()`, `is_initialized()`.

**ADMIN-ONLY:** `init(f)`, `reset()`.

---

### 12. ElepCache\<K, V, R\> — Time-based Cache

**Masalah:** Kamu butuh cache hasil komputasi mahal yang harus expire setelah waktu tertentu. Misalnya, cache response API selama 30 detik, atau hasil query database selama 5 menit.

#### Tanpa elephant

```rust
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
}

let cache: Arc<RwLock<HashMap<String, CacheEntry<i32>>>> = Arc::new(RwLock::new(HashMap::new()));

// Get — harus cek expiry manual
{
    let g = cache.read().unwrap();
    if let Some(entry) = g.get("key1") {
        if entry.expires_at > Instant::now() {
            println!("Cached: {}", entry.value);
        }
    }
}
```

**Masalah:**
- **Cek expiry harus manual** — setiap `get()` perlu bandingkan `expires_at` dengan `Instant::now()`.
- **Tidak ada cleanup otomatis** — entry expired tetap di memori sampai dihapus manual.
- **Tidak ada TTL otomatis** — harus hitung `Instant::now() + ttl` sendiri setiap insert.
- Lock management manual.

#### Dengan elephant

```rust
use elephant::ElepCache;
use std::time::Duration;

let c: ElepCache<String, String> = ElepCache::new();  // ElepAdmin

// Insert dengan TTL
c.insert("key1".into(), "value1".into(), Duration::from_secs(5));

// Get — expires_at dicek otomatis
let val = c.get(&"key1".into());
println!("{:?}", val);  // Some("value1")

// Setelah 5 detik
std::thread::sleep(Duration::from_secs(6));
let val = c.get(&"key1".into());
println!("{:?}", val);  // None (expired)

// Cleanup manual (opsional — get() sudah filter expired)
c.cleanup();
```

**Kenapa lebih baik:**
- `get()` **otomatis cek expiry** — entry expired return `None` tanpa cek manual.
- `insert()` **dengan TTL** — kamu specify `Duration`, bukan `Instant`.
- `cleanup()` — hapus semua entry expired dari map (untuk memory management).
- `contains()` juga cek expiry.
- `len()` dan `keys()` hanya menghitung entry yang belum expired.

#### Method

**READ (semua role):** `get(key)`, `contains(key)`, `len()`, `is_empty()`, `keys()`.

**WRITE (ElepReadWrite + ElepAdmin):** `insert(key, value, ttl)`, `remove(key)`, `cleanup()`, `clear()`.

---

### 13. ElepCounter\<R\> — Atomic Counter

**Masalah:** Kamu butuh integer counter thread-safe — misalnya, menghitung request, generate sequence ID, atau tracking resource aktif.

#### Tanpa elephant

```rust
use std::sync::atomic::{AtomicI64, Ordering};

let counter = AtomicI64::new(0);
counter.fetch_add(1, Ordering::SeqCst);  // harus pilih Ordering dengan benar
let val = counter.load(Ordering::SeqCst);
```

**Masalah:**
- **Kompleksitas `Ordering`** — `Relaxed`, `Acquire`, `Release`, `AcqRel`, `SeqCst`. Salah pilih bisa menyebabkan bug halus (memory ordering bugs).
- **Tidak ada access control** — thread mana pun dengan `AtomicI64` bisa modify.
- **Tidak ada admin operations** — tidak bisa "reset" dengan mudah tanpa race condition (technically `store`, tapi aksesnya sama dengan increment).

#### Dengan elephant

```rust
use elephant::{ElepCounter, ElepReadWrite};
use std::thread;

let counter: ElepCounter<ElepReadWrite> = ElepCounter::readwrite(0);

// Banyak thread increment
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

**Kenapa lebih baik:**
- **Tidak perlu pilih `Ordering`** — cukup panggil `inc()` / `dec()` / `get()`.
- **Typestate access control** — handle `ElepRead` cuma bisa `get()`, tidak bisa modify.
- **Admin operations** — `set()` dan `reset()` hanya untuk `ElepAdmin`.
- **clone_ref()** — share counter ke banyak thread dengan murah.

#### Method

**READ (semua role):** `get()`.

**WRITE (ElepReadWrite + ElepAdmin):** `inc(delta)`, `dec(delta)`.

**ADMIN-ONLY:** `set(val)`, `reset()`.

---

### 14. ElepThrottle\<R\> — Rate Limiter

**Masalah:** Kamu perlu membatasi berapa kali operasi bisa dilakukan dalam jendela waktu — misalnya, API rate limiting (max 100 request per detik per user) atau login attempt limiting (max 5 kali per menit).

#### Tanpa elephant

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

// Allow check — sliding window logic manual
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

**Masalah:**
- **Sliding window logic** harus diimplement manual — retain timestamps, compare count dengan max.
- **Lock management manual**.
- **Tidak ada `remaining`/`reset_in`** tanpa kode tambahan.

#### Dengan elephant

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

**Kenapa lebih baik:**
- **Sliding window ditangani internal** — `allow()` bersihkan timestamp lama dan cek limit.
- **`remaining()`** — beri tahu berapa operasi yang masih bisa dilakukan dalam window ini.
- **`reset_in()`** — beri tahu kapan slot baru akan tersedia.
- **`set_limit()`** — admin-only, untuk mengubah rate limit di runtime.

#### Penjelasan kode

```rust
// Throttle: max 3 operasi per 1 detik
let throttle: ElepThrottle = ElepThrottle::new(3, Duration::from_secs(1));
```

```rust
// Setiap panggilan allow():
// 1. Acquire write lock
// 2. Hapus timestamp yang sudah lebih lama dari window (sliding window cleanup)
// 3. Jika jumlah timestamp dalam window < max_ops, catat timestamp baru, return true
// 4. Jika sudah mencapai max_ops, return false
for i in 0..5 {
    if throttle.allow() {
        println!("Request {}: ALLOWED", i);
    }
    thread::sleep(Duration::from_millis(300));
}
// Output:
// Request 0: ALLOWED (t=0.0)
// Request 1: ALLOWED (t=0.3)
// Request 2: ALLOWED (t=0.6)
// Request 3: RATE LIMITED (t=0.9 — sudah 3 dalam 1 detik)
// Request 4: RATE LIMITED (t=1.2 — masih 3 dalam window)
```

#### Kapan pakai
- **API rate limiting** — batasi request per detik per user
- **DDoS prevention** — batasi koneksi per IP
- **Controlled resource access** — batasi query ke database
- **Login attempt limiting** — max 5 attempts per menit

#### Kapan TIDAK pakai
- Butuh simple counter → `ElepCounter`
- Butuh per-user rate limiting → buat instance `ElepThrottle` per user
- Butuh distributed rate limiting → Redis atau implementasi terdistribusi

#### Method

**READ (semua role):** `remaining()`, `reset_in()`.

**WRITE (semua role via `allow()` — butuh write untuk catat timestamp):** `allow()`.

**ADMIN-ONLY:** `set_limit(max_ops, window)`.

---

### 15. ElepMeter\<R\> — Metrics Collector

**Masalah:** Kamu butuh mengumpulkan metrics di seluruh thread — menghitung berapa request tiap endpoint, mengukur latency, melacak error rate. Misalnya, production server yang mengekspos `GET /metrics`.

#### Tanpa elephant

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

**Masalah:**
- **Hanya counter** — tidak ada timing measurement tanpa struct terpisah.
- **Manual entry handling** — `entry().or_insert()` di bawah lock.
- **Tidak ada min/max/avg tracking** — harus implement `TimingData` sendiri.
- Lock management manual.

#### Dengan elephant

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

**Kenapa lebih baik:**
- **Counter dan timing** — `incr()` untuk count, `timing()` untuk latency.
- **Timing data mencakup count, sum, min, max** — cukup untuk compute avg, p50, min, max.
- **`all_names()`** — list semua nama metric.
- **`reset()` dan `clear()`** — admin-only reset operations.

#### Method

**READ (semua role):** `get_count(name)`, `get_avg_ms(name)`, `get_min_ms(name)`, `get_max_ms(name)`, `all_names()`.

**WRITE (ElepReadWrite + ElepAdmin):** `incr(name)`, `timing(name, duration)`.

**ADMIN-ONLY:** `reset(name)`, `clear()`.

---

### 16. ElepLatch\<R\> — Countdown Latch

**Masalah:** Kamu perlu menunggu beberapa thread selesai sebelum melanjutkan — misalnya, menunggu 10 worker thread selesai inisialisasi sebelum memulai processing utama.

#### Tanpa elephant

```rust
use std::sync::{Arc, Mutex, Condvar};

let pair = Arc::new((Mutex::new(5), Condvar::new()));
let pair2 = pair.clone();

// Worker thread
thread::spawn(move || {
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

**Masalah:**
- **API `Condvar` terkenal sulit** — harus hold lock, cek predicate di loop, handle spurious wakeup.
- **`Mutex` + `Condvar`** boilerplate banyak.
- **Gampang deadlock** — lupa unlock? Hold lock salah?

#### Dengan elephant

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

// Tunggu dengan timeout
if latch.await_latch(Duration::from_secs(10)) {
    println!("Semua worker selesai!");
} else {
    println!("Timeout menunggu worker");
}
```

**Kenapa lebih baik:**
- **API sederhana** — `count_down()` dan `await_latch(timeout)`.
- **Timeout built-in** — `await_latch()` return `bool` (true = semua selesai, false = timeout).
- **Tidak ada `Condvar` complexity** — tidak ada mutex, predicate loop, spurious wakeup.
- **`count()` dan `is_zero()`** — lihat state saat ini tanpa blocking.

#### Method

**READ (semua role):** `await_latch(timeout)`, `count()`, `is_zero()`.

**WRITE (ElepReadWrite + ElepAdmin):** `count_down(n)`.

**ADMIN-ONLY:** `reset(n)`.

---

### 17. ElepPubSub\<T, R\> — Publisher/Subscriber Channel

**Masalah:** Kamu butuh pola broadcast one-to-many di mana satu publisher mengirim message ke banyak subscriber — misalnya, sistem log yang broadcast ke file logger, console logger, dan network logger secara simultan.

#### Tanpa elephant

Kamu bisa pakai `std::sync::mpsc` channels, tapi itu multi-producer-single-consumer. Untuk multi-consumer:

```rust
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Sender, Receiver};
use std::collections::HashMap;

let subscribers: Arc<Mutex<HashMap<usize, Sender<String>>>> = Arc::new(Mutex::new(HashMap::new()));

// Subscribe — buat channel, simpan sender
let (tx, rx) = channel();
let id = 1;
subscribers.lock().unwrap().insert(id, tx);

// Publish — kirim ke semua
for (_, tx) in subscribers.lock().unwrap().iter() {
    tx.send("hello".into()).unwrap();
}
```

**Masalah:**
- **`mpsc` single-consumer** — butuh satu channel per subscriber, dikelola manual.
- **Auto-cleanup saat subscriber drop** — harus hapus subscriber mati secara manual.
- **ID generation manual** — harus jamin unique subscriber IDs.
- **Thread safety** — locking, sending, error handling semua manual.

#### Dengan elephant

```rust
use elephant::ElepPubSub;
use std::thread;
use std::time::Duration;

let ps: ElepPubSub<String> = ElepPubSub::new();  // ElepAdmin

// Buat subscriber
let sub1 = ps.subscribe();
let sub2 = ps.subscribe();

// Publish dari thread lain
let ps2 = ps.clone_ref();
thread::spawn(move || {
    ps2.publish("Hello".into());
    ps2.publish("World".into());
});

// Baca message
thread::sleep(Duration::from_millis(10));
println!("Sub1: {:?}", sub1.try_recv());  // Some("Hello")
println!("Sub1: {:?}", sub1.try_recv());  // Some("World")
println!("Sub2: {:?}", sub2.try_recv());  // Some("Hello")

// Auto-unsubscribe saat drop
drop(sub1);
println!("Aktif: {}", ps.subscriber_count());  // 1
```

**Kenapa lebih baik:**
- **`subscribe()`** — buat subscriber dengan ID unik dan buffer sendiri.
- **`publish()`** — broadcast ke semua subscriber secara atomic.
- **Auto-unsubscribe** — `ElepSubscriber` panggil `unsubscribe()` di `Drop` impl. Tidak ada leak.
- **`try_recv()`** — non-blocking receive.
- **`recv_timeout()`** — receive dengan timeout.
- **`clear_subscribers()`** — admin-only, hapus semua subscriber.

#### Method

**READ (semua role):** `subscribe()`, `subscriber_count()`.

**WRITE (ElepReadWrite + ElepAdmin):** `publish(msg)`.

**ADMIN-ONLY:** `clear_subscribers()`.

**ElepSubscriber\<T\>:** `try_recv()`, `recv_timeout(timeout)`, `has_messages()`, `pending_count()`, `unsubscribe()`.

---

## clone_ref() — Berbagi Handle

`clone_ref()` membuat handle baru yang menunjuk ke data yang sama. **Bukan** menyalin data.

```
Sebelum clone_ref():
    handle_A ──→ Arc ──→ RwLock ──→ [1, 2, 3]

Setelah clone_ref():
    handle_A ──→ Arc ──→ RwLock ──→ [1, 2, 3]
                        ↑
    handle_B ───────────┘
```

- `Arc::clone()` menambah reference count (bukan clone data)
- Ketika semua handle di-drop, data benar-benar dihapus
- Semua handle berbagi lock yang sama — sinkron otomatis
- `clone_ref()` adalah O(1) — hanya increment Arc counter

```rust
let v = ElepVec::with_items(vec![1, 2, 3]);
let v2 = v.clone_ref();

v2.push(4);  // v juga berubah: [1, 2, 3, 4]

// Kirim ke thread lain
let v3 = v.clone_ref();
std::thread::spawn(move || {
    v3.push(5);  // v dan v2 juga berubah
});
```

---

## Timeout

Method `*_timeout()` memungkinkan operasi dibatasi waktu. Jika lock tidak bisa diambil dalam waktu yang ditentukan, mengembalikan `Err(ElepError::LockTimeout)`.

### Cara Kerja

```
v.push_timeout(42, Duration::from_millis(100))
    │
    ├── 1. Spawn scoped thread
    │       Thread baru: ambil lock → push(42) → selesai
    │
    └── 2. Thread utama: park_timeout(100ms)
            │
            ├── Selesai sebelum timeout → Ok(())
            └── Timeout → Err(ElepError::LockTimeout)
```

### Contoh

```rust
use std::time::Duration;
use elephant::{ElepVec, ElepError};

let v: ElepVec<i32> = ElepVec::new();

// Operasi normal — timeout 1 detik
match v.push_timeout(42, Duration::from_secs(1)) {
    Ok(()) => println!("Berhasil push"),
    Err(ElepError::LockTimeout) => println!("Timeout! Lock tidak tersedia"),
    Err(e) => println!("Error: {}", e),
}

// Timeout sangat pendek
let result = v.len_timeout(Duration::from_nanos(1));  // hampir pasti timeout
// result = Err(LockTimeout)
```

### Kapan Pakai Timeout?

- Server dengan banyak request concurrent — jangan biarkan satu request menunggu terlalu lama
- Real-time systems — ada deadline yang harus dipenuhi
- Defensive programming — mencegah deadlock yang tak terduga

### Catatan: Tidak semua tipe punya timeout methods

Timeout methods saat ini tersedia untuk **ElepVec**, **ElepMap**, **ElepString**, dan **ElepValue** (4 tipe lama). Tipe baru (ElepQueue, ElepStack, dll.) belum memiliki method `_timeout()`.

---

## Error Handling

### ElepError

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "Error harus dihandle — gunakan match, ?, atau unwrap()"]
pub enum ElepError {
    AccessDenied { required: ElepRole, actual: ElepRole },
    LockTimeout,
    PoisonedLock,
}
```

**Variants:**
- **`AccessDenied`** — method yang dipanggil tidak diizinkan oleh role. Dalam practice, hampir tidak mungkin terjadi karena typestate sudah mencegahnya di compile-time.
- **`LockTimeout`** — lock tidak bisa diambil dalam waktu yang ditentukan. Terjadi pada method `*_timeout()`. Dengan parking_lot yang tidak pernah poison, ini adalah satu-satunya error yang mungkin terjadi.
- **`PoisonedLock`** — thread panic saat hold lock. Dengan `parking_lot`, ini **tidak pernah terjadi**.

**Cara handle:**

```rust
use elephant::{ElepVec, ElepError};

fn process_data(v: &ElepVec<i32>) -> Result<(), ElepError> {
    v.push_timeout(42, Duration::from_millis(100))?;
    Ok(())
}

// Atau handle manual
match v.push_timeout(42, Duration::from_secs(5)) {
    Ok(()) => { /* success */ }
    Err(ElepError::LockTimeout) => { /* retry atau skip */ }
    Err(ElepError::AccessDenied { required, actual }) => { /* log error */ }
    Err(ElepError::PoisonedLock) => { /* unreachable dengan parking_lot */ }
}
```

### #[must_use]

`ElepError` memiliki `#[must_use]` — jika kamu memanggil method yang return `Result` tapi tidak handle, compiler akan kasih warning:

```rust
v.push_timeout(42, Duration::from_secs(1));  // ⚠️ warning: unused `Result`

// Fixed:
let _ = v.push_timeout(42, Duration::from_secs(1));  // ✅ explicitly ignore
v.push_timeout(42, Duration::from_secs(1)).unwrap(); // ✅ handle
```

---

## Stats & Audit

### Stats Tracking

Setiap operasi tercatat secara atomic (thread-safe, zero-overhead):

```rust
let v: ElepVec<i32> = ElepVec::new();
v.push(1);          // writes +1
v.push(2);          // writes +1
v.len();            // reads +1
v.get(0);           // reads +1

println!("Reads: {}", v.stats_reads());    // 2
println!("Writes: {}", v.stats_writes());  // 2
println!("Errors: {}", v.stats_errors());  // 0
```

### Audit Log

Untuk logging operasi (opsional):

```rust
use elephant::ElepSecurityConfig;

let cfg = ElepSecurityConfig::new()
    .with_audit(1000)  // simpan 1000 entry terakhir
    .build();
```

---

## Feature Flag

| Feature | Default | Apa yang Diaktifkan |
|---------|---------|---------------------|
| `serde` | ❌ | `ElepValue` + serde derives |

```toml
# Tanpa serde — ElepVec, ElepMap, ElepString, + 13 tipe baru
elephant = { path = "library/elephant" }

# Dengan serde — tambah ElepValue
elephant = { path = "library/elephant", features = ["serde"] }
```

---

## Contoh: Multi-Thread Server

```rust
use std::thread;
use elephant::{ElepVec, ElepMap, ElepString, ElepAdmin};

fn main() {
    // Shared state — diakses oleh banyak thread
    let users: ElepVec<String, ElepAdmin> = ElepVec::new();
    let online: ElepMap<String, bool, ElepAdmin> = ElepMap::new();
    let log: ElepString<ElepAdmin> = ElepString::new();

    let users_t1 = users.clone_ref();
    let users_t2 = users.clone_ref();
    let online_t1 = online.clone_ref();
    let log_t1 = log.clone_ref();

    // Thread 1: tambah user
    let t1 = thread::spawn(move || {
        users_t1.push("Alice".into());
        users_t1.push("Bob".into());
        online_t1.insert("Alice".into(), true);
        log_t1.push_str("Alice online\n");
    });

    // Thread 2: baca user
    let t2 = thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(10));
        let list = users_t2.to_vec();
        for user in &list {
            println!("User: {}", user);
        }
    });

    t1.join().unwrap();
    t2.join().unwrap();

    println!("Total: {}", users.len());
    println!("Log:\n{}", log.as_str());
}
```

---

## Thread Safety Analogy

```
Bayangkan ElepVec adalah sebuah buku catatan di perpustakaan:

1. Banyak orang (thread) bisa MEMBACA buku bersamaan
   → RwLock allow multiple readers

2. Tapi hanya SATU orang yang boleh MENULIS (edit) buku
   → Writer harus tunggu semua reader selesai

3. clone_ref() = membuat fotokopi akses buku (bukan buku baru)
   → Semua fotokopi terhubung ke buku asli
   → Edit di fotokopi = edit di buku asli

4. timeout = "Saya tunggu 1 menit, kalau buku masih dipinjam, saya kembali nanti"
   → Tidak memaksa — kembali dengan error

5. Typestate = level kartu perpustakaan
   → Kartu "Read Only" = hanya boleh baca
   → Kartu "ReadWrite" = boleh baca dan tulis
   → Kartu "Admin" = boleh baca, tulis, dan hapus buku

6. 17 tipe = 17 jenis buku yang berbeda
   → Queue = buku antrian (giliran)
   → Stack = buku tumpukan (LIFO)
   → BiMap = buku telepon dua arah
   → Cache = buku yang halamannya ilang setelah beberapa saat
   → PubSub = papan pengumuman + kotak surat masing-masing
   → Counter = penghitung pengunjung
   → Throttle = pintu putar yang membatasi berapa orang masuk per menit
   → Meter = buku catatan statistik pengunjung
   → Latch = gerbang yang baru terbuka setelah semua kunci dimasukkan
   → Lazy = buku yang baru ditulis saat pertama kali dipinjam
   → RingBuf = papan tulis berputar — coret yang lama, tulis yang baru
   → PriorityQueue = antrian prioritas (yang sakit parah didahulukan)
   → MultiMap = indeks buku: satu topik, banyak halaman
   → Vec = buku daftar biasa — halaman bernomor, bisa ditambah di akhir
   → Map = buku indeks — cari kata, dapat nomor halaman
   → String = buku tulis — coret-coret bebas

---

## Dependensi

| Crate | Versi | Wajib | Kegunaan |
|-------|-------|-------|----------|
| `parking_lot` | 0.12 | ✅ | RwLock — tidak pernah poison, lebih cepat dari std |
| `serde` | 1 | ❌ | Serialisasi untuk ElepValue |
| `serde_json` | 1 | ❌ | JSON handling untuk ElepValue |

### Mengapa parking_lot?

`parking_lot::RwLock` lebih baik dari `std::sync::RwLock`:

| Aspek | `std::sync::RwLock` | `parking_lot::RwLock` |
|-------|-------------------|-----------------------|
| Poison | Bisa panic | Tidak pernah |
| Fairness | Tergantung OS | Fair (writer prioritized) |
| Ukuran | Lebih besar | Lebih kecil |
| Performa | Baseline | ~15-30% lebih cepat |

---

## Tests

```bash
# Tanpa serde
cargo test -p elephant

# Dengan serde (termasuk ElepValue)
cargo test -p elephant --features serde
```

Total: **207+ tests** — 4 tipe lama + 13 tipe baru, mencakup:
- Typestate (compile-time access control)
- Timeout methods
- Stats tracking
- Audit log
- clone_ref() multi-thread
- Edge cases (empty, full, concurrent access)

---

## Migrasi dari tread_together

`elephant` adalah penerus `tread_together` dengan nama baru, tipe baru, API yang lebih konsisten, dan >200 test.

### Tabel Mapping

| tread_together (lama) | elephant (baru) | Keterangan |
|------------------------|-----------------|------------|
| `tread_together` | `elephant` | Nama crate |
| `SharedVec<T, R>` | `ElepVec<T, R>` | Vec thread-safe |
| `SharedMap<K, V, R>` | `ElepMap<K, V, R>` | HashMap thread-safe |
| `SharedString<R>` | `ElepString<R>` | String thread-safe |
| `SharedValue<R>` | `ElepValue<R>` | JSON Value thread-safe |
| `Read` | `ElepRead` | Marker read-only |
| `ReadWrite` | `ElepReadWrite` | Marker read+write |
| `Admin` | `ElepAdmin` | Marker full akses |
| `CanRead` | `ElepCanRead` | Trait read |
| `CanWrite` | `ElepCanWrite` | Trait write |
| `CanAdmin` | `ElepCanAdmin` | Trait admin |
| `TreadError` | `ElepError` | Error enum |
| `SecurityConfig` | `ElepSecurityConfig` | Konfigurasi security |

### Tipe Baru di elephant

| Tipe | Kegunaan |
|------|----------|
| `ElepQueue<T, R>` | FIFO Queue — antrian first-in-first-out |
| `ElepStack<T, R>` | LIFO Stack — tumpukan last-in-first-out |
| `ElepBiMap<K, V, R>` | Bidirectional Map — lookup dua arah |
| `ElepMultiMap<K, V, R>` | Multi-Value Map — satu key banyak value |
| `ElepRingBuf<T, R>` | Circular Buffer — buffer ukuran tetap |
| `ElepPriorityQueue<T, R>` | Priority Queue — min-heap |
| `ElepLazy<T, R>` | Lazy Value — inisialisasi ditunda |
| `ElepCache<K, V, R>` | Time-based Cache — cache dengan TTL |
| `ElepCounter<R>` | Atomic Counter — counter thread-safe |
| `ElepThrottle<R>` | Rate Limiter — sliding window rate limiter |
| `ElepMeter<R>` | Metrics Collector — counter + timing |
| `ElepLatch<R>` | Countdown Latch — sinkronisasi N thread |
| `ElepPubSub<T, R>` | Publisher/Subscriber — broadcast channel |

### Perubahan Breaking

1. Semua nama tipe dan module berubah (lihat tabel di atas).
2. Marker types sekarang `ElepRead`, `ElepReadWrite`, `ElepAdmin`.
3. Error type sekarang `ElepError`.
4. Crate name berubah dari `tread_together` ke `elephant`.
5. Method `replace(vec)` di ElepVec → `replace(new_list)`.
6. Method `clear()` di ElepVec sekarang Admin-only (di `security.rs` via `clear_all` untuk admin, `clear` untuk ElepAdmin juga).
