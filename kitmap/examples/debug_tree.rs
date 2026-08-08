//! Debug: cari akar masalah B+Tree pada dataset besar.
//! Insert N doc, buka ULANG db dari disk, lalu cek integritas semua id.

use std::time::Instant;

use kitmap::prelude::*;
use serde_json::json;

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(40_000);

    let dir = std::env::temp_dir().join("kitmap_debug_tree");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("db.kitmap");

    // Insert
    let db = Kitmap::open(&path).unwrap();
    let t = Instant::now();
    for i in 0..n {
        db.insert_fast(json!({"id": i as u64})).unwrap();
    }
    db.flush().unwrap();
    println!("insert {n} dalam {:.2}s", t.elapsed().as_secs_f64());

    // Sesi 1 (memori): search semua
    let mut miss1 = 0;
    let mut first_miss: Option<u64> = None;
    for i in 0..n {
        if db.get_by_id(i as u64).unwrap().is_none() {
            miss1 += 1;
            first_miss.get_or_insert(i as u64);
        }
    }
    println!("sesi1 (memori): miss {miss1}/{n}  (miss pertama = {first_miss:?})");

    // Buka ulang dari disk
    drop(db);
    let db2 = Kitmap::open(&path).unwrap();
    let mut miss2 = 0;
    let mut wrong_id = 0;
    for i in 0..n {
        match db2.get_by_id(i as u64).unwrap() {
            None => miss2 += 1,
            Some(doc) => {
                if doc.id != i as u64 {
                    wrong_id += 1;
                }
            }
        }
    }
    println!("sesi2 (disk):  miss {miss2}/{n}  wrong_id={wrong_id}");

    drop(db2);
    std::fs::remove_dir_all(&dir).unwrap();
}
