//! Benchmark streaming chunk velox — ukur MiB/s `chunks`, `chunks_range`,
//! dan `ChunkWriter` (sync, single-thread).
//!
//! Pemakaian:
//! ```
//! cargo run -p velox --example bench_chunks          # default 64 MB
//! cargo run -p velox --example bench_chunks 256      # 256 MB
//! ```

use std::io::Write;
use std::path::Path;
use std::time::Instant;

const CHUNK_SIZES: [usize; 3] = [64 * 1024, 256 * 1024, 1024 * 1024];
const WRITE_PIECE: usize = 4 * 1024;

fn read_all(path: &Path, chunk_size: usize) {
    let t = Instant::now();
    let mut total = 0u64;
    for chunk in velox::chunks(path, chunk_size).unwrap() {
        total += chunk.unwrap().len() as u64;
    }
    let secs = t.elapsed().as_secs_f64();
    println!(
        "  chunks        {:>8} B  {:>9.1} MiB/s   ({:.3}s, {} bytes)",
        chunk_size,
        total as f64 / (1024.0 * 1024.0) / secs,
        secs,
        total
    );
}

fn read_range(path: &Path, offset: u64, len: u64, chunk_size: usize, label: &str) {
    let t = Instant::now();
    let mut total = 0u64;
    for chunk in velox::chunks_range(path, offset, len, chunk_size).unwrap() {
        total += chunk.unwrap().len() as u64;
    }
    let secs = t.elapsed().as_secs_f64();
    println!(
        "  chunks_range  {:>8} B  {:>9.1} MiB/s   ({:.3}s, {} bytes {label})",
        chunk_size,
        total as f64 / (1024.0 * 1024.0) / secs,
        secs,
        total
    );
}

fn write_stream(path: &Path, bytes: u64, chunk_size: usize) {
    let t = Instant::now();
    let mut w = velox::ChunkWriter::new(path, chunk_size).unwrap();
    let piece = vec![0x5Au8; WRITE_PIECE];
    let mut remaining = bytes;
    while remaining > 0 {
        let n = remaining.min(piece.len() as u64) as usize;
        w.write(&piece[..n]).unwrap();
        remaining -= n as u64;
    }
    w.finish_buffered().unwrap();
    let secs = t.elapsed().as_secs_f64();
    println!(
        "  ChunkWriter   {:>8} B  {:>9.1} MiB/s   ({:.3}s, {} bytes in {WRITE_PIECE}-byte pieces)",
        chunk_size,
        bytes as f64 / (1024.0 * 1024.0) / secs,
        secs,
        bytes
    );
}

fn main() {
    let size_mb: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(64);
    let bytes = size_mb * 1024 * 1024;

    let root = std::env::temp_dir().join(format!("velox_bench_chunks_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    let src = root.join("src.bin");
    let dst = root.join("dst.bin");

    {
        let mut f = std::fs::File::create(&src).unwrap();
        let block = vec![0xABu8; 1024 * 1024];
        let mut remaining = bytes;
        while remaining > 0 {
            let n = remaining.min(block.len() as u64) as usize;
            f.write_all(&block[..n]).unwrap();
            remaining -= n as u64;
        }
    }

    println!("velox streaming chunk — file {size_mb} MB");
    for cs in CHUNK_SIZES {
        read_all(&src, cs);
    }
    let half = bytes / 2;
    read_range(&src, 0, half, 256 * 1024, "first half");
    read_range(&src, half, half, 256 * 1024, "second half");
    write_stream(&dst, bytes, 256 * 1024);

    let _ = std::fs::remove_dir_all(&root);
}
