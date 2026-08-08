//! `IoQueue` — antrian I/O async dengan **bounded concurrency**.
//!
//! Semua operasi melewati semaphore: pemanggil menunggu permit kosong lebih
//! dulu → beban dibatasi & backpressure otomatis. Inilah yang membuat engine
//! tetap stabil di bawah tekanan (tidak pernah overload tak terkendali).

use std::path::Path;
use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::error::VeloxResult;
use crate::aio::AsyncFile;

/// Antrian I/O async dengan batas konkurensi. `Clone` — bisa di-share antar
/// task (semaphore dibagikan via `Arc`).
#[derive(Clone)]
pub struct IoQueue {
    sem: Arc<Semaphore>,
}

impl IoQueue {
    /// Buat antrian dengan maksimum `max_concurrency` operasi bersamaan.
    /// Nilai 0 dianggap 1 (minimal serial).
    pub fn new(max_concurrency: usize) -> Self {
        Self {
            sem: Arc::new(Semaphore::new(max_concurrency.max(1))),
        }
    }

    async fn acquire(&self) -> VeloxResult<tokio::sync::SemaphorePermit<'_>> {
        self.sem
            .acquire()
            .await
            .map_err(|_| crate::error::VeloxError::Other("io queue closed".into()))
    }

    /// Baca `len` byte dari `offset`. Hasil dipotong sesuai data yang ada.
    pub async fn read_at(
        &self,
        path: impl AsRef<Path>,
        offset: u64,
        len: usize,
    ) -> VeloxResult<Vec<u8>> {
        let _permit = self.acquire().await?;
        let mut f = AsyncFile::open(path).await?;
        let mut buf = vec![0u8; len];
        let n = f.read_at(&mut buf, offset).await?;
        buf.truncate(n);
        Ok(buf)
    }

    /// Baca seluruh isi file.
    pub async fn read_to_end(&self, path: impl AsRef<Path>) -> VeloxResult<Vec<u8>> {
        let _permit = self.acquire().await?;
        let mut f = AsyncFile::open(path).await?;
        f.read_to_end().await
    }

    /// Tulis semua `data` dari `offset`. File HARUS sudah ada (pakai `write`
    /// atau `AsyncFile::create` dulu).
    pub async fn write_at(
        &self,
        path: impl AsRef<Path>,
        offset: u64,
        data: &[u8],
    ) -> VeloxResult<()> {
        let _permit = self.acquire().await?;
        let mut f = AsyncFile::open_rw(path).await?;
        f.write_all_at(data, offset).await?;
        Ok(())
    }

    /// Tulis file baru (buat/truncate) + fsync — durable.
    pub async fn write(&self, path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
        let _permit = self.acquire().await?;
        let mut f = AsyncFile::create(path).await?;
        f.write_all_at(data, 0).await?;
        f.sync_all().await?;
        Ok(())
    }

    /// Tulis file baru (buat/truncate) tanpa fsync — cepat, tidak durable.
    pub async fn write_buffered(&self, path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
        let _permit = self.acquire().await?;
        let mut f = AsyncFile::create(path).await?;
        f.write_all_at(data, 0).await?;
        Ok(())
    }

    /// Tambahkan data ke akhir file (buat baru bila belum ada).
    pub async fn append(&self, path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
        let _permit = self.acquire().await?;
        let mut f = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await?;
        use tokio::io::AsyncWriteExt;
        f.write_all(data).await?;
        Ok(())
    }

    /// Ukuran file.
    pub async fn len(&self, path: impl AsRef<Path>) -> VeloxResult<u64> {
        let _permit = self.acquire().await?;
        AsyncFile::open(path).await?.len().await
    }

    /// Hapus file (atau folder rekursif bila berupa folder).
    pub async fn remove(&self, path: impl AsRef<Path>) -> VeloxResult<()> {
        let _permit = self.acquire().await?;
        let p = path.as_ref();
        let meta = tokio::fs::metadata(p).await?;
        if meta.is_dir() {
            tokio::fs::remove_dir_all(p).await?;
        } else {
            tokio::fs::remove_file(p).await?;
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "async"))]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("velox_aio_queue_{}_{name}", std::process::id()))
    }

    #[tokio::test]
    async fn write_read_roundtrip() {
        let p = tmp_path("rw.bin");
        let _ = tokio::fs::remove_file(&p).await;

        let q = IoQueue::new(4);
        q.write(&p, b"hello").await.unwrap();
        assert_eq!(q.len(&p).await.unwrap(), 5);
        assert_eq!(q.read_to_end(&p).await.unwrap(), b"hello");

        let _ = tokio::fs::remove_file(&p).await;
    }

    #[tokio::test]
    async fn write_at_positional() {
        let p = tmp_path("pos.bin");
        let _ = tokio::fs::remove_file(&p).await;

        let q = IoQueue::new(2);
        q.write(&p, b"\0\0\0\0\0\0\0\0").await.unwrap();
        q.write_at(&p, 2, b"XY").await.unwrap();
        assert_eq!(q.read_at(&p, 0, 8).await.unwrap(), b"\0\0XY\0\0\0\0");

        let _ = tokio::fs::remove_file(&p).await;
    }

    #[tokio::test]
    async fn bounded_concurrency_many_tasks_all_succeed() {
        let dir = tmp_path("batch");
        let _ = tokio::fs::remove_dir_all(&dir).await;

        let q = IoQueue::new(8);
        let mut handles = Vec::new();
        for i in 0..64u32 {
            let p = dir.join(format!("f{i}.bin"));
            q.write(&p, b"x").await.unwrap();
            let q = q.clone();
            handles.push(tokio::spawn(async move {
                let bytes = q.read_at(&p, 0, 1).await.unwrap();
                assert_eq!(bytes, b"x");
            }));
        }
        for h in handles {
            h.await.unwrap();
        }

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn append_accumulates() {
        let p = tmp_path("app.bin");
        let _ = tokio::fs::remove_file(&p).await;

        let q = IoQueue::new(1);
        q.append(&p, b"1,").await.unwrap();
        q.append(&p, b"2").await.unwrap();
        assert_eq!(q.read_to_end(&p).await.unwrap(), b"1,2");

        let _ = tokio::fs::remove_file(&p).await;
    }

    #[tokio::test]
    async fn remove_deletes_file_and_dir() {
        let dir = tmp_path("rem");
        let _ = tokio::fs::remove_dir_all(&dir).await;
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let f = dir.join("x.bin");
        tokio::fs::write(&f, b"x").await.unwrap();

        let q = IoQueue::new(2);
        q.remove(&f).await.unwrap();
        assert!(!f.exists());
        q.remove(&dir).await.unwrap();
        assert!(!dir.exists());
    }
}
