//! Copy / move — buffered, paralel (auto-threads), dan batch ratusan file
//! dengan isolasi error per-file (satu gagal tidak men-downgrade yang lain).

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::error::{VeloxError, VeloxResult};
use crate::read::DEFAULT_CHUNK_SIZE;

/// Laporan hasil `copy_batch` — error tiap file dikumpulkan, bukan panic.
#[derive(Debug, Default)]
pub struct BatchReport {
    pub total: usize,
    pub succeeded: usize,
    pub failed: Vec<(PathBuf, PathBuf, VeloxError)>,
}

impl BatchReport {
    pub fn is_ok(&self) -> bool {
        self.failed.is_empty()
    }
}

/// Copy satu file (buffered, stream 64KB). Folder tujuan dibuat otomatis.
pub fn copy(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> VeloxResult<u64> {
    let s = src.as_ref();
    let d = dst.as_ref();
    let mut input = File::open(s).map_err(|_| VeloxError::NotFound(s.to_path_buf()))?;
    if let Some(parent) = d.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut output = File::create(d)?;
    let n = std::io::copy(&mut input, &mut output)?;
    output.sync_all().ok();
    Ok(n)
}

/// Jumlah thread default: sebanyak core logis.
fn auto_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1)
}

/// Copy file secara paralel (chunk dibagi ke beberapa thread). File kecil
/// otomatis memakai jalur serial (overhead thread tidak sepadan).
pub fn copy_parallel(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> VeloxResult<u64> {
    copy_parallel_with(src, dst, 0)
}

/// Versi `copy_parallel` dengan jumlah thread eksplisit (`0` = auto).
pub fn copy_parallel_with(src: impl AsRef<Path>, dst: impl AsRef<Path>, threads: usize) -> VeloxResult<u64> {
    let s = src.as_ref();
    let d = dst.as_ref();
    let len = fs::metadata(s)
        .map_err(|_| VeloxError::NotFound(s.to_path_buf()))?
        .len();

    let t = if threads == 0 { auto_threads() } else { threads.max(1) };
    if len < DEFAULT_CHUNK_SIZE as u64 * 16 || t <= 1 {
        return copy(s, d);
    }
    if let Some(parent) = d.parent() {
        fs::create_dir_all(parent)?;
    }
    let out = File::create(d)?;
    out.set_len(len)?;
    drop(out);

    let chunk = ((len as usize / t).max(DEFAULT_CHUNK_SIZE)) as u64;
    let count = len.div_ceil(chunk);

    let results: Vec<VeloxResult<u64>> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for i in 0..count {
            let src = s.to_path_buf();
            let dst = d.to_path_buf();
            let start = i * chunk;
            let part = if i == count - 1 { len - start } else { chunk };
            handles.push(scope.spawn(move || copy_range(&src, &dst, start, part)));
        }
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err(VeloxError::Other("copy thread panicked".into()))))
            .collect()
    });

    let mut total = 0u64;
    for r in results {
        total += r?;
    }
    Ok(total)
}

/// Salin rentang `[start, start+len)` dari `src` ke `dst` pada offset yang sama.
fn copy_range(src: &Path, dst: &Path, start: u64, len: u64) -> VeloxResult<u64> {
    let mut input = File::open(src)?;
    let mut output = File::options().write(true).open(dst)?;
    input.seek(SeekFrom::Start(start))?;
    output.seek(SeekFrom::Start(start))?;

    let mut copied = 0u64;
    let mut buf = vec![0u8; DEFAULT_CHUNK_SIZE];
    while copied < len {
        let want = ((len - copied) as usize).min(DEFAULT_CHUNK_SIZE);
        let n = input.read(&mut buf[..want])?;
        if n == 0 {
            break;
        }
        output.write_all(&buf[..n])?;
        copied += n as u64;
    }
    Ok(copied)
}

/// Copy banyak file sekaligus dengan concurrency terbatas (tidak bom thread).
/// Error tiap file dikumpulkan di `BatchReport` — tidak pernah panic.
pub fn copy_batch(items: &[(PathBuf, PathBuf)]) -> VeloxResult<BatchReport> {
    copy_batch_with(items, 0)
}

/// Versi `copy_batch` dengan jumlah thread eksplisit (`0` = auto).
pub fn copy_batch_with(items: &[(PathBuf, PathBuf)], threads: usize) -> VeloxResult<BatchReport> {
    if items.is_empty() {
        return Ok(BatchReport::default());
    }
    let t = if threads == 0 { auto_threads() } else { threads.max(1) };
    let next = AtomicUsize::new(0);
    let ok_count = AtomicUsize::new(0);

    let per_thread: Vec<Vec<(PathBuf, PathBuf, VeloxError)>> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..t {
            handles.push(scope.spawn(|| {
                let mut fails = Vec::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    let (s, d) = &items[i];
                    match copy(s, d) {
                        Ok(_) => {
                            ok_count.fetch_add(1, Ordering::Relaxed);
                        }
                        Err(e) => fails.push((s.clone(), d.clone(), e)),
                    }
                }
                fails
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });

    Ok(BatchReport {
        total: items.len(),
        succeeded: ok_count.load(Ordering::Relaxed),
        failed: per_thread.into_iter().flatten().collect(),
    })
}

/// Pindahkan file (rename; fallback copy+delete untuk lintas device).
pub fn move_file(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> VeloxResult<()> {
    let s = src.as_ref();
    let d = dst.as_ref();
    if let Some(parent) = d.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(s, d).or_else(|_| {
        copy(s, d)?;
        fs::remove_file(s)?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("velox_copy_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn copy_small_file() {
        let dir = tmp_dir("small");
        let src = dir.join("a.bin");
        let dst = dir.join("b.bin");
        fs::write(&src, b"hello copy").unwrap();
        let n = copy(&src, &dst).unwrap();
        assert_eq!(n, 10);
        assert_eq!(fs::read(&dst).unwrap(), b"hello copy");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_parallel_matches_source() {
        let dir = tmp_dir("par");
        let src = dir.join("big.bin");
        let dst = dir.join("big2.bin");
        let data: Vec<u8> = (0..1_000_000u32).map(|i| (i % 251) as u8).collect();
        fs::write(&src, &data).unwrap();
        let n = copy_parallel(&src, &dst).unwrap();
        assert_eq!(n, data.len() as u64);
        assert_eq!(fs::read(&dst).unwrap(), data);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_batch_isolates_errors() {
        let dir = tmp_dir("batch");
        let good = dir.join("g1.bin");
        let dst = dir.join("g1-copy.bin");
        fs::write(&good, b"data").unwrap();

        let missing = dir.join("nope.bin");
        let items = vec![
            (good.clone(), dst.clone()),
            (missing.clone(), dir.join("x.bin")),
        ];
        let report = copy_batch(&items).unwrap();
        assert_eq!(report.total, 2);
        assert_eq!(report.succeeded, 1);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].0, missing);
        assert!(!report.is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_batch_100_files() {
        let dir = tmp_dir("hundred");
        let out = dir.join("out");
        let mut items = Vec::new();
        for i in 0..100 {
            let src = dir.join(format!("src_{i}.bin"));
            fs::write(&src, vec![i as u8; 500]).unwrap();
            items.push((src, out.join(format!("dst_{i}.bin"))));
        }
        let report = copy_batch(&items).unwrap();
        assert_eq!(report.succeeded, 100);
        assert!(report.is_ok());
        for i in 0..100 {
            assert!(out.join(format!("dst_{i}.bin")).exists());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn move_file_works() {
        let dir = tmp_dir("move");
        let src = dir.join("m.bin");
        let dst = dir.join("moved.bin");
        fs::write(&src, b"mv").unwrap();
        move_file(&src, &dst).unwrap();
        assert!(!src.exists());
        assert_eq!(fs::read(&dst).unwrap(), b"mv");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_missing_source_returns_not_found() {
        assert!(matches!(
            copy("no-such-file-xyz", "dest.bin"),
            Err(VeloxError::NotFound(_))
        ));
    }
}
