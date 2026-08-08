//! Binary format untuk .kitmap file.
//!
//! Layout:
//! ```text
//! [Header 64B]  magic "KMAP", version, page_size, doc_count, root_page_id, free_page_id
//! [B+Tree]      index pages: primary key → (page_id, offset, len)
//! [Data Pages]  JSON docs + metadata (deleted flag, version, checksum)
//! [Free List]   reclaimed pages
//! [Footer 32B]  checksum, page_count
//! ```

use std::path::Path;

use crate::error::{KitmapError, KitmapResult};

// ─── Constants ────────────────────────────────────────────────────────────────

pub const MAGIC: &[u8; 4] = b"KMAP";
pub const VERSION: u32 = 2;
pub const PAGE_SIZE: u32 = 4096;
pub const HEADER_SIZE: u64 = 64;
pub const FOOTER_SIZE: u64 = 32;

// ─── Data offset (packing) ────────────────────────────────────────────────────
//
// V2: beberapa record dikemas dalam satu page (slot-page). data_offset di
// B+Tree menyimpan `(page_id << SLOT_SHIFT) | slot_index` dalam u32.
// SLOT_SHIFT = 14 → maks 2^18 = 262.144 page (~1 GB file) dan 16.384 slot/page.

pub const SLOT_SHIFT: u32 = 14;
pub const SLOT_MASK: u32 = (1 << SLOT_SHIFT) - 1; // 0x3FFF
pub const MAX_SLOTS: usize = SLOT_MASK as usize + 1;

/// Pack `(page_id, slot_index)` → u32 data offset.
#[inline]
pub fn pack_offset(page_id: u64, slot: u32) -> u32 {
    ((page_id << SLOT_SHIFT) | (slot as u64)) as u32
}

/// Unpack data offset u32 → `(page_id, slot_index)`.
#[inline]
pub fn unpack_offset(offset: u32) -> (u64, u32) {
    ((offset as u64) >> SLOT_SHIFT, offset & SLOT_MASK)
}

// ─── Page ID ──────────────────────────────────────────────────────────────────

/// ID unik halaman di file (bukan offset, tapi indeks page ke-N).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageId(pub u64);

impl PageId {
    /// Offset byte dalam file.
    pub fn offset(self) -> u64 {
        HEADER_SIZE + self.0 * PAGE_SIZE as u64
    }
}

/// ID 0 = header, IDs berikutnya = data pages.
pub const ROOT_PAGE: PageId = PageId(0);

// ─── Header ───────────────────────────────────────────────────────────────────

/// Metadata file `.kitmap` — 64 byte di awal file.
#[derive(Debug, Clone)]
pub struct Header {
    /// Versi format (harus == `VERSION`).
    pub version: u32,
    /// Ukuran page dalam byte (harus == `PAGE_SIZE`).
    pub page_size: u32,
    /// Jumlah document aktif.
    pub doc_count: u64,
    /// Page akar B+Tree.
    pub root_page_id: PageId,
    /// Kepala free-list (u64::MAX = kosong).
    pub free_page_id: PageId,
    /// Page berikutnya yang akan dialokasi.
    pub next_page_id: u64,
    /// Sidik jari skema (`type_name::<T>()` saat dibuka via `open_with_schema`).
    /// `0` = tanpa skema / file legacy.
    pub schema_fingerprint: u64,
    /// Page data aktif (V2) — tempat append record baru. `0` = belum ada.
    pub active_page: PageId,
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl Header {
    /// Header kosong untuk file baru (versi/size default, tanpa doc).
    pub fn new() -> Self {
        Self {
            version: VERSION,
            page_size: PAGE_SIZE,
            doc_count: 0,
            root_page_id: ROOT_PAGE,
            free_page_id: PageId(u64::MAX), // null
            next_page_id: 1, // page 0 = root (empty leaf) sudah dialokasikan
            schema_fingerprint: 0,
            active_page: PageId(0), // page data dialokasi saat insert pertama
        }
    }

    /// Header kosong dengan sidik jari skema — dipakai `Storage::create` /
    /// `Kitmap::create_with_schema` untuk menyiapkan file yang sudah siap
    /// dibuka ulang via `open_with_schema<T>` (fast path tanpa scan).
    pub fn new_with_fingerprint(schema_fingerprint: u64) -> Self {
        let mut h = Self::new();
        h.schema_fingerprint = schema_fingerprint;
        h
    }

    /// Serialize ke bytes (64 byte).
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut buf = [0u8; 64];
        buf[0..4].copy_from_slice(MAGIC);
        buf[4..8].copy_from_slice(&self.version.to_le_bytes());
        buf[8..12].copy_from_slice(&self.page_size.to_le_bytes());
        buf[12..20].copy_from_slice(&self.doc_count.to_le_bytes());
        buf[20..28].copy_from_slice(&self.root_page_id.0.to_le_bytes());
        buf[28..36].copy_from_slice(&self.free_page_id.0.to_le_bytes());
        buf[36..44].copy_from_slice(&self.next_page_id.to_le_bytes());
        buf[44..52].copy_from_slice(&self.schema_fingerprint.to_le_bytes());
        buf[52..60].copy_from_slice(&self.active_page.0.to_le_bytes());
        buf
    }

    /// Deserialize dari file (64 byte pertama).
    pub fn from_file(path: impl AsRef<Path>) -> KitmapResult<Self> {
        let data = velox::read(path)?;
        if data.len() < 64 {
            return Err(KitmapError::InvalidFormat("file too small for header".into()));
        }
        Self::from_bytes(&data[..64])
    }

    /// Deserialize dari 64 byte pertama (validasi magic + versi).
    pub fn from_bytes(buf: &[u8]) -> KitmapResult<Self> {
        if buf.len() < 64 {
            return Err(KitmapError::InvalidFormat("header too small".into()));
        }
        let magic = &buf[0..4];
        if magic != MAGIC {
            return Err(KitmapError::InvalidFormat(format!(
                "invalid magic: expected {:?}, got {:?}",
                MAGIC, magic
            )));
        }
        let version = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        let page_size = u32::from_le_bytes(buf[8..12].try_into().unwrap());
        let doc_count = u64::from_le_bytes(buf[12..20].try_into().unwrap());
        let root_page_id = PageId(u64::from_le_bytes(buf[20..28].try_into().unwrap()));
        let free_page_id = PageId(u64::from_le_bytes(buf[28..36].try_into().unwrap()));
        let next_page_id = u64::from_le_bytes(buf[36..44].try_into().unwrap());
        let schema_fingerprint = if buf.len() >= 52 {
            u64::from_le_bytes(buf[44..52].try_into().unwrap())
        } else {
            0
        };
        let active_page = if buf.len() >= 60 {
            PageId(u64::from_le_bytes(buf[52..60].try_into().unwrap()))
        } else {
            PageId(0)
        };

        if version != VERSION {
            return Err(KitmapError::InvalidFormat(format!(
                "unsupported version: {version} (expect {VERSION})"
            )));
        }
        Ok(Self {
            version,
            page_size,
            doc_count,
            root_page_id,
            free_page_id,
            next_page_id,
            schema_fingerprint,
            active_page,
        })
    }
}

// ─── Slot Page (V2 — multi-record per page) ───────────────────────────────────
//
// Layout page data (V2), semua field little-endian:
// ```text
// [0..4]  low  : u32 — posisi slot table berikutnya (mulai 8, naik 4 per slot)
// [4..8]  high : u32 — posisi record region (mulai PAGE_SIZE, turun per record)
// [8 + 4i]       slot_i : u32 — offset record ke-i dari awal page
// [high..PAGE_SIZE]  — record (DocRecord::encode), diisi dari bawah ke atas
// ```
// Record baru = append: `high -= len`, slot mencatat posisi. Slot index stabil
// terhadap tombstones (delete hanya men-set flags record, slot tidak diubah).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotPage {
    /// Posisi slot table berikutnya (8 + 4*count).
    pub low: u32,
    /// Awal region record (menurun ke bawah saat append).
    pub high: u32,
}

impl SlotPage {
    /// Slot page kosong (page data baru).
    pub fn empty() -> Self {
        Self {
            low: 8,
            high: PAGE_SIZE,
        }
    }

    /// Baca metadata slot page dari buffer page.
    pub fn decode(buf: &[u8]) -> Self {
        if buf.len() < 8 {
            return Self::empty();
        }
        let low = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let high = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        let low = low.clamp(8, PAGE_SIZE);
        let high = high.clamp(8, PAGE_SIZE);
        Self { low, high }
    }

    /// Jumlah slot (record) terdaftar.
    pub fn count(&self) -> usize {
        ((self.low - 8) / 4) as usize
    }

    /// Tulis metadata slot page ke buffer page.
    pub fn encode(self, buf: &mut [u8; PAGE_SIZE as usize]) {
        buf[0..4].copy_from_slice(&self.low.to_le_bytes());
        buf[4..8].copy_from_slice(&self.high.to_le_bytes());
    }

    /// Ambil posisi (offset) record ke-`slot` dalam buffer page, atau `None`.
    pub fn slot_pos(buf: &[u8], slot: u32) -> Option<usize> {
        let low = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let off = 8 + slot as usize * 4;
        if off + 4 <= low as usize {
            Some(u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()) as usize)
        } else {
            None
        }
    }

    /// Tulis record baru (append). Slot index dikembalikan, atau `None` bila page penuh.
    ///
    /// Invariant: slot table (low) harus selalu berada di bawah record region (high).
    pub fn append(buf: &mut [u8; PAGE_SIZE as usize], encoded: &[u8]) -> Option<u32> {
        let mut low = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let mut high = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        if low == 0 && high == 0 {
            // Page baru (belum pernah di-write) → treat sebagai slot page kosong.
            low = 8;
            high = PAGE_SIZE;
        }
        let need = 4 + encoded.len();
        if low + need as u32 > high {
            return None; // page penuh
        }
        let slot = (low - 8) / 4;
        let pos = high as usize - encoded.len();
        buf[pos..pos + encoded.len()].copy_from_slice(encoded);
        let slot_off = 8 + slot as usize * 4;
        buf[slot_off..slot_off + 4].copy_from_slice(&(pos as u32).to_le_bytes());
        buf[0..4].copy_from_slice(&(low + 4).to_le_bytes());
        buf[4..8].copy_from_slice(&(high - encoded.len() as u32).to_le_bytes());
        Some(slot)
    }

    /// Tandai record pada slot sebagai deleted (tombstone, in-place).
    pub fn mark_deleted(buf: &mut [u8], slot: u32) -> bool {
        let Some(pos) = Self::slot_pos(buf, slot) else {
            return false;
        };
        if pos + 8 >= buf.len() {
            return false;
        }
        let flags_off = pos + 8;
        if buf[flags_off] & 1 == 0 {
            buf[flags_off] |= 1;
            true
        } else {
            false
        }
    }
}

// ─── Document Record (on-disk) ────────────────────────────────────────────────

/// Satu document dalam format biner:
/// ```text
/// [id: u64] [flags: u8] [json_len: u32] [json_bytes: Vec<u8>] [checksum: u32]
/// ```
/// flags: bit 0 = deleted
#[derive(Debug, Clone)]
pub struct DocRecord {
    /// Primary key.
    pub id: u64,
    /// True jika doc ditandai terhapus (soft delete).
    pub deleted: bool,
    /// Bytes JSON dari document.
    pub json_bytes: Vec<u8>,
}

impl DocRecord {
    /// Encode ke biner.
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(4 + 1 + 4 + self.json_bytes.len() + 4);
        buf.extend_from_slice(&self.id.to_le_bytes());
        buf.push(if self.deleted { 1 } else { 0 });
        buf.extend_from_slice(&(self.json_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(&self.json_bytes);
        let checksum = crc32fast::hash(&self.json_bytes);
        buf.extend_from_slice(&checksum.to_le_bytes());
        buf
    }

    /// Decode dari biner.
    pub fn decode(buf: &[u8]) -> KitmapResult<(Self, usize)> {
        if buf.len() < 9 {
            return Err(KitmapError::Serialize("doc record too small".into()));
        }
        let id = u64::from_le_bytes(buf[0..8].try_into().unwrap());
        let flags = buf[8];
        let deleted = flags & 1 != 0;
        let json_len = u32::from_le_bytes(buf[9..13].try_into().unwrap()) as usize;
        if buf.len() < 13 + json_len + 4 {
            return Err(KitmapError::Serialize("doc record truncated".into()));
        }
        let json_bytes = buf[13..13 + json_len].to_vec();
        let stored_checksum = u32::from_le_bytes(
            buf[13 + json_len..13 + json_len + 4]
                .try_into()
                .unwrap(),
        );
        let actual_checksum = crc32fast::hash(&json_bytes);
        if stored_checksum != actual_checksum {
            return Err(KitmapError::Serialize(format!(
                "checksum mismatch for doc id={id}"
            )));
        }
        let total = 4 + 1 + 4 + json_len + 4;
        Ok((Self { id, deleted, json_bytes }, total))
    }

    /// Total byte yang dibutuhkan record ini.
    pub fn encoded_size(&self) -> usize {
        4 + 1 + 4 + self.json_bytes.len() + 4 // id + flags + len + json + checksum
    }
}

// ─── Footer ───────────────────────────────────────────────────────────────────

/// Footer file `.kitmap` — 32 byte di akhir file.
#[derive(Debug, Clone)]
pub struct Footer {
    /// Jumlah page dalam file.
    pub page_count: u64,
    /// Checksum file.
    pub checksum: u32,
}

impl Footer {
    pub fn to_bytes(&self) -> [u8; 32] {
        let mut buf = [0u8; 32];
        buf[0..8].copy_from_slice(&self.page_count.to_le_bytes());
        buf[8..12].copy_from_slice(&self.checksum.to_le_bytes());
        buf
    }

    pub fn from_bytes(buf: &[u8]) -> KitmapResult<Self> {
        if buf.len() < 32 {
            return Err(KitmapError::InvalidFormat("footer too small".into()));
        }
        Ok(Self {
            page_count: u64::from_le_bytes(buf[0..8].try_into().unwrap()),
            checksum: u32::from_le_bytes(buf[8..12].try_into().unwrap()),
        })
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_roundtrip() {
        let h = Header::new();
        let bytes = h.to_bytes();
        let h2 = Header::from_bytes(&bytes).unwrap();
        assert_eq!(h2.version, VERSION);
        assert_eq!(h2.page_size, 4096);
        assert_eq!(h2.doc_count, 0);
        assert_eq!(h2.root_page_id, ROOT_PAGE);
        assert_eq!(h2.schema_fingerprint, 0);
        assert_eq!(h2.active_page, PageId(0));
    }

    #[test]
    fn header_schema_fingerprint_roundtrip() {
        let mut h = Header::new();
        h.schema_fingerprint = 0xDEADBEEF;
        h.active_page = PageId(7);
        let bytes = h.to_bytes();
        let h2 = Header::from_bytes(&bytes).unwrap();
        assert_eq!(h2.schema_fingerprint, 0xDEADBEEF);
        assert_eq!(h2.active_page, PageId(7));
    }

    #[test]
    fn header_legacy_zero_fingerprint() {
        // File legacy (dibuat sebelum fitur skema): byte 44..52 = 0 → fingerprint 0,
        // dan tanpa byte active_page (52..60) → active_page = 0.
        let mut buf = [0u8; 64];
        buf[0..4].copy_from_slice(MAGIC);
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        buf[8..12].copy_from_slice(&4096u32.to_le_bytes());
        buf[20..28].copy_from_slice(&1u64.to_le_bytes()); // root_page_id
        buf[36..44].copy_from_slice(&1u64.to_le_bytes()); // next_page_id
        let h = Header::from_bytes(&buf).unwrap();
        assert_eq!(h.schema_fingerprint, 0);
        assert_eq!(h.active_page, PageId(0));
    }

    #[test]
    fn header_rejects_bad_magic() {
        let mut buf = [0u8; 64];
        buf[0..4].copy_from_slice(b"NOPE");
        assert!(Header::from_bytes(&buf).is_err());
    }

    #[test]
    fn doc_record_roundtrip() {
        let doc = DocRecord {
            id: 42,
            deleted: false,
            json_bytes: br#"{"name":"ali"}"#.to_vec(),
        };
        let encoded = doc.encode();
        let (decoded, _) = DocRecord::decode(&encoded).unwrap();
        assert_eq!(decoded.id, 42);
        assert!(!decoded.deleted);
        assert_eq!(decoded.json_bytes, br#"{"name":"ali"}"#);
    }

    #[test]
    fn doc_record_deleted_flag() {
        let doc = DocRecord {
            id: 1,
            deleted: true,
            json_bytes: b"{}".to_vec(),
        };
        let encoded = doc.encode();
        let (decoded, _) = DocRecord::decode(&encoded).unwrap();
        assert!(decoded.deleted);
    }

    #[test]
    fn doc_record_checksum_mismatch() {
        let mut buf = DocRecord {
            id: 1,
            deleted: false,
            json_bytes: b"hello".to_vec(),
        }
        .encode();
        // Corrupt json bytes
        buf[13] ^= 0xFF;
        assert!(DocRecord::decode(&buf).is_err());
    }

    #[test]
    fn footer_roundtrip() {
        let f = Footer {
            page_count: 100,
            checksum: 0xDEADBEEF,
        };
        let bytes = f.to_bytes();
        let f2 = Footer::from_bytes(&bytes).unwrap();
        assert_eq!(f2.page_count, 100);
        assert_eq!(f2.checksum, 0xDEADBEEF);
    }

    #[test]
    fn offset_pack_roundtrip() {
        for (page, slot) in [(0u64, 0u32), (1, 3), (100, 16383), (262143, 0)] {
            let off = pack_offset(page, slot);
            let (p, s) = unpack_offset(off);
            assert_eq!(p, page);
            assert_eq!(s, slot);
        }
    }

    #[test]
    fn slot_page_append_and_decode() {
        let mut buf = [0u8; PAGE_SIZE as usize];
        SlotPage::empty().encode(&mut buf);
        let rec1 = b"record-one".to_vec();
        let rec2 = b"record-two".to_vec();
        let s1 = SlotPage::append(&mut buf, &rec1).unwrap();
        let s2 = SlotPage::append(&mut buf, &rec2).unwrap();
        assert_eq!(s1, 0);
        assert_eq!(s2, 1);
        assert_eq!(SlotPage::decode(&buf).count(), 2);
        let p0 = SlotPage::slot_pos(&buf, 0).unwrap();
        assert_eq!(&buf[p0..p0 + rec1.len()], rec1.as_slice());
        let p1 = SlotPage::slot_pos(&buf, 1).unwrap();
        assert_eq!(&buf[p1..p1 + rec2.len()], rec2.as_slice());
    }

    #[test]
    fn slot_page_marks_deleted() {
        let mut buf = [0u8; PAGE_SIZE as usize];
        SlotPage::empty().encode(&mut buf);
        let record = DocRecord {
            id: 1,
            deleted: false,
            json_bytes: b"{}".to_vec(),
        };
        SlotPage::append(&mut buf, &record.encode()).unwrap();
        let pos = SlotPage::slot_pos(&buf, 0).unwrap();
        assert_eq!(buf[pos + 8], 0);
        assert!(SlotPage::mark_deleted(&mut buf, 0));
        assert_eq!(buf[pos + 8], 1);
        // Mark kedua = no-op (sudah deleted).
        assert!(!SlotPage::mark_deleted(&mut buf, 0));
    }

    #[test]
    fn slot_page_append_zero_page_treated_as_empty() {
        // Page baru (allocate_page) berisi nol — append harus memperlakukannya
        // sebagai slot page kosong, bukan gagal.
        let mut buf = [0u8; PAGE_SIZE as usize];
        let slot = SlotPage::append(&mut buf, b"abc").unwrap();
        assert_eq!(slot, 0);
        assert_eq!(SlotPage::decode(&buf).count(), 1);
        let pos = SlotPage::slot_pos(&buf, 0).unwrap();
        assert_eq!(&buf[pos..pos + 3], b"abc");
    }

    #[test]
    fn slot_page_rejects_overflow() {
        let mut buf = [0u8; PAGE_SIZE as usize];
        SlotPage::empty().encode(&mut buf);
        // Record sebesar page → pasti penuh.
        let big = vec![0u8; PAGE_SIZE as usize];
        assert!(SlotPage::append(&mut buf, &big).is_none());
    }
}
