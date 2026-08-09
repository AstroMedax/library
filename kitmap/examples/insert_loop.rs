//! Contoh: for-loop insert dokumen ke kitmap.
//! File `.kitmap` disimpan di folder backup proyek: `backup/dump/kitmap/db.kitmap`.
//!
//! Jalankan:
//! ```bash
//! cargo run -p kitmap --example insert_loop -- [N]
//! ```
//! `N` = jumlah dokumen (default 1000).

use std::time::Instant;

use kitmap::prelude::*;
use serde_json::json;

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000);

    let path = std::path::Path::new("backup").join("dump").join("kitmap").join("db.kitmap");
    println!("file  = {}", path.display());



    let db = Kitmap::open(&path).unwrap();

    let t = Instant::now();
    for i in 0..n {
        db.insert(json!({"id": i as u64, "name": format!("user_{i}"), "age": (i % 100) as u8}))
            .unwrap();
        println!("{i}");
    }




    let secs = t.elapsed().as_secs_f64();
    println!("insert {n} dokumen dalam {secs:.2}s  ({:.0} docs/s)", n as f64 / secs);
    println!("count  = {}", db.count());
    println!("contoh = {:?}", db.get_by_id(1).unwrap().unwrap().data);
}
