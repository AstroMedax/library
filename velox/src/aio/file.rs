//! `AsyncFile` — handle file async di atas `tokio::fs`. Dasar dari Async I/O
//! core: semua operasi positional (`read_at`/`write_at`) tidak memblokir
//! runtime, cocok untuk server bertekanan tinggi.

use std::path::Path;

use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::io::SeekFrom;

use crate::error::{VeloxError, VeloxResult};

/// Handle file async — posisi dibaca/ditulis dengan offset eksplisit.
pub struct AsyncFile {
    file: File,
}

impl AsyncFile {
    /// Buka file yang sudah ada untuk baca-tulis.
    pub async fn open(path: impl AsRef<Path>) -> VeloxResult<Self> {
        let p = path.as_ref();
        let file = File::open(p)
            .await
            .map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
        Ok(Self { file })
    }

    /// Buka file yang sudah ada untuk baca + tulis (dibutuhkan `write_at`).
    pub async fn open_rw(path: impl AsRef<Path>) -> VeloxResult<Self> {
        let p = path.as_ref();
        let file = tokio::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p)
            .await
            .map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
        Ok(Self { file })
    }

    /// Buka file untuk tulis (buat baru / truncate). Folder induk dibuat bila
    /// belum ada — konsisten dengan `write` sinkron.
    pub async fn create(path: impl AsRef<Path>) -> VeloxResult<Self> {
        let p = path.as_ref();
        if let Some(parent) = p.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let file = File::create(p).await?;
        Ok(Self { file })
    }

    /// Baca dari `offset` (bukan posisi kursor) — `&mut` karena seek+read.
    pub async fn read_at(&mut self, buf: &mut [u8], offset: u64) -> VeloxResult<usize> {
        self.file.seek(SeekFrom::Start(offset)).await?;
        Ok(self.file.read(buf).await?)
    }

    /// Tulis dari `offset`. Mengembalikan jumlah byte yang ditulis.
    pub async fn write_at(&mut self, buf: &[u8], offset: u64) -> VeloxResult<usize> {
        self.file.seek(SeekFrom::Start(offset)).await?;
        Ok(self.file.write(buf).await?)
    }

    /// Tulis SEMUA `buf` dari `offset` (loop sampai habis).
    pub async fn write_all_at(&mut self, buf: &[u8], offset: u64) -> VeloxResult<()> {
        self.file.seek(SeekFrom::Start(offset)).await?;
        self.file.write_all(buf).await?;
        Ok(())
    }

    /// Baca seluruh isi file (mulai dari offset 0).
    pub async fn read_to_end(&mut self) -> VeloxResult<Vec<u8>> {
        self.file.seek(SeekFrom::Start(0)).await?;
        let mut out = Vec::new();
        self.file.read_to_end(&mut out).await?;
        Ok(out)
    }

    /// Ukuran file dalam byte.
    pub async fn len(&self) -> VeloxResult<u64> {
        Ok(self.file.metadata().await?.len())
    }

    pub async fn is_empty(&self) -> VeloxResult<bool> {
        Ok(self.len().await? == 0)
    }

    /// Paksa data disinkronkan ke disk (durable). Mahal — pakai seperlunya.
    pub async fn sync_all(&self) -> VeloxResult<()> {
        self.file.sync_all().await?;
        Ok(())
    }

    /// Ubah ukuran file (memperpanjang/preallocate area, atau memangkas).
    pub async fn set_len(&mut self, len: u64) -> VeloxResult<()> {
        self.file.set_len(len).await?;
        Ok(())
    }
}

#[cfg(all(test, feature = "async"))]
mod tests {
    use super::*;

    fn tmp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("velox_aio_file_{}_{name}", std::process::id()))
    }

    #[tokio::test]
    async fn write_all_at_then_read_at() {
        let p = tmp_path("rw.bin");
        let _ = tokio::fs::remove_file(&p).await;

        let mut f = AsyncFile::create(&p).await.unwrap();
        f.write_all_at(b"0123456789", 0).await.unwrap();
        f.set_len(16).await.unwrap();
        f.sync_all().await.unwrap();
        drop(f);

        let mut f = AsyncFile::open(&p).await.unwrap();
        assert_eq!(f.len().await.unwrap(), 16);
        let mut buf = [0u8; 4];
        let n = f.read_at(&mut buf, 5).await.unwrap();
        assert_eq!(&buf[..n], b"5678");
        assert_eq!(f.read_to_end().await.unwrap(), b"0123456789\0\0\0\0\0\0");

        let _ = tokio::fs::remove_file(&p).await;
    }

    #[tokio::test]
    async fn create_auto_makes_parent_dir() {
        let dir = tmp_path("auto_dir");
        let p = dir.join("sub").join("f.bin");
        let _ = tokio::fs::remove_dir_all(&dir).await;
        let f = AsyncFile::create(&p).await.unwrap();
        assert_eq!(f.len().await.unwrap(), 0);
        drop(f);
        assert!(p.exists());
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn open_missing_returns_not_found() {
        assert!(matches!(
            AsyncFile::open("no-such-aio-file-velox").await,
            Err(VeloxError::NotFound(_))
        ));
    }

    #[tokio::test]
    async fn write_at_partial_then_read_to_end() {
        let p = tmp_path("partial.bin");
        let _ = tokio::fs::remove_file(&p).await;

        let mut f = AsyncFile::create(&p).await.unwrap();
        f.set_len(8).await.unwrap();
        f.write_at(b"XY", 3).await.unwrap();
        drop(f);

        let mut f = AsyncFile::open(&p).await.unwrap();
        assert_eq!(f.read_to_end().await.unwrap(), b"\0\0\0XY\0\0\0");
        let _ = tokio::fs::remove_file(&p).await;
    }
}
