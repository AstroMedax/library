//! Benchmark 100K insert/query — target PRD: insert_fast + get_by_id < 1 detik.
//!
//! Jalankan (release):
//! ```bash
//! cargo run --release -p kitmap --example bench_100k -- 100000
//! ```

use std::time::Instant;

use kitmap::prelude::*;
use serde_json::json;

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100_000);

    let dir = std::env::temp_dir().join("kitmap_bench_100k");
    let _ = std::fs::remove_dir_all(&dir); // bersihkan sisa run sebelumnya
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bench.kitmap");

    println!("Kitmap benchmark — N = {n}");
    println!("file  = {}", path.display());

    // ─── Insert (fast, bulk) ────────────────────────────────────────────────
    let db = Kitmap::open(&path).unwrap();
    let t = Instant::now();
    for i in 0..n {
        db.insert_fast(json!({"id": i as u64, "name": format!("user_{i}"), "age": (i % 100) as u8}))
            .unwrap();
    }
    db.flush().unwrap();
    let insert_secs = t.elapsed().as_secs_f64();
    println!(
        "insert_fast  {n:>9} docs   {insert_secs:>8.3}s   {:>10.0} docs/s",
        n as f64 / insert_secs
    );

    // ─── Point query (get_by_id, acak) ──────────────────────────────────────
    let t = Instant::now();
    let mut found = 0u64;
    for i in 0..n {
        let id = ((i * 2654435761) % n) as u64; // hash acak deterministik
        if db.get_by_id(id).unwrap().is_some() {
            found += 1;
        }
    }
    let get_secs = t.elapsed().as_secs_f64();
    println!(
        "get_by_id    {n:>9} ops     {get_secs:>8.3}s   {:>10.0} ops/s  (found {found})",
        n as f64 / get_secs
    );

    // ─── Full scan (query tanpa filter) ─────────────────────────────────────
    let t = Instant::now();
    let rows = db.query().which(json!({})).unwrap().collect().unwrap();
    let scan_secs = t.elapsed().as_secs_f64();
    println!(
        "full scan    {n:>9} docs    {scan_secs:>8.3}s   {:>10.0} docs/s  (rows {})",
        n as f64 / scan_secs,
        rows.len()
    );

    // ─── Ringkasan ──────────────────────────────────────────────────────────
    let total = insert_secs + get_secs;
    println!("----");
    println!(
        "insert+get   {n:>9} ops     {total:>8.3}s   {:>10.0} ops/s",
        (2.0 * n as f64) / total
    );
    println!(
        "TARGET <1s : insert_fast {:>3} | get_by_id {:>3} | insert+get {:>3}",
        if insert_secs < 1.0 { "PASS" } else { "FAIL" },
        if get_secs < 1.0 { "PASS" } else { "FAIL" },
        if total < 1.0 { "PASS" } else { "FAIL" }
    );

    // ─── Verifikasi + cleanup ───────────────────────────────────────────────
    assert_eq!(db.count(), n as u64);
    println!("verify: count = {} ✓", db.count());
    drop(db);
    std::fs::remove_dir_all(&dir).unwrap();
}
