//! Benchmark Async I/O core velox — ukur ops/s & MiB/s untuk `IoQueue`.
//!
//! Pemakaian:
//! ```
//! cargo run -p velox --example bench_async          # default 32 concurrency, 256 ops
//! cargo run -p velox --example bench_async 64 1024  # concurrency=64, ops=1024
//! ```

use std::path::Path;
use std::time::Instant;

use tokio::task::JoinSet;

const BLOCK: usize = 4096;
const SLOTS: usize = 1024;

async fn bench_write(q: &velox::IoQueue, path: &Path, ops: usize) -> std::time::Duration {
    let start = Instant::now();
    let mut set = JoinSet::new();
    for i in 0..ops {
        let q = q.clone();
        let p = path.to_path_buf();
        let data = [0xABu8; BLOCK];
        set.spawn(async move {
            q.write_at(&p, ((i % SLOTS) as u64) * (BLOCK as u64), &data)
                .await
                .unwrap();
        });
    }
    while set.join_next().await.is_some() {}
    start.elapsed()
}

async fn bench_read(q: &velox::IoQueue, path: &Path, ops: usize) -> std::time::Duration {
    let start = Instant::now();
    let mut set = JoinSet::new();
    for i in 0..ops {
        let q = q.clone();
        let p = path.to_path_buf();
        set.spawn(async move {
            let bytes = q
                .read_at(&p, ((i % SLOTS) as u64) * (BLOCK as u64), BLOCK)
                .await
                .unwrap();
            assert_eq!(bytes.len(), BLOCK);
        });
    }
    while set.join_next().await.is_some() {}
    start.elapsed()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let concurrency: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(32);
    let ops: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(256);

    let path = std::env::temp_dir().join(format!("velox_bench_async_{}.bin", std::process::id()));
    {
        let mut f = velox::AsyncFile::create(&path).await?;
        f.set_len((SLOTS * BLOCK) as u64).await?;
        f.sync_all().await?;
    }

    let q = velox::IoQueue::new(concurrency);

    let t_write = bench_write(&q, &path, ops).await;
    let t_read = bench_read(&q, &path, ops).await;

    let wps = ops as f64 / t_write.as_secs_f64();
    let rps = ops as f64 / t_read.as_secs_f64();
    println!(
        "IoQueue  concurrency={concurrency}  ops={ops}  block={BLOCK}B  slot={}KB",
        (BLOCK * SLOTS) / 1024
    );
    println!(
        "  write_at: {:>8.0} ops/s   ({:>7.1} MiB/s)   total {:.3}s",
        wps,
        wps * BLOCK as f64 / (1024.0 * 1024.0),
        t_write.as_secs_f64()
    );
    println!(
        "  read_at : {:>8.0} ops/s   ({:>7.1} MiB/s)   total {:.3}s",
        rps,
        rps * BLOCK as f64 / (1024.0 * 1024.0),
        t_read.as_secs_f64()
    );

    let _ = tokio::fs::remove_file(&path).await;
    Ok(())
}
