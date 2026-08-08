//! Handle file **tanpa locking** — `SharedFile` membuka file dengan mode
//! share agar bisa membaca file yang sedang ditulis proses lain.
//!
//! Windows: `share_mode(FILE_SHARE_READ|WRITE|DELETE)` — tanpa ini std `fs`
//! men-deny pembaca lain. Unix: `open(2)` sudah shared secara default.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::error::VeloxResult;

/// Mode akses saat membuka `SharedFile`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareMode {
    Read,
    Write,
    ReadWrite,
}

const FILE_SHARE_READ: u32 = 0x1;
const FILE_SHARE_WRITE: u32 = 0x2;
const FILE_SHARE_DELETE: u32 = 0x4;

/// File yang dibuka dengan share mode (baca tanpa memblokir penulis lain).
pub struct SharedFile {
    file: File,
}

impl SharedFile {
    /// Buka file dengan mode share. File harus sudah ada.
    pub fn open(path: impl AsRef<Path>, mode: ShareMode) -> VeloxResult<Self> {
        Ok(Self {
            file: open_shared(path.as_ref(), mode)?,
        })
    }

    /// Baca sampai `buf` terisi / EOF, mulai dari `offset` (tanpa lock).
    pub fn read_at(&mut self, buf: &mut [u8], offset: u64) -> VeloxResult<usize> {
        self.file.seek(SeekFrom::Start(offset))?;
        Ok(self.file.read(buf)?)
    }

    /// Baca seluruh isi file.
    pub fn read_to_end(&mut self) -> VeloxResult<Vec<u8>> {
        let mut buf = Vec::new();
        self.file.read_to_end(&mut buf)?;
        Ok(buf)
    }

    /// Ukuran file saat ini.
    pub fn len(&self) -> VeloxResult<u64> {
        Ok(self.file.metadata()?.len())
    }

    /// Apakah file kosong (ukuran 0).
    pub fn is_empty(&self) -> VeloxResult<bool> {
        Ok(self.len()? == 0)
    }

    /// Akses ke `std::fs::File` mentah.
    pub fn as_file(&self) -> &File {
        &self.file
    }
}

/// Buka file dengan share mode lintas platform.
pub fn open(path: impl AsRef<Path>, mode: ShareMode) -> VeloxResult<SharedFile> {
    SharedFile::open(path, mode)
}

#[cfg(windows)]
fn open_shared(path: &Path, mode: ShareMode) -> VeloxResult<File> {
    use std::os::windows::fs::OpenOptionsExt;

    let mut opt = OpenOptions::new();
    match mode {
        ShareMode::Read => {
            opt.read(true);
        }
        ShareMode::Write => {
            opt.write(true);
        }
        ShareMode::ReadWrite => {
            opt.read(true).write(true);
        }
    }
    opt.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE);
    Ok(opt.open(path)?)
}

#[cfg(not(windows))]
fn open_shared(path: &Path, mode: ShareMode) -> VeloxResult<File> {
    let mut opt = OpenOptions::new();
    match mode {
        ShareMode::Read => {
            opt.read(true);
        }
        ShareMode::Write => {
            opt.write(true);
        }
        ShareMode::ReadWrite => {
            opt.read(true).write(true);
        }
    }
    Ok(opt.open(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_shared_read_returns_data() {
        let p = std::env::temp_dir().join(format!("velox_shared_{}.bin", std::process::id()));
        std::fs::write(&p, b"shared-data").unwrap();

        let mut f = SharedFile::open(&p, ShareMode::Read).unwrap();
        let mut buf = [0u8; 6];
        let n = f.read_at(&mut buf, 0).unwrap();
        assert_eq!(&buf[..n], b"shared");
        assert_eq!(f.len().unwrap(), 11);

        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn read_at_offset() {
        let p = std::env::temp_dir().join(format!("velox_shared2_{}.bin", std::process::id()));
        std::fs::write(&p, b"0123456789").unwrap();

        let mut f = SharedFile::open(&p, ShareMode::Read).unwrap();
        let mut buf = [0u8; 3];
        let n = f.read_at(&mut buf, 4).unwrap();
        assert_eq!(&buf[..n], b"456");

        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn open_missing_is_error() {
        assert!(SharedFile::open("no-such-file-velox", ShareMode::Read).is_err());
    }
}
