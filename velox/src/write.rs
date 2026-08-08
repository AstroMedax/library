//! Tulis file — `write` atomik (aman by default), `write_fast` mentah, `append`,
//! dan `ChunkWriter` untuk streaming buffered.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::atomic::{replace_file, AtomicWriter};
use crate::error::{VeloxError, VeloxResult};

/// Tulis file **atomik** (default): temp file di folder yang sama → fsync →
/// rename. Aman dari partial-write saat proses mati di tengah jalan.
pub fn write(path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
    let mut w = AtomicWriter::new(path)?;
    w.write(data)?;
    w.commit()
}

/// Tulis file **atomik tanpa fsync**: temp → rename langsung (tanpa menunggu
/// disk). Jauh lebih cepat — cocok untuk RPS tinggi — tapi data tidak dijamin
/// sampai ke disk bila listrik mati. Sifat anti partial-write tetap berlaku.
pub fn write_buffered(path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
    let mut w = AtomicWriter::new_buffered(path)?;
    w.write(data)?;
    w.commit()
}

/// Tulis file mentah (tanpa atomik) — untuk hot-path yang benar-benar butuh
/// kecepatan dan tidak peduli partial-write.
pub fn write_fast(path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
    let p = path.as_ref();
    let mut file = File::create(p)?;
    file.write_all(data)?;
    Ok(())
}

/// Tambahkan data ke akhir file (buat file baru bila belum ada).
pub fn append(path: impl AsRef<Path>, data: &[u8]) -> VeloxResult<()> {
    let p = path.as_ref();
    let mut file = OpenOptions::new().create(true).append(true).open(p)?;
    file.write_all(data)?;
    Ok(())
}

/// Penulis **streaming per-chunk**: potongan kecil di-buffer dulu sampai
/// sebesar `chunk_size` baru ditulis ke temp file (sedikit syscall untuk data
/// besar). `finish()`/`finish_buffered()` melakukan rename atomik ke target —
/// pembaca tidak pernah melihat file setengah jadi. `Drop` tanpa finish
/// membatalkan sesi (temp dihapus, target tidak tersentuh).
pub struct ChunkWriter {
    target: PathBuf,
    tmp: PathBuf,
    file: Option<File>,
    buf: Vec<u8>,
    chunk_size: usize,
    written: u64,
    done: bool,
}

impl ChunkWriter {
    /// Mulai sesi tulis streaming ke `target` (folder dibuat bila belum ada).
    pub fn new(target: impl AsRef<Path>, chunk_size: usize) -> VeloxResult<Self> {
        let target = target.as_ref().to_path_buf();
        let dir = target
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        std::fs::create_dir_all(&dir)?;
        let fname = target
            .file_name()
            .ok_or_else(|| VeloxError::InvalidPath(target.display().to_string()))?;

        let mut tmp_name = OsString::from(".");
        tmp_name.push(fname);
        tmp_name.push(".velox-tmp");
        let tmp = dir.join(tmp_name);

        let file = File::create(&tmp)?;
        Ok(Self {
            target,
            tmp,
            file: Some(file),
            buf: Vec::with_capacity(chunk_size.max(1)),
            chunk_size: chunk_size.max(1),
            written: 0,
            done: false,
        })
    }

    /// Tulis potongan data (di-buffer; baru ke disk saat buffer penuh).
    pub fn write(&mut self, mut data: &[u8]) -> VeloxResult<()> {
        self.file
            .as_ref()
            .ok_or_else(|| VeloxError::Other("writer already finished".into()))?;
        self.written += data.len() as u64;
        while !data.is_empty() {
            let space = self.chunk_size - self.buf.len();
            if space == 0 {
                self.flush()?;
                continue;
            }
            let take = space.min(data.len());
            self.buf.extend_from_slice(&data[..take]);
            data = &data[take..];
        }
        Ok(())
    }

    /// Flush buffer ke file.
    pub fn flush(&mut self) -> VeloxResult<()> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| VeloxError::Other("writer already finished".into()))?;
        if !self.buf.is_empty() {
            file.write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }

    /// Total byte yang sudah dikirim lewat `write`.
    pub fn bytes_written(&self) -> u64 {
        self.written
    }

    /// Kapasitas buffer (ukuran chunk aktif).
    pub fn buffer_capacity(&self) -> usize {
        self.chunk_size
    }

    /// Commit: flush sisa buffer + fsync + rename atomik ke target (durable).
    pub fn finish(mut self) -> VeloxResult<()> {
        self.finish_inner(true)
    }

    /// Commit tanpa fsync: flush sisa buffer + rename, tanpa menunggu disk.
    pub fn finish_buffered(mut self) -> VeloxResult<()> {
        self.finish_inner(false)
    }

    fn finish_inner(&mut self, durable: bool) -> VeloxResult<()> {
        let mut file = self
            .file
            .take()
            .ok_or_else(|| VeloxError::Other("writer already finished".into()))?;
        if !self.buf.is_empty() {
            file.write_all(&self.buf)?;
            self.buf.clear();
        }
        if durable {
            file.sync_all()?;
        }
        drop(file);
        replace_file(&self.tmp, &self.target, durable)?;
        self.done = true;
        Ok(())
    }
}

impl Drop for ChunkWriter {
    fn drop(&mut self) {
        if !self.done {
            let _ = std::fs::remove_file(&self.tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("velox_write_{}_{name}", std::process::id()))
    }

    #[test]
    fn write_then_read() {
        let p = tmp_path("w.bin");
        let _ = std::fs::remove_file(&p);
        write(&p, b"abc").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"abc");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn write_overwrites_existing() {
        let p = tmp_path("w2.bin");
        std::fs::write(&p, b"old").unwrap();
        write(&p, b"new").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn write_fast_roundtrip() {
        let p = tmp_path("fast.bin");
        let _ = std::fs::remove_file(&p);
        write_fast(&p, b"fast").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"fast");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn append_accumulates() {
        let p = tmp_path("append.bin");
        let _ = std::fs::remove_file(&p);
        append(&p, b"1,").unwrap();
        append(&p, b"2").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"1,2");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn write_auto_creates_parent_dir() {
        let dir = tmp_path("auto_dir");
        let p = dir.join("file.bin");
        let _ = std::fs::remove_dir_all(&dir);
        write(&p, b"x").unwrap();
        assert!(p.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_buffered_roundtrip() {
        let p = tmp_path("buffered.bin");
        let _ = std::fs::remove_file(&p);
        write_buffered(&p, b"buffered").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"buffered");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn write_buffered_overwrites_and_creates_parent() {
        let dir = tmp_path("buffered_auto_dir");
        let p = dir.join("file.bin");
        let _ = std::fs::remove_dir_all(&dir);
        write_buffered(&p, b"old").unwrap();
        write_buffered(&p, b"new").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        assert!(p.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn chunk_writer_roundtrip() {
        let p = tmp_path("cw.bin");
        let _ = std::fs::remove_file(&p);
        let mut w = ChunkWriter::new(&p, 16).unwrap();
        w.write(b"hello ").unwrap();
        w.write(b"world!").unwrap();
        w.finish().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"hello world!");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunk_writer_flushes_when_buffer_full() {
        let p = tmp_path("cw2.bin");
        let _ = std::fs::remove_file(&p);
        let mut w = ChunkWriter::new(&p, 4).unwrap();
        let data: Vec<u8> = (0..100u8).collect();
        for b in &data {
            w.write(&[*b]).unwrap();
        }
        assert_eq!(w.bytes_written(), 100);
        w.finish().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), data);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunk_writer_finish_buffered() {
        let p = tmp_path("cw3.bin");
        let _ = std::fs::remove_file(&p);
        let mut w = ChunkWriter::new(&p, 8).unwrap();
        w.write(b"buffered-stream").unwrap();
        w.finish_buffered().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"buffered-stream");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunk_writer_auto_creates_parent() {
        let dir = tmp_path("cw_auto_dir");
        let p = dir.join("sub/file.bin");
        let _ = std::fs::remove_dir_all(&dir);
        let mut w = ChunkWriter::new(&p, 8).unwrap();
        w.write(b"x").unwrap();
        w.finish().unwrap();
        assert!(p.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn chunk_writer_drop_cleans_temp() {
        let p = tmp_path("cw_drop.bin");
        let _ = std::fs::remove_file(&p);
        {
            let mut w = ChunkWriter::new(&p, 8).unwrap();
            w.write(b"discarded").unwrap();
        }
        let tmp = p.parent().unwrap().join(format!(
            ".{}.velox-tmp",
            p.file_name().unwrap().to_string_lossy()
        ));
        assert!(!tmp.exists());
        assert!(!p.exists());
    }

    #[test]
    fn chunk_writer_finish_leaves_no_temp() {
        let p = tmp_path("cw_no_tmp.bin");
        let _ = std::fs::remove_file(&p);
        let mut w = ChunkWriter::new(&p, 8).unwrap();
        w.write(b"done").unwrap();
        w.finish().unwrap();
        let tmp = p.parent().unwrap().join(format!(
            ".{}.velox-tmp",
            p.file_name().unwrap().to_string_lossy()
        ));
        assert!(!tmp.exists());
        assert!(p.exists());
        let _ = std::fs::remove_file(&p);
    }
}
