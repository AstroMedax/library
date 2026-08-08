//! Penulis atomik — tulis ke temp file di folder yang sama, lalu `rename`
//! atomik ke target. Pembaca tidak akan pernah melihat file setengah jadi.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{VeloxError, VeloxResult};

#[cfg(windows)]
const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;
#[cfg(windows)]
const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;

#[cfg(windows)]
unsafe extern "system" {
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
}

/// Tingkat daya tahan file terhadap crash.
///
/// - `Durable`: fsync sebelum rename (+ `MOVEFILE_WRITE_THROUGH` di Windows).
///   Data benar-benar di disk sebelum commit kembali — lambat, tapi aman.
/// - `Buffered`: rename tanpa fsync. Data hidup di page cache OS — jauh lebih
///   cepat (cocok RPS tinggi), namun bisa hilang saat listrik mati. Sifat
///   anti partial-write (atomic rename) tetap berlaku.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Durable,
    Buffered,
}

/// Ganti `to` dengan `from` secara atomik.
///
/// Windows: `MoveFileExW` dengan `MOVEFILE_REPLACE_EXISTING` (std `rename`
/// gagal kalau target sudah ada). `MOVEFILE_WRITE_THROUGH` hanya dipasang saat
/// `durable` — kalau tidak, rename cukup masuk antrian page cache (cepat).
/// Unix: `fs::rename` (sudah replace + atomik).
#[cfg(windows)]
pub(crate) fn replace_file(from: &Path, to: &Path, durable: bool) -> VeloxResult<()> {
    use std::os::windows::ffi::OsStrExt;

    let from_w: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to_w: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    let flags = if durable {
        MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
    } else {
        MOVEFILE_REPLACE_EXISTING
    };
    let ok = unsafe { MoveFileExW(from_w.as_ptr(), to_w.as_ptr(), flags) };
    if ok == 0 {
        Err(std::io::Error::last_os_error().into())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
pub(crate) fn replace_file(from: &Path, to: &Path, _durable: bool) -> VeloxResult<()> {
    Ok(fs::rename(from, to)?)
}

/// Menulis file secara atomik: data ditulis ke `.<nama>.velox-tmp` di folder
/// yang sama, lalu direname ke target. `Drop` membatalkan (hapus temp) bila
/// `commit()` belum dipanggil.
pub struct AtomicWriter {
    target: PathBuf,
    tmp: PathBuf,
    file: Option<File>,
    done: bool,
    durability: Durability,
}

impl AtomicWriter {
    /// Mulai sesi tulis atomik ke `target` (folder dibuat bila belum ada).
    /// Default `Durability::Durable` — fsync sebelum rename.
    pub fn new(target: impl AsRef<Path>) -> VeloxResult<Self> {
        Self::with_durability(target, Durability::Durable)
    }

    /// Mulai sesi tulis atomik tanpa fsync (`Buffered`) — jauh lebih cepat,
    /// data tidak dijamin sampai ke disk bila listrik mati.
    pub fn new_buffered(target: impl AsRef<Path>) -> VeloxResult<Self> {
        Self::with_durability(target, Durability::Buffered)
    }

    /// Mulai sesi tulis atomik dengan tingkat daya tahan yang dipilih.
    pub fn with_durability(
        target: impl AsRef<Path>,
        durability: Durability,
    ) -> VeloxResult<Self> {
        let target = target.as_ref().to_path_buf();
        let dir = target
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        fs::create_dir_all(&dir)?;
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
            done: false,
            durability,
        })
    }

    /// Tulis potongan data (boleh dipanggil berkali-kali).
    pub fn write(&mut self, data: &[u8]) -> VeloxResult<()> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| VeloxError::Other("writer already committed".into()))?;
        file.write_all(data)?;
        Ok(())
    }

    /// Fsync + rename atomik ke target. Setelah ini writer tidak bisa dipakai.
    /// Fsync dilewati untuk `Durability::Buffered`.
    pub fn commit(mut self) -> VeloxResult<()> {
        let file = self
            .file
            .take()
            .ok_or_else(|| VeloxError::Other("writer already committed".into()))?;
        if self.durability == Durability::Durable {
            file.sync_all()?;
        }
        drop(file);
        replace_file(&self.tmp, &self.target, self.durability == Durability::Durable)?;
        self.done = true;
        Ok(())
    }

    /// Batalkan: hapus temp tanpa menyentuh target.
    pub fn abort(&mut self) {
        self.file = None;
        let _ = fs::remove_file(&self.tmp);
        self.done = true;
    }
}

impl Drop for AtomicWriter {
    fn drop(&mut self) {
        if !self.done {
            let _ = fs::remove_file(&self.tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "velox_atomic_{}_{name}",
            std::process::id()
        ))
    }

    #[test]
    fn atomic_write_creates_and_reads_back() {
        let p = tmp_path("create.bin");
        let _ = fs::remove_file(&p);
        AtomicWriter::new(&p).unwrap().commit().unwrap();
        assert!(p.exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn atomic_write_with_data() {
        let p = tmp_path("data.bin");
        let _ = fs::remove_file(&p);
        let mut w = AtomicWriter::new(&p).unwrap();
        w.write(b"hello ").unwrap();
        w.write(b"world").unwrap();
        w.commit().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"hello world");
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn atomic_overwrite_existing_file() {
        let p = tmp_path("overwrite.bin");
        let _ = fs::remove_file(&p);
        fs::write(&p, b"old").unwrap();

        let mut w = AtomicWriter::new(&p).unwrap();
        w.write(b"new").unwrap();
        w.commit().unwrap();

        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn abort_leaves_no_temp_and_keeps_target() {
        let p = tmp_path("abort.bin");
        let _ = fs::remove_file(&p);
        fs::write(&p, b"original").unwrap();

        let mut w = AtomicWriter::new(&p).unwrap();
        w.write(b"never-lands").unwrap();
        w.abort();

        assert_eq!(std::fs::read(&p).unwrap(), b"original");
        let tmp = p.parent().unwrap().join(format!(".{}.velox-tmp", p.file_name().unwrap().to_string_lossy()));
        assert!(!tmp.exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn drop_without_commit_cleans_temp() {
        let p = tmp_path("drop.bin");
        let _ = fs::remove_file(&p);
        {
            let mut w = AtomicWriter::new(&p).unwrap();
            w.write(b"discarded").unwrap();
        }
        let tmp = p.parent().unwrap().join(format!(".{}.velox-tmp", p.file_name().unwrap().to_string_lossy()));
        assert!(!tmp.exists());
        assert!(!p.exists());
    }

    #[test]
    fn no_temp_left_after_commit() {
        let p = tmp_path("cleanup.bin");
        let _ = fs::remove_file(&p);
        AtomicWriter::new(&p).unwrap().commit().unwrap();
        let tmp = p.parent().unwrap().join(format!(".{}.velox-tmp", p.file_name().unwrap().to_string_lossy()));
        assert!(!tmp.exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn buffered_roundtrip() {
        let p = tmp_path("buf.bin");
        let _ = fs::remove_file(&p);
        let mut w = AtomicWriter::new_buffered(&p).unwrap();
        w.write(b"buffered").unwrap();
        w.commit().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"buffered");
        let tmp = p.parent().unwrap().join(format!(".{}.velox-tmp", p.file_name().unwrap().to_string_lossy()));
        assert!(!tmp.exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn buffered_overwrite_existing() {
        let p = tmp_path("buf2.bin");
        let _ = fs::remove_file(&p);
        fs::write(&p, b"old").unwrap();
        let mut w = AtomicWriter::new_buffered(&p).unwrap();
        w.write(b"new").unwrap();
        w.commit().unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn buffered_abort_cleans_temp_keeps_target() {
        let p = tmp_path("buf_abort.bin");
        let _ = fs::remove_file(&p);
        fs::write(&p, b"original").unwrap();
        let mut w = AtomicWriter::new_buffered(&p).unwrap();
        w.write(b"never").unwrap();
        w.abort();
        assert_eq!(std::fs::read(&p).unwrap(), b"original");
        let tmp = p.parent().unwrap().join(format!(".{}.velox-tmp", p.file_name().unwrap().to_string_lossy()));
        assert!(!tmp.exists());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn default_is_durable() {
        let p = tmp_path("durable.bin");
        let _ = fs::remove_file(&p);
        let w = AtomicWriter::new(&p).unwrap();
        assert_eq!(w.durability, Durability::Durable);
        let _ = fs::remove_file(&p);
    }
}
