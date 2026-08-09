//! Storage layer (V3 — hybrid in-place + compressed append region).
//!
//! Desain:
//! - **Index Region** (B+Tree): page fixed 4KB, ditulis **pwrite in-place**
//!   via `FileExt::write_at` pada offset `HEADER_SIZE + page_id*4096`.
//! - **Hot Slot**: satu page data aktif (4KB, uncompressed) di RAM; record
//!   baru di-append ke sini dan di-pwrite ke offset `header.hot_slot_offset`
//!   (tepat di ujung cold region).
//! - **Cold Region**: page data yang **penuh (sealed)** dikompres **zstd**
//!   dan di-append sebagai blok variable-length:
//!   `[magic "KMB1"][data_id][len][kind][crc32][payload terkompres]`.
//!   Direktori blok (offset+len, ~16B/blok) selalu di-RAM; **payload**
//!   didekompres **sekali** lalu page mentahnya di-cache LRU (bounded via
//!   `StorageOptions.cache_limit_bytes`) dan dibaca dari disk bila ter-evict.
//!   File direbuild ulang dari cache saat file hilang (auto-recreate).
//! - **Slack Reserve** (~3MB): gap antara index region dan cold region sebagai
//!   ruang tumbuh index sebelum auto-compact dipicu (`index_space_exhausted`).
//!
//! Durability: mode non-`fast` memanggil `sync_data` (fsync); mode `fast`
//! menulis langsung tanpa fsync. File dibuka dengan share-mode `DELETE`
//! (Windows) agar `compact` tetap bisa me-rename file saat handle terbuka.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lru::LruCache;
use parking_lot::{Mutex, RwLock};

#[cfg(windows)]
use std::os::windows::fs::FileExt;
#[cfg(unix)]
use std::os::unix::fs::FileExt;

use crate::error::{KitmapError, KitmapResult};
use crate::format::{
    Header, PageId, SlotPage, HEADER_SIZE, PAGE_SIZE, INDEX_SPACE_THRESHOLD,
    BLOCK_HEADER_SIZE, cold_block_header, decode_cold_block, encode_cold_block, unpack_offset,
};

/// Buffer page data kosong (slot page empty, 4KB).
fn empty_slot_page() -> Vec<u8> {
    let mut buf = vec![0u8; PAGE_SIZE as usize];
    SlotPage::empty().encode(buf.as_mut_slice().try_into().unwrap());
    buf
}

// ─── Opsi Buka (cache & lock) ─────────────────────────────────────────────────

/// Opsi pembukaan storage: batas cache (RAM) dan cross-process lock (T-035).
#[derive(Debug, Clone, Copy)]
pub struct StorageOptions {
    /// Batas total RAM yang dipakai cache (page index + blok cold payload),
    /// dalam byte. `None` = tanpa batas (perilaku lama: semua di-RAM).
    pub cache_limit_bytes: Option<usize>,
    /// Ambil exclusive lock (`{path}.kitlock`) saat buka. `true` = default.
    pub lock: bool,
}

impl Default for StorageOptions {
    fn default() -> Self {
        Self {
            cache_limit_bytes: None,
            lock: true,
        }
    }
}

/// Lokasi blok cold di disk (offset + panjang). Selalu di-RAM (~16B/blok)
/// supaya blok tetap bisa dibaca ulang dari disk tanpa cache payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BlockLoc {
    pub(crate) offset: u64,
    pub(crate) len: u64,
}

// ─── Cache (LRU, bounded) ─────────────────────────────────────────────────────

/// Cache bersama untuk page index + blok cold, dengan satu budget byte.
/// `None` limit = cache tak terbatas (tidak pernah di-evict).
struct Cache {
    limit_bytes: Option<usize>,
    index: LruCache<u64, Vec<u8>>,
    block: LruCache<u64, Vec<u8>>,
    index_bytes: usize,
    block_bytes: usize,
}

impl Cache {
    fn new(limit_bytes: Option<usize>) -> Self {
        Self {
            limit_bytes,
            index: LruCache::unbounded(),
            block: LruCache::unbounded(),
            index_bytes: 0,
            block_bytes: 0,
        }
    }

    fn clear(&mut self) {
        self.index.clear();
        self.block.clear();
        self.index_bytes = 0;
        self.block_bytes = 0;
    }

    fn index_get(&mut self, key: &u64) -> Option<&Vec<u8>> {
        self.index.get(key)
    }

    fn block_get(&mut self, key: &u64) -> Option<&Vec<u8>> {
        self.block.get(key)
    }

    fn index_put(&mut self, key: u64, value: Vec<u8>) {
        self.index_bytes += value.len();
        if let Some(old) = self.index.put(key, value) {
            self.index_bytes = self.index_bytes.saturating_sub(old.len());
        }
        self.evict();
    }

    fn block_put(&mut self, key: u64, value: Vec<u8>) {
        self.block_bytes += value.len();
        if let Some(old) = self.block.put(key, value) {
            self.block_bytes = self.block_bytes.saturating_sub(old.len());
        }
        self.evict();
    }

    fn evict(&mut self) {
        let Some(limit) = self.limit_bytes else {
            return;
        };
        while self.index_bytes + self.block_bytes > limit {
            // Evict dari cache yang paling banyak memegang byte (fair-ish).
            if self.block_bytes >= self.index_bytes {
                match self.block.pop_lru() {
                    Some((_, v)) => self.block_bytes = self.block_bytes.saturating_sub(v.len()),
                    None => break,
                }
            } else {
                match self.index.pop_lru() {
                    Some((_, v)) => self.index_bytes = self.index_bytes.saturating_sub(v.len()),
                    None => break,
                }
            }
        }
    }
}

// ─── Storage ──────────────────────────────────────────────────────────────────

/// Storage engine untuk file .kitmap (V3).
pub struct Storage {
    path: PathBuf,
    header: Arc<RwLock<Header>>,
    /// Cache page index (B+Tree) — LRU, bisa di-evict (mode bounded).
    cache: Mutex<Cache>,
    /// Direktori blok cold (data_page_id → offset+len di disk). Selalu di RAM,
    /// kecil (~16B/blok) — payload dibaca on-demand via cache/disk.
    block_dir: RwLock<Vec<Option<BlockLoc>>>,
    /// Page data aktif (hot slot) — raw 4KB di RAM.
    hot_slot: RwLock<Vec<u8>>,
    /// Byte berikutnya untuk append blok cold (= `header.hot_slot_offset`).
    cold_end: RwLock<u64>,
    /// Handle file persisten untuk pwrite in-place.
    file: RwLock<File>,
    /// Handle file lock sidecar `{path}.kitlock` (T-035). Dipegang selama
    /// storage hidup → lock lepas otomatis saat `Drop` (file handle ditutup).
    /// `None` bila dibuka dengan `StorageOptions.lock = false`.
    lock: Option<File>,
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
        let mut data = vec![0u8; header.hot_slot_offset as usize + PAGE_SIZE as usize];
        data[..HEADER_SIZE as usize].copy_from_slice(&header.to_bytes());
        let hot_start = header.hot_slot_offset as usize;
        let hot = empty_slot_page();
        data[hot_start..hot_start + PAGE_SIZE as usize].copy_from_slice(&hot);
        velox::write(&p, &data)?;
        Ok(p)
    }

    /// Buka file .kitmap dengan opsi (batas cache / lock). Buat baru jika belum
    /// ada. Folder parent otomatis dibuat bila belum ada (gaya `velox::write`).
    pub fn open_opt(path: impl AsRef<Path>, options: StorageOptions) -> KitmapResult<Self> {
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

        let mut storage = Self {
            path: p.clone(),
            header: Arc::new(RwLock::new(header.clone())),
            cache: Mutex::new(Cache::new(options.cache_limit_bytes)),
            block_dir: RwLock::new(Vec::new()),
            hot_slot: RwLock::new(Vec::new()),
            cold_end: RwLock::new(header.cold_start_offset),
            file: RwLock::new(file),
            lock: None,
        };
        storage.load_state()?;
        if options.lock {
            storage.lock = Some(acquire_lock(&p)?);
        }
        Ok(storage)
    }

    /// Buka file .kitmap (buat baru jika belum ada). Folder parent otomatis
    /// dibuat bila belum ada (gaya `velox::write`).
    pub fn open(path: impl AsRef<Path>) -> KitmapResult<Self> {
        Self::open_opt(path, StorageOptions::default())
    }

    fn write_initial_file(file: &File, header: &Header) -> KitmapResult<()> {
        let mut data = vec![0u8; header.hot_slot_offset as usize + PAGE_SIZE as usize];
        data[..HEADER_SIZE as usize].copy_from_slice(&header.to_bytes());
        let hot_start = header.hot_slot_offset as usize;
        let hot = empty_slot_page();
        data[hot_start..hot_start + PAGE_SIZE as usize].copy_from_slice(&hot);
        write_at(file, &data, 0)?;
        Ok(())
    }

    /// Muat state runtime dari file: cache index, scan cold region → block_dir,
    /// hot slot. Dipanggil saat `open` dan `reload` (setelah file diganti).
    fn load_state(&self) -> KitmapResult<()> {
        let file_len = std::fs::metadata(&self.path)?.len();
        let h = self.header.read().clone();

        // Reset cache (index + block payload).
        self.cache.lock().clear();

        // Scan cold region dari cold_start_offset — berhenti saat magic blok
        // tidak cocok (itu artinya sudah sampai hot slot). Robust terhadap
        // hot_slot_offset yang stale di header.
        let mapped = velox::map(&self.path)?;
        let cold_start = h.cold_start_offset;
        let mut pos = cold_start;
        {
            let mut bd = self.block_dir.write();
            bd.clear();
            let unlimited = self.cache.lock().limit_bytes.is_none();
            while pos + BLOCK_HEADER_SIZE <= file_len {
                let off = pos as usize;
                let head = match mapped.read_at(off, BLOCK_HEADER_SIZE as usize) {
                    Some(s) => s,
                    None => break,
                };
                let Some(meta) = cold_block_header(head) else {
                    break;
                };
                let total = BLOCK_HEADER_SIZE + meta.len as u64;
                if pos + total > file_len {
                    break;
                }
                let idx = meta.data_id as usize;
                if idx >= bd.len() {
                    bd.resize_with(idx + 1, || None);
                }
                bd[idx] = Some(BlockLoc {
                    offset: pos,
                    len: total,
                });
                // Preload payload ke cache hanya saat mode tanpa batas
                // (perilaku lama: semua blok di-RAM). Mode bounded → lazy.
                // Cache menyimpan page mentah (sudah dekompres).
                if unlimited
                    && let Some(block) = mapped.read_at(off, total as usize)
                    && let Ok(raw) = decode_cold_block(block)
                {
                    self.cache.lock().block_put(meta.data_id, raw);
                }
                pos += total;
            }
        }

        // Hot slot = sisa setelah cold region.
        let hot_off = pos;
        let mut active = self.header.read().active_data_page;
        if hot_off + PAGE_SIZE as u64 <= file_len {
            if let Some(hot) = mapped.read_at(hot_off as usize, PAGE_SIZE as usize) {
                *self.hot_slot.write() = hot.to_vec();
            }
        } else {
            *self.hot_slot.write() = empty_slot_page();
            active = PageId(0);
        }

        // Crash-window: data_id aktif ternyata sudah di-seal (ada di block_dir)
        // tapi header belum sempat pindah ke page baru → reset agar page baru
        // dialokasi saat append berikutnya.
        {
            let bd = self.block_dir.read();
            let sealed = active.0 != 0
                && bd.get(active.0 as usize).is_some_and(|o| o.is_some());
            if sealed {
                active = PageId(0);
            }
        }
        {
            let mut hdr = self.header.write();
            hdr.active_data_page = active;
            hdr.hot_slot_offset = hot_off;
        }
        *self.cold_end.write() = hot_off;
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

    /// Apakah `field` punya secondary index (baca catalog dari disk).
    pub(crate) fn has_secondary_index(&self, field: &str) -> bool {
        crate::sindex::catalog_fields(self)
            .map(|s| s.contains(field))
            .unwrap_or(false)
    }

    /// Root page B+Tree sekunder untuk `field` (baca catalog dari disk).
    pub(crate) fn secondary_root_of(&self, field: &str) -> KitmapResult<Option<PageId>> {
        Ok(crate::sindex::catalog_map(self)?.get(field).copied())
    }

    // ─── Index Region (B+Tree) ──────────────────────────────────────────────

    /// Baca halaman index dari cache atau mmap.
    fn read_page_raw(&self, page_id: PageId) -> KitmapResult<Vec<u8>> {
        let key = page_id.0;

        // Cek cache dulu
        {
            let mut cache = self.cache.lock();
            if let Some(data) = cache.index_get(&key) {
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
        let page_data = mapped
            .read_at(offset, PAGE_SIZE as usize)
            .ok_or_else(|| {
                KitmapError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "failed to read page from mmap",
                ))
            })?
            .to_vec();

        // Simpan ke cache
        {
            let mut cache = self.cache.lock();
            cache.index_put(key, page_data.clone());
        }

        Ok(page_data)
    }

    /// Baca page index (B+Tree node).
    pub fn read_page(&self, page_id: PageId) -> KitmapResult<Vec<u8>> {
        self.read_page_raw(page_id)
    }

    /// Tulis page index secara in-place (pwrite) pada offset page.
    fn write_page_bytes(&self, page_id: PageId, data: &[u8], fast: bool) -> KitmapResult<()> {
        debug_assert_eq!(data.len(), PAGE_SIZE as usize);
        self.recreate_if_missing()?;
        let h = self.header.read();
        let index_end = HEADER_SIZE + h.next_page_id * PAGE_SIZE as u64;
        if index_end > h.cold_start_offset {
            return Err(KitmapError::InvalidFormat(format!(
                "index region would collide with cold region (next_page_id={}) — auto-compact diperlukan",
                h.next_page_id
            )));
        }
        drop(h);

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

        // Update cache
        {
            let mut cache = self.cache.lock();
            cache.index_put(page_id.0, data.to_vec());
        }

        Ok(())
    }

    /// Tulis page index (mode buffered — pwrite + fsync, durable).
    pub fn write_page_buffered(&self, page_id: PageId, data: &[u8]) -> KitmapResult<()> {
        self.write_page_bytes(page_id, data, false)
    }

    /// Tulis page index (mode fast — pwrite langsung, tanpa fsync).
    pub fn write_page_fast(&self, page_id: PageId, data: &[u8]) -> KitmapResult<()> {
        self.write_page_bytes(page_id, data, true)
    }

    // ─── Data Pages (hot slot + cold region) ────────────────────────────────

    /// Baca page data (`(data_page_id)` → bytes 4KB mentah). Page aktif dibaca
    /// dari RAM hot slot; page sealed didekompres dari blok cold (cache → disk).
    pub fn read_data_page(&self, page_id: PageId) -> KitmapResult<Vec<u8>> {
        let active = self.header.read().active_data_page;
        if page_id == active {
            return Ok(self.hot_slot.read().clone());
        }
        let key = page_id.0;

        // Cache hit → return page mentah langsung (tanpa dekompres ulang).
        if let Some(raw) = self.cache.lock().block_get(&key) {
            return Ok(raw.clone());
        }

        // Cache miss → baca blok terkompres dari disk, dekompres + validasi
        // crc SEKALI, lalu simpan versi mentah di cache.
        let loc = self
            .block_dir
            .read()
            .get(key as usize)
            .and_then(|o| o.as_ref())
            .copied()
            .ok_or_else(|| {
                KitmapError::InvalidFormat(format!("data page {} not found", page_id.0))
            })?;
        let block = self.read_cold_block_at(loc)?;
        let raw = decode_cold_block(&block)?;

        // Simpan page mentah (evict bila over budget).
        self.cache.lock().block_put(key, raw.clone());
        Ok(raw)
    }

    /// Baca blok cold mentah (header + payload terkompres) dari disk pada
    /// offset/panjang yang sudah tercatat di `block_dir`.
    fn read_cold_block_at(&self, loc: BlockLoc) -> KitmapResult<Vec<u8>> {
        let mapped = match velox::map(&self.path) {
            Ok(m) => m,
            Err(_) => {
                self.recreate_if_missing()?;
                velox::map(&self.path)?
            }
        };
        let off = loc.offset as usize;
        let len = loc.len as usize;
        if off + len > mapped.len() {
            return Err(KitmapError::InvalidFormat(format!(
                "cold block at {}..{} out of bounds (file has {} bytes)",
                off,
                off + len,
                mapped.len()
            )));
        }
        mapped.read_at(off, len).ok_or_else(|| {
            KitmapError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "failed to read cold block from mmap",
            ))
        }).map(|s| s.to_vec())
    }
    /// Tulis page data (hot → update RAM + pwrite; cold → recompress + append
    /// blok baru di ujung cold region). Blok lama tetap ada (dead space) —
    /// diklaim kembali oleh `compact`.
    pub fn write_data_page(&self, page_id: PageId, data: &[u8], fast: bool) -> KitmapResult<()> {
        let active = self.header.read().active_data_page;
        if page_id == active {
            {
                let mut hot = self.hot_slot.write();
                hot.clear();
                hot.extend_from_slice(data);
            }
            return self.flush_hot_slot(fast);
        }
        self.append_cold_block(page_id.0, data, fast)
    }

    /// Tandai record (via data offset `(page_id << SLOT_SHIFT) | slot`) sebagai
    /// deleted (soft delete / tombstone). Dipakai delete agar scan/compact
    /// melewatkan doc ini.
    pub fn mark_record_deleted(&self, data_offset: u32, fast: bool) -> KitmapResult<()> {
        let (page_id, slot) = unpack_offset(data_offset);
        let mut data = self.read_data_page(PageId(page_id))?;
        if SlotPage::mark_deleted(&mut data, slot) {
            self.write_data_page(PageId(page_id), &data, fast)?;
        }
        Ok(())
    }

    /// True bila index region nyaris menabrak cold region → auto-compact.
    pub fn index_space_exhausted(&self) -> bool {
        let h = self.header.read();
        let index_end = HEADER_SIZE + h.next_page_id * PAGE_SIZE as u64;
        index_end + INDEX_SPACE_THRESHOLD > h.cold_start_offset
    }

    // ─── Hot Slot (active data page) ────────────────────────────────────────

    /// Pastikan hot slot ada — alokasi page data baru bila belum.
    fn ensure_hot_slot(&self, fast: bool) -> KitmapResult<PageId> {
        let active = self.header.read().active_data_page;
        if active.0 != 0 && !self.hot_slot.read().is_empty() {
            return Ok(active);
        }
        self.new_hot_slot(fast)
    }

    /// Alokasi page data baru, jadikan aktif (hot slot), persist header.
    pub fn new_hot_slot(&self, fast: bool) -> KitmapResult<PageId> {
        let id = {
            let mut h = self.header.write();
            let id = PageId(h.next_data_page_id);
            h.next_data_page_id += 1;
            h.active_data_page = id;
            id
        };
        *self.hot_slot.write() = empty_slot_page();
        self.flush_header(fast)?;
        Ok(id)
    }

    /// Seal hot slot: kompres page aktif → append blok cold. Header
    /// `hot_slot_offset` maju ke ujung blok baru.
    pub fn seal_hot(&self, fast: bool) -> KitmapResult<()> {
        let data_id = self.header.read().active_data_page.0;
        if data_id == 0 {
            return Ok(());
        }
        let raw = self.hot_slot.read().clone();
        self.append_cold_block(data_id, &raw, fast)
    }

    /// Pwrite hot slot (4KB) ke offset `header.hot_slot_offset`.
    fn flush_hot_slot(&self, fast: bool) -> KitmapResult<()> {
        self.recreate_if_missing()?;
        let (bytes, off) = {
            let hot = self.hot_slot.read();
            (hot.clone(), self.header.read().hot_slot_offset)
        };
        let file = self.file.read();
        let end = off + PAGE_SIZE as u64;
        if end > file.metadata()?.len() {
            file.set_len(end)?;
        }
        write_at(&file, &bytes, off)?;
        if !fast {
            file.sync_data()?;
        }
        Ok(())
    }

    /// Append record ke hot slot. Bila hot slot penuh, seal → page baru → append.
    /// Return `(data_page_id, slot)`.
    pub fn append_hot(&self, encoded: &[u8], fast: bool) -> KitmapResult<(PageId, u32)> {
        let page_id = self.ensure_hot_slot(fast)?;
        let slot = {
            let mut hot = self.hot_slot.write();
            let arr: &mut [u8; PAGE_SIZE as usize] = hot.as_mut_slice().try_into().map_err(
                |_| KitmapError::Serialize("hot slot buffer invalid size".into()),
            )?;
            SlotPage::append(arr, encoded)
        };

        if let Some(slot) = slot {
            self.flush_hot_slot(fast)?;
            return Ok((page_id, slot));
        }

        // Hot slot penuh → seal + alokasi page baru.
        self.seal_hot(fast)?;
        let new_page = self.new_hot_slot(fast)?;
        let slot = {
            let mut hot = self.hot_slot.write();
            let arr: &mut [u8; PAGE_SIZE as usize] = hot.as_mut_slice().try_into().map_err(
                |_| KitmapError::Serialize("hot slot buffer invalid size".into()),
            )?;
            SlotPage::append(arr, encoded)
                .ok_or_else(|| KitmapError::Serialize("record lebih besar dari satu page".into()))?
        };
        self.flush_hot_slot(fast)?;
        Ok((new_page, slot))
    }

    // ─── Cold Region (compressed blocks) ────────────────────────────────────

    /// Kompres + append blok cold di `cold_end`, update block_dir + cache + header.
    fn append_cold_block(&self, data_id: u64, raw: &[u8], fast: bool) -> KitmapResult<()> {
        let block = encode_cold_block(data_id, raw)?;
        self.recreate_if_missing()?;

        let off = *self.cold_end.read();
        {
            let file = self.file.read();
            let end = off + block.len() as u64;
            if end > file.metadata()?.len() {
                file.set_len(end)?;
            }
            write_at(&file, &block, off)?;
            if !fast {
                file.sync_data()?;
            }
        }

        let new_end = off + block.len() as u64;
        let idx = data_id as usize;
        {
            let mut bd = self.block_dir.write();
            if idx >= bd.len() {
                bd.resize_with(idx + 1, || None);
            }
            bd[idx] = Some(BlockLoc {
                offset: off,
                len: block.len() as u64,
            });
        }
        {
            let mut cache = self.cache.lock();
            cache.block_put(data_id, raw.to_vec());
        }

        *self.cold_end.write() = new_end;
        {
            let mut h = self.header.write();
            h.hot_slot_offset = new_end;
        }
        self.flush_header(fast)?;
        Ok(())
    }

    // ─── Allocate / Free (Index) Pages ──────────────────────────────────────

    /// Alokasi page index baru.
    pub fn allocate_page(&self) -> KitmapResult<PageId> {
        let mut h = self.header.write();
        let id = PageId(h.next_page_id);
        h.next_page_id += 1;

        {
            let mut cache = self.cache.lock();
            cache.index_put(id.0, vec![0u8; PAGE_SIZE as usize]);
        }

        Ok(id)
    }

    /// Tandai page index sebagai deleted (dimasukkan ke free-list).
    pub fn free_page(&self, page_id: PageId) {
        let mut h = self.header.write();
        let old_free = h.free_page_id;
        h.free_page_id = page_id;

        // Tulis pointer ke free-list di dalam page itu sendiri (8 byte pertama = next_free)
        let mut page_data = vec![0u8; PAGE_SIZE as usize];
        page_data[0..8].copy_from_slice(&old_free.0.to_le_bytes());
        {
            let mut cache = self.cache.lock();
            cache.index_put(page_id.0, page_data);
        }
    }

    // ─── Flush Header ──────────────────────────────────────────────────────

    /// Tulis header (128B pertama) secara in-place.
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

    // ─── Auto-Recreate ───────────────────────────────────────────────────────

    /// Auto-recreate file `.kitmap` saat file hilang di disk saat runtime.
    ///
    /// Hanya **file fisik** yang ditulis ulang dari state RAM (header + index
    /// cache + blok cold + hot slot). Data di RAM **tidak di-reset** — operasi
    /// selanjutnya tetap ringan. Nama file dan lokasi mengikuti path saat `open`.
    fn recreate_if_missing(&self) -> KitmapResult<()> {
        if self.path.exists() {
            return Ok(());
        }
        self.recreate_file()
    }

    /// Tulis ulang file `.kitmap` yang valid dengan mematerialisasi state RAM:
    /// header + seluruh page index (cache) + blok cold (cache) yang disusun
    /// ulang kontigu + hot slot. Handle file lama diganti handle baru.
    ///
    /// Catatan: di mode **bounded cache**, blok yang sudah ter-evict tidak bisa
    /// dimaterialisasi (file fisik sudah hilang) — blok tersebut dilewati.
    fn recreate_file(&self) -> KitmapResult<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let blocks: Vec<Vec<u8>> = {
            let bd = self.block_dir.read();
            let mut out = Vec::new();
            let mut cache = self.cache.lock();
            for (idx, loc) in bd.iter().enumerate() {
                if loc.is_none() {
                    continue;
                }
                // Cache menyimpan page mentah → encode ulang jadi blok
                // terkompres untuk ditulis ke file.
                if let Some(raw) = cache.block_get(&(idx as u64))
                    && let Ok(block) = encode_cold_block(idx as u64, raw)
                {
                    out.push(block);
                }
            }
            out
        };
        let total_cold: u64 = blocks.iter().map(|b| b.len() as u64).sum();

        let mut header = self.header.read().clone();
        header.hot_slot_offset = header.cold_start_offset + total_cold;
        let hot_off = header.hot_slot_offset;
        let cold_start = header.cold_start_offset;
        let header_bytes = header.to_bytes();
        let page_count = header.next_page_id as usize;

        let mut file_buf = vec![0u8; hot_off as usize + PAGE_SIZE as usize];
        file_buf[..HEADER_SIZE as usize].copy_from_slice(&header_bytes);

        // Index pages (hanya yang masih ada di cache; sisanya dibiarkan zero).
        {
            let mut cache = self.cache.lock();
            for idx in 0..page_count {
                if let Some(data) = cache.index_get(&(idx as u64)) {
                    let off = HEADER_SIZE as usize + idx * PAGE_SIZE as usize;
                    file_buf[off..off + PAGE_SIZE as usize].copy_from_slice(data);
                }
            }
        }

        // Cold blocks (kontigu, tanpa dead space)
        let mut off = cold_start as usize;
        for b in &blocks {
            file_buf[off..off + b.len()].copy_from_slice(b);
            off += b.len();
        }

        // Hot slot
        let hot = self.hot_slot.read().clone();
        let hot_buf = if hot.is_empty() { empty_slot_page() } else { hot };
        let hot_start = hot_off as usize;
        file_buf[hot_start..hot_start + PAGE_SIZE as usize].copy_from_slice(&hot_buf);

        velox::write(&self.path, &file_buf)?;

        let new_file = open_rw(&self.path)?;
        {
            let mut f = self.file.write();
            *f = new_file;
        }
        {
            let mut h = self.header.write();
            h.hot_slot_offset = hot_off;
        }
        *self.cold_end.write() = hot_off;
        Ok(())
    }

    // ─── Reload ──────────────────────────────────────────────────────────────

    /// Reload header dan rebuild state runtime (digunakan `compact` setelah
    /// file diganti file baru). Reopen handle file.
    pub fn reload(&self) -> KitmapResult<()> {
        let new_file = open_rw(&self.path)?;
        {
            let mut f = self.file.write();
            *f = new_file;
        }
        let h = Header::from_file(&self.path)?;
        {
            let mut hdr = self.header.write();
            *hdr = h.clone();
        }
        *self.cold_end.write() = h.cold_start_offset;
        self.load_state()?;
        Ok(())
    }

    /// Byte cache aktif `(index, block)` — dipakai test untuk memastikan budget.
    #[cfg(test)]
    fn cache_bytes(&self) -> (usize, usize) {
        let c = self.cache.lock();
        (c.index_bytes, c.block_bytes)
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Ambil exclusive lock pada sidecar `{path}.kitlock` (T-035).
///
/// Sidecar dibuat bila belum ada (0 byte), **tidak pernah dihapus** — lock
/// melekat pada sidecar, bukan file utama, sehingga tetap valid walau file
/// utama di-recreate. Gagal (lock dipegang proses lain) → [`KitmapError::AlreadyLocked`].
fn acquire_lock(path: &Path) -> KitmapResult<File> {
    use fs4::fs_std::FileExt;

    let lock_path = path.with_extension("kitlock");
    let lock_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;
    match lock_file.try_lock_exclusive() {
        Ok(true) => Ok(lock_file),
        Ok(false) => Err(KitmapError::AlreadyLocked),
        Err(_) => Err(KitmapError::AlreadyLocked),
    }
}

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
    use crate::format::SLACK_SIZE;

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
        // V3: file = header + slack reserve + hot slot. Index page ditulis
        // in-place di dalam slack — ukuran file tidak bergantung jumlah page.
        let len = std::fs::metadata(&path).unwrap().len();
        assert_eq!(len, HEADER_SIZE + SLACK_SIZE + PAGE_SIZE as u64);
        assert_eq!(storage.read_page(p1).unwrap(), vec![0x11; PAGE_SIZE as usize]);
        assert_eq!(storage.read_page(p2).unwrap(), vec![0x22; PAGE_SIZE as usize]);
    }

    #[test]
    fn hot_slot_append_seal_read_roundtrip() {
        // Append banyak record ke hot slot → page pertama penuh → seal + kompres
        // ke cold region → baca ulang page (decompress).
        let dir = tempdir().unwrap();
        let path = dir.path().join("hot_seal.kitmap");
        let storage = Storage::open(&path).unwrap();
        let recs: Vec<Vec<u8>> = (0..300).map(|i| format!("record-{i}").into_bytes()).collect();

        let mut first = None;
        let mut last = None;
        for rec in &recs {
            let (page_id, slot) = storage.append_hot(rec, false).unwrap();
            first.get_or_insert((page_id, slot));
            last = Some((page_id, slot));
        }
        let (first_page, first_slot) = first.unwrap();
        let (last_page, last_slot) = last.unwrap();

        assert!(first_page != last_page, "record banyak harus memicu seal");

        // Page pertama sudah di-seal → baca ulang via blok cold.
        let page = storage.read_data_page(first_page).unwrap();
        assert!(SlotPage::decode(&page).count() > first_slot as usize);
        let pos = SlotPage::slot_pos(&page, first_slot).unwrap();
        assert_eq!(&page[pos..pos + recs[0].len()], recs[0].as_slice());

        // Page terakhir masih hot slot.
        let page = storage.read_data_page(last_page).unwrap();
        let pos = SlotPage::slot_pos(&page, last_slot).unwrap();
        assert_eq!(&page[pos..pos + recs.last().unwrap().len()], recs.last().unwrap().as_slice());

        // Reopen → block_index di-rebuild dari scan cold region.
        drop(storage);
        let storage = Storage::open(&path).unwrap();
        let page = storage.read_data_page(first_page).unwrap();
        let pos = SlotPage::slot_pos(&page, first_slot).unwrap();
        assert_eq!(&page[pos..pos + recs[0].len()], recs[0].as_slice());
    }

    #[test]
    fn mark_deleted_on_cold_and_hot() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("markdel.kitmap");
        let storage = Storage::open(&path).unwrap();
        let rec0 = crate::format::DocRecord {
            id: 10,
            deleted: false,
            json_bytes: b"{\"k\":1}".to_vec(),
        }
        .encode();
        let rec1 = crate::format::DocRecord {
            id: 20,
            deleted: false,
            json_bytes: b"{\"k\":2}".to_vec(),
        }
        .encode();
        let (p0, s0) = storage.append_hot(&rec0, false).unwrap();
        let (p1, s1) = storage.append_hot(&rec1, false).unwrap();
        let off0 = crate::format::pack_offset(p0.0, s0);
        let off1 = crate::format::pack_offset(p1.0, s1);

        storage.mark_record_deleted(off0, false).unwrap(); // masih hot
        storage.mark_record_deleted(off1, false).unwrap(); // hot juga

        let page = storage.read_data_page(p0).unwrap();
        let pos = SlotPage::slot_pos(&page, s0).unwrap();
        assert_eq!(page[pos + 8], 1, "slot pertama harus tombstone");
        let page = storage.read_data_page(p1).unwrap();
        let pos = SlotPage::slot_pos(&page, s1).unwrap();
        assert_eq!(page[pos + 8], 1, "slot kedua harus tombstone");
    }

    #[test]
    fn write_recreates_deleted_file_from_ram() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("recreate.kitmap");
        let storage = Storage::open(&path).unwrap();
        let page_id = storage.allocate_page().unwrap();
        let data = vec![0xAB; PAGE_SIZE as usize];
        storage.write_page_fast(page_id, &data).unwrap();
        let (dp, dslot) = storage.append_hot(b"hello", false).unwrap();

        std::fs::remove_file(&path).unwrap();
        assert!(!path.exists());

        // Operasi tulis berikutnya harus auto-recreate file dari state RAM
        // (header + cache + blok cold + hot) tanpa reset, data tetap terbaca.
        storage.write_page_fast(page_id, &data).unwrap();
        assert!(path.exists(), "write harus membuat ulang file yang hilang");
        assert_eq!(storage.read_page(page_id).unwrap(), data);
        let page = storage.read_data_page(dp).unwrap();
        let pos = SlotPage::slot_pos(&page, dslot).unwrap();
        assert_eq!(&page[pos..pos + 5], b"hello");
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

    // ─── T-034: Bounded cache (LRU) ────────────────────────────────────────

    fn bounded_opts(limit: usize) -> StorageOptions {
        StorageOptions {
            cache_limit_bytes: Some(limit),
            lock: true,
        }
    }

    #[test]
    fn bounded_cache_evicts_index_pages_over_budget() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("evict_idx.kitmap");
        let budget = PAGE_SIZE as usize; // cukup 1 page index
        let storage = Storage::open_opt(&path, bounded_opts(budget)).unwrap();

        let mut pages = Vec::new();
        for _ in 0..5 {
            let p = storage.allocate_page().unwrap();
            storage
                .write_page_fast(p, &vec![0xAA; PAGE_SIZE as usize])
                .unwrap();
            pages.push(p);
        }

        let (index_bytes, _) = storage.cache_bytes();
        assert!(
            index_bytes <= budget,
            "cache index ({index_bytes} B) harus ≤ budget ({budget} B)"
        );

        // Semua page tetap terbaca — yang ter-evict dibaca ulang dari disk.
        for p in &pages {
            assert_eq!(storage.read_page(*p).unwrap(), vec![0xAA; PAGE_SIZE as usize]);
        }
    }

    #[test]
    fn bounded_cache_reads_evicted_cold_blocks_from_disk() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("evict_cold.kitmap");
        // Budget sangat kecil → hampir semua blok cold langsung ter-evict.
        let storage =
            Storage::open_opt(&path, bounded_opts(BLOCK_HEADER_SIZE as usize + 64)).unwrap();

        let recs: Vec<Vec<u8>> = (0..500).map(|i| format!("record-{i}").into_bytes()).collect();
        for rec in &recs {
            storage.append_hot(rec, false).unwrap();
        }

        // Baca semua page data (banyak yang sudah ter-evict → baca dari disk).
        let last = storage.header().read().next_data_page_id;
        let mut found = 0;
        for page in 1..last {
            if let Ok(data) = storage.read_data_page(PageId(page)) {
                found += SlotPage::decode(&data).count();
            }
        }
        assert!(found >= 500, "semua record harus tetap terbaca (ditemukan {found})");

        let (_, block_bytes) = storage.cache_bytes();
        assert!(
            block_bytes <= BLOCK_HEADER_SIZE as usize + 64,
            "cache blok ({block_bytes} B) harus tetap ≤ budget"
        );
    }

    #[test]
    fn bounded_cache_reopen_reads_from_disk() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("reopen_bounded.kitmap");
        let opts = bounded_opts(BLOCK_HEADER_SIZE as usize + 64);
        {
            let storage = Storage::open_opt(&path, opts).unwrap();
            for i in 0..500 {
                storage.append_hot(format!("record-{i}").into_bytes().as_slice(), false).unwrap();
            }
        }
        // Reopen mode bounded → payload tidak di-preload; dibaca dari disk.
        let storage = Storage::open_opt(&path, bounded_opts(BLOCK_HEADER_SIZE as usize + 64)).unwrap();
        let last = storage.header().read().next_data_page_id;
        let mut found = 0;
        for page in 1..last {
            if let Ok(data) = storage.read_data_page(PageId(page)) {
                found += SlotPage::decode(&data).count();
            }
        }
        assert!(found >= 500, "reopen bounded harus tetap bisa baca semua ({found})");
    }

    #[test]
    fn unlimited_cache_preloads_blocks_at_open() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("unlimited.kitmap");
        {
            let storage = Storage::open(&path).unwrap();
            for i in 0..600 {
                storage.append_hot(format!("rec-{i}").into_bytes().as_slice(), false).unwrap();
            }
        }
        let storage = Storage::open(&path).unwrap();
        // Mode default (tanpa batas): semua blok cold di-preload saat open.
        let (_, block_bytes) = storage.cache_bytes();
        assert!(block_bytes > 0, "mode tanpa batas harus preload blok cold");
    }

    // ─── T-035: Cross-process lock (.kitlock) ──────────────────────────────

    fn lock_disabled_opts() -> StorageOptions {
        StorageOptions {
            cache_limit_bytes: None,
            lock: false,
        }
    }

    #[test]
    fn lock_creates_sidecar_kitlock_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lock_sidecar.kitmap");
        let storage = Storage::open(&path).unwrap();
        assert!(
            path.with_extension("kitlock").exists(),
            "sidecar {}.kitlock harus dibuat",
            path.display()
        );
        drop(storage);
    }

    #[test]
    fn second_open_returns_already_locked() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("locked.kitmap");
        let _first = Storage::open(&path).unwrap();
        let err = match Storage::open(&path) { Err(e) => e, Ok(_) => panic!("open kedua harus gagal") };
        assert!(
            matches!(err, KitmapError::AlreadyLocked),
            "buka kedua harus gagal AlreadyLocked, dapat {err:?}"
        );
    }

    #[test]
    fn lock_released_after_drop() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("relock.kitmap");
        {
            let _first = Storage::open(&path).unwrap();
            assert!(Storage::open(&path).is_err());
        }
        // Setelah first di-drop (lock lepas) → bisa buka lagi.
        let _second = Storage::open(&path).unwrap();
    }

    #[test]
    fn lock_disabled_allows_two_opens() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nolock.kitmap");
        let a = Storage::open_opt(&path, lock_disabled_opts()).unwrap();
        let b = Storage::open_opt(&path, lock_disabled_opts()).unwrap();
        assert_eq!(a.doc_count(), 0);
        assert_eq!(b.doc_count(), 0);
        drop(a);
        drop(b);
        // Dengan lock=false, sidecar tidak dibuat.
        assert!(!path.with_extension("kitlock").exists());
    }

    #[test]
    fn recreate_keeps_lock_held() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("recreate_lock.kitmap");
        let storage = Storage::open(&path).unwrap();
        let page_id = storage.allocate_page().unwrap();
        storage
            .write_page_fast(page_id, &vec![0xAB; PAGE_SIZE as usize])
            .unwrap();

        std::fs::remove_file(&path).unwrap();
        storage.write_page_fast(page_id, &vec![0xCD; PAGE_SIZE as usize]).unwrap();
        assert!(path.exists(), "file harus di-recreate");

        // Lock sidecar tetap dipegang walau file utama ditulis ulang.
        let err = match Storage::open(&path) { Err(e) => e, Ok(_) => panic!("open kedua harus gagal") };
        assert!(matches!(err, KitmapError::AlreadyLocked));
    }

    #[test]
    fn reload_keeps_lock_held() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("reload_lock.kitmap");
        let storage = Storage::open(&path).unwrap();
        storage.reload().unwrap();

        let err = match Storage::open(&path) { Err(e) => e, Ok(_) => panic!("open kedua harus gagal") };
        assert!(matches!(err, KitmapError::AlreadyLocked));
    }
}
