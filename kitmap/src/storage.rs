//! Storage layer: mmap read, **pwrite in-place** write, page allocator, free-list.
//!
//! Desain write: tiap operasi menulis **hanya page/header yang berubah** pada
//! offset-nya (`FileExt::write_at`) — biaya O(page), bukan O(seluruh file).
//! File dibuka sekali sebagai handle persisten dengan share-mode `DELETE`
//! (Windows) agar `compact` tetap bisa me-rename file saat handle terbuka.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::RwLock;

#[cfg(windows)]
use std::os::windows::fs::FileExt;
#[cfg(unix)]
use std::os::unix::fs::FileExt;

use crate::error::{KitmapError, KitmapResult};
use crate::format::{Header, PageId, SlotPage, PAGE_SIZE, HEADER_SIZE, unpack_offset};

// ─── Storage ──────────────────────────────────────────────────────────────────

/// Storage engine untuk file .kitmap.
///
/// I/O:
/// - **Read**: `velox::map` (mmap) untuk akses cepat tanpa syscall.
/// - **Write**: pwrite in-place per page via `FileExt::write_at` (handle file
///   persisten, share-mode DELETE di Windows). Hanya page/header yang berubah
///   yang ditulis ke disk — tidak ada rewrite file utuh.
/// - **Durability**: mode non-`fast` memanggil `sync_data` (fsync); mode
///   `fast` menulis langsung tanpa fsync.
pub struct Storage {
    path: PathBuf,
    header: Arc<RwLock<Header>>,
    /// Cache halaman dalam memori (page_id → bytes).
    page_cache: RwLock<Vec<Option<Vec<u8>>>>,
    /// Handle file persisten untuk pwrite in-place.
    file: RwLock<File>,
}

impl Storage {
    /// Buat file `.kitmap` kosong yang valid **tanpa membukanya** — file ditulis
    /// lalu handle ditutup. Overwrite bila file sudah ada. Folder parent dibuat
    /// otomatis. Return path final (dengan ekstensi `.kitmap`).
    ///
    /// File hasil `create` bisa langsung dibuka via [`Storage::open`] /
    /// [`crate::Kitmap::open`]. `schema_fingerprint` di-set bila `create`
    /// dipakai untuk menyiapkan file schema (`create_with_schema`).
    pub fn create(path: impl AsRef<Path>, schema_fingerprint: u64) -> KitmapResult<PathBuf> {
        let p = path.as_ref().to_path_buf();
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let header = Header::new_with_fingerprint(schema_fingerprint);
        let mut data = vec![0u8; HEADER_SIZE as usize + PAGE_SIZE as usize];
        data[..64].copy_from_slice(&header.to_bytes());
        velox::write(&p, &data)?;
        Ok(p)
    }

    /// Buka file .kitmap (buat baru jika belum ada). Folder parent otomatis
    /// dibuat bila belum ada (gaya `velox::write`).
    pub fn open(path: impl AsRef<Path>) -> KitmapResult<Self> {
        let p = path.as_ref().to_path_buf();
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = open_rw(&p)?;
        let header = match std::fs::metadata(&p) {
            Ok(m) if m.len() >= HEADER_SIZE => Header::from_file(&p)?,
            _ => {
                let h = Header::new();
                Self::write_initial_file(&file, &h)?;
                h
            }
        };
        let page_count = header.next_page_id as usize;
        let mut cache = Vec::with_capacity(page_count);
        cache.resize_with(page_count, || None);

        Ok(Self {
            path: p,
            header: Arc::new(RwLock::new(header)),
            page_cache: RwLock::new(cache),
            file: RwLock::new(file),
        })
    }

    fn write_initial_file(file: &File, header: &Header) -> KitmapResult<()> {
        let mut data = vec![0u8; HEADER_SIZE as usize + PAGE_SIZE as usize];
        data[..64].copy_from_slice(&header.to_bytes());
        write_at(file, &data, 0)?;
        Ok(())
    }

    /// Path file `.kitmap` yang sedang dibuka.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Referensi ke header (Arc<RwLock<Header>>).
    pub fn header(&self) -> &Arc<RwLock<Header>> {
        &self.header
    }

    /// Jumlah document aktif (dari header).
    pub fn doc_count(&self) -> u64 {
        self.header.read().doc_count
    }

    // ─── Read Page ─────────────────────────────────────────────────────────

    /// Baca halaman dari cache atau mmap.
    fn read_page_raw(&self, page_id: PageId) -> KitmapResult<Vec<u8>> {
        let idx = page_id.0 as usize;

        // Cek cache dulu
        {
            let cache = self.page_cache.read();
            if idx < cache.len()
                && let Some(ref data) = cache[idx] {
                    return Ok(data.clone());
                }
        }

        // Baca dari mmap (bila file hilang saat runtime → auto-recreate dulu)
        let mapped = match velox::map(&self.path) {
            Ok(m) => m,
            Err(_) => {
                self.recreate_if_missing()?;
                velox::map(&self.path)?
            }
        };
        let offset = page_id.offset() as usize;
        let end = offset + PAGE_SIZE as usize;
        if end > mapped.len() {
            return Err(KitmapError::InvalidFormat(format!(
                "page {} out of bounds (file has {} bytes)",
                page_id.0,
                mapped.len()
            )));
        }
        let page_data = mapped.read_at(offset, PAGE_SIZE as usize)
            .ok_or_else(|| KitmapError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "failed to read page from mmap",
            )))?
            .to_vec();

        // Simpan ke cache
        {
            let mut cache = self.page_cache.write();
            if idx >= cache.len() {
                cache.resize_with(idx + 1, || None);
            }
            cache[idx] = Some(page_data.clone());
        }

        Ok(page_data)
    }

    /// Baca page dan return offset pembacaan (untuk doc records).
    pub fn read_page(&self, page_id: PageId) -> KitmapResult<Vec<u8>> {
        self.read_page_raw(page_id)
    }

    // ─── Write Page ────────────────────────────────────────────────────────

    /// Tulis halaman secara in-place (pwrite) pada offset page.
    fn write_page_bytes(&self, page_id: PageId, data: &[u8], fast: bool) -> KitmapResult<()> {
        debug_assert_eq!(data.len(), PAGE_SIZE as usize);
        self.recreate_if_missing()?;
        let offset = page_id.offset();
        let end = offset + PAGE_SIZE as u64;

        {
            let file = self.file.read();
            let file_size = file.metadata()?.len();
            if end > file_size {
                // Extend file bila page berada di luar EOF
                file.set_len(end)?;
            }
            write_at(&file, data, offset)?;
            if !fast {
                file.sync_data()?;
            }
        }

        // Invalidate cache
        let idx = page_id.0 as usize;
        {
            let mut cache = self.page_cache.write();
            if idx < cache.len() {
                cache[idx] = Some(data.to_vec());
            }
        }

        Ok(())
    }

    /// Tulis halaman (mode buffered — pwrite + fsync, durable).
    pub fn write_page_buffered(&self, page_id: PageId, data: &[u8]) -> KitmapResult<()> {
        self.write_page_bytes(page_id, data, false)
    }

    /// Tulis halaman (mode fast — pwrite langsung, tanpa fsync).
    pub fn write_page_fast(&self, page_id: PageId, data: &[u8]) -> KitmapResult<()> {
        self.write_page_bytes(page_id, data, true)
    }

    /// Tandai record (via data offset `(page << SLOT_SHIFT) | slot`) sebagai
    /// deleted (soft delete / tombstone). Dipakai delete agar scan/compact
    /// melewatkan doc ini. In-place, hanya byte flags yang diubah.
    pub fn mark_record_deleted(&self, data_offset: u32, fast: bool) -> KitmapResult<()> {
        let (page_id, slot) = unpack_offset(data_offset);
        let mut data = self.read_page(PageId(page_id))?;
        if SlotPage::mark_deleted(&mut data, slot) {
            self.write_page_bytes(PageId(page_id), &data, fast)?;
        }
        Ok(())
    }

    // ─── Flush Header ──────────────────────────────────────────────────────

    /// Tulis header (64B pertama) secara in-place.
    pub fn flush_header(&self, fast: bool) -> KitmapResult<()> {
        self.recreate_if_missing()?;
        let bytes = self.header.read().to_bytes();
        let file = self.file.read();
        write_at(&file, &bytes, 0)?;
        if !fast {
            file.sync_data()?;
        }
        Ok(())
    }

    // ─── Allocate / Free Pages ─────────────────────────────────────────────

    /// Alokasi page baru.
    pub fn allocate_page(&self) -> KitmapResult<PageId> {
        let mut h = self.header.write();
        let id = PageId(h.next_page_id);
        h.next_page_id += 1;

        // Expand cache
        let idx = id.0 as usize;
        {
            let mut cache = self.page_cache.write();
            if idx >= cache.len() {
                cache.resize_with(idx + 1, || None);
            }
            cache[idx] = Some(vec![0u8; PAGE_SIZE as usize]);
        }

        Ok(id)
    }

    /// Tandai page sebagai deleted (dimasukkan ke free-list).
    pub fn free_page(&self, page_id: PageId) {
        let mut h = self.header.write();
        let old_free = h.free_page_id;
        h.free_page_id = page_id;

        // Tulis pointer ke free-list di dalam page itu sendiri (8 byte pertama = next_free)
        let mut page_data = vec![0u8; PAGE_SIZE as usize];
        page_data[0..8].copy_from_slice(&old_free.0.to_le_bytes());
        let idx = page_id.0 as usize;
        {
            let mut cache = self.page_cache.write();
            if idx >= cache.len() {
                cache.resize_with(idx + 1, || None);
            }
            cache[idx] = Some(page_data);
        }
    }

    // ─── Auto-Recreate ───────────────────────────────────────────────────────

    /// Auto-recreate file `.kitmap` saat file hilang di disk saat runtime.
    ///
    /// Hanya **file fisik** yang ditulis ulang dari state RAM (header + page
    /// cache). Data di RAM (header, tree, cache) **tidak di-reset** — operasi
    /// selanjutnya tetap ringan, tanpa rebuild/scan seluruh isi. Nama file dan
    /// lokasi mengikuti path yang dipakai saat `open`.
    fn recreate_if_missing(&self) -> KitmapResult<()> {
        if self.path.exists() {
            return Ok(());
        }
        self.recreate_file()
    }

    /// Tulis ulang file `.kitmap` yang valid dengan mematerialisasi state RAM:
    /// header (RAM, termasuk doc_count & fingerprint) + seluruh page yang ada
    /// di cache. Page yang belum pernah disentuh ditulis sebagai page nol.
    /// Handle file lama diganti dengan handle baru (file lama sudah hilang).
    fn recreate_file(&self) -> KitmapResult<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let header = self.header.read();
        let page_count = header.next_page_id as usize;
        let header_bytes = header.to_bytes();
        drop(header);

        let cache = self.page_cache.read();
        let mut file_buf = vec![0u8; HEADER_SIZE as usize + page_count * PAGE_SIZE as usize];
        file_buf[..HEADER_SIZE as usize].copy_from_slice(&header_bytes);
        for (idx, slot) in cache.iter().enumerate().take(page_count) {
            if let Some(data) = slot {
                let off = HEADER_SIZE as usize + idx * PAGE_SIZE as usize;
                file_buf[off..off + PAGE_SIZE as usize].copy_from_slice(data);
            }
        }
        drop(cache);

        velox::write(&self.path, &file_buf)?;

        let new_file = open_rw(&self.path)?;
        {
            let mut f = self.file.write();
            *f = new_file;
        }
        Ok(())
    }

    // ─── Reload ──────────────────────────────────────────────────────────────

    /// Reload header dan clear cache (untuk compact/replace file).
    /// Reopen handle file karena path sudah diganti file baru oleh `compact`.
    pub fn reload(&self) -> KitmapResult<()> {
        let new_file = open_rw(&self.path)?;
        {
            let mut f = self.file.write();
            *f = new_file;
        }
        let h = Header::from_file(&self.path)?;
        let page_count = h.next_page_id as usize;
        {
            let mut cache = self.page_cache.write();
            cache.clear();
            cache.resize_with(page_count, || None);
        }
        {
            let mut hdr = self.header.write();
            *hdr = h;
        }
        Ok(())
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Buka file read+write (buat bila belum ada) dengan share-mode `DELETE`
/// di Windows agar file tetap bisa diganti lewat rename saat handle terbuka.
fn open_rw(path: &Path) -> KitmapResult<File> {
    let mut opt = OpenOptions::new();
    opt.read(true).write(true).create(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x1;
        const FILE_SHARE_WRITE: u32 = 0x2;
        const FILE_SHARE_DELETE: u32 = 0x4;
        opt.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE);
    }
    Ok(opt.open(path)?)
}

/// pwrite posisional: tulis `data` pada `offset`, pastikan seluruh byte tertulis.
fn write_at(file: &File, mut buf: &[u8], mut offset: u64) -> KitmapResult<()> {
    while !buf.is_empty() {
        let n = {
            #[cfg(windows)]
            {
                file.seek_write(buf, offset)?
            }
            #[cfg(unix)]
            {
                file.write_at(buf, offset)?
            }
        };
        if n == 0 {
            return Err(KitmapError::Io(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "pwrite wrote 0 bytes",
            )));
        }
        offset += n as u64;
        buf = &buf[n..];
    }
    Ok(())
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn open_creates_new_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.doc_count(), 0);
        assert!(path.exists());
    }

    #[test]
    fn open_creates_parent_directories() {
        let dir = tempdir().unwrap();
        // Path bersarang yang folder-nya belum ada.
        let path = dir.path().join("a/b/c/test.kitmap");
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.doc_count(), 0);
        assert!(path.exists(), "file harus dibuat di parent yang baru dibuat");
    }

    #[test]
    fn open_existing_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        {
            let _ = Storage::open(&path).unwrap();
        }
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.doc_count(), 0);
    }

    #[test]
    fn allocate_page_increments() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        let storage = Storage::open(&path).unwrap();
        let p1 = storage.allocate_page().unwrap();
        let p2 = storage.allocate_page().unwrap();
        assert_eq!(p1.0 + 1, p2.0);
    }

    #[test]
    fn read_write_page_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        let storage = Storage::open(&path).unwrap();
        let page_id = storage.allocate_page().unwrap();
        let data = vec![0xAB; PAGE_SIZE as usize];
        storage.write_page_fast(page_id, &data).unwrap();
        let read_back = storage.read_page(page_id).unwrap();
        assert_eq!(read_back, data);
    }

    #[test]
    fn write_is_in_place_not_whole_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        let storage = Storage::open(&path).unwrap();
        let p1 = storage.allocate_page().unwrap();
        let p2 = storage.allocate_page().unwrap();
        storage
            .write_page_fast(p1, &vec![0x11; PAGE_SIZE as usize])
            .unwrap();
        storage
            .write_page_fast(p2, &vec![0x22; PAGE_SIZE as usize])
            .unwrap();
        // File tidak boleh sebesar rewrite utuh; hanya header + 3 page
        let len = std::fs::metadata(&path).unwrap().len();
        assert_eq!(len, HEADER_SIZE + 3 * PAGE_SIZE as u64);
        assert_eq!(storage.read_page(p1).unwrap(), vec![0x11; PAGE_SIZE as usize]);
        assert_eq!(storage.read_page(p2).unwrap(), vec![0x22; PAGE_SIZE as usize]);
    }

    #[test]
    fn write_recreates_deleted_file_from_ram() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("recreate.kitmap");
        let storage = Storage::open(&path).unwrap();
        let page_id = storage.allocate_page().unwrap();
        let data = vec![0xAB; PAGE_SIZE as usize];
        storage.write_page_fast(page_id, &data).unwrap();

        std::fs::remove_file(&path).unwrap();
        assert!(!path.exists());

        // Operasi tulis berikutnya harus auto-recreate file dari state RAM
        // (header + cache) tanpa reset, dan page tetap terbaca.
        storage.write_page_fast(page_id, &data).unwrap();
        assert!(path.exists(), "write harus membuat ulang file yang hilang");
        assert_eq!(storage.read_page(page_id).unwrap(), data);
        let header = Header::from_file(&path).unwrap();
        assert_eq!(header.doc_count, storage.doc_count());
    }

    #[test]
    fn flush_header_recreates_deleted_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("flush_recreate.kitmap");
        let storage = Storage::open(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        storage.flush_header(false).unwrap();
        assert!(path.exists(), "flush header harus membuat ulang file");
        let header = Header::from_file(&path).unwrap();
        assert_eq!(header.doc_count, 0);
    }
}
