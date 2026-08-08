//! `MappedFile` — memory-mapped read-only file. Banyak thread bisa membaca
//! data yang sama secara zero-copy **tanpa lock**.

use std::fs::File;
use std::path::Path;

use crate::error::{VeloxError, VeloxResult};

/// Memory-mapped file read-only. Immutable → `Send + Sync`, cocok dibagikan
/// antar thread untuk pemrosesan paralel tanpa mutex.
pub struct MappedFile {
    map: memmap2::Mmap,
}

impl MappedFile {
    /// Peta-kan file ke memori (read-only). File harus sudah ada.
    pub fn open(path: impl AsRef<Path>) -> VeloxResult<Self> {
        let p = path.as_ref();
        let file = File::open(p).map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
        let map = unsafe { memmap2::Mmap::map(&file) }?;
        Ok(Self { map })
    }

    /// Seluruh isi file sebagai byte slice (zero-copy).
    pub fn as_bytes(&self) -> &[u8] {
        &self.map
    }

    /// Panjang file dalam byte.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Slice zero-copy pada rentang `[offset, offset+len)`.
    pub fn read_at(&self, offset: usize, len: usize) -> Option<&[u8]> {
        let end = offset.checked_add(len)?;
        if end > self.len() {
            return None;
        }
        Some(&self.map[offset..end])
    }

    /// Iterasi seluruh file per-chunk (zero-copy, tanpa alokasi per chunk).
    pub fn chunks(&self, size: usize) -> impl Iterator<Item = &[u8]> + '_ {
        self.map.chunks(size.max(1))
    }
}

impl AsRef<[u8]> for MappedFile {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Buka file sebagai memory-mapped (read-only, lock-free).
pub fn map(path: impl AsRef<Path>) -> VeloxResult<MappedFile> {
    MappedFile::open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_reads_file() {
        let p = std::env::temp_dir().join(format!("velox_mmap_{}.bin", std::process::id()));
        let data: Vec<u8> = (0..4096u16).map(|i| (i % 256) as u8).collect();
        std::fs::write(&p, &data).unwrap();

        let m = map(&p).unwrap();
        assert_eq!(m.len(), 4096);
        assert_eq!(m.read_at(0, 4), Some(&[0u8, 1, 2, 3][..]));
        assert_eq!(m.read_at(4092, 4), Some(&[252u8, 253, 254, 255][..]));
        assert_eq!(m.read_at(4095, 4), None); // melewati batas

        let sum: usize = m.chunks(64).map(|c| c.len()).sum();
        assert_eq!(sum, 4096);

        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn map_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<MappedFile>();
    }

    #[test]
    fn map_missing_returns_not_found() {
        assert!(matches!(map("no-such-file-velox-mmap"), Err(VeloxError::NotFound(_))));
    }
}
