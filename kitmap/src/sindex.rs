//! Secondary index — ordered B+Tree persisten (key `Vec<u8>` sortable).
//!
//! Dipakai agar query pada field non-primary (mis. `name`, `unix_id`) tidak
//! full-scan. Struktur:
//!
//! - **Catalog** (page type `2`) — daftar `(field → root B+Tree)` untuk index
//!   sekunder. Root catalog disimpan di header `secondary_root` (byte 84..92).
//!   Entry: `[field_len:u16][field utf8][root_page:u64]`; chain via 8 byte
//!   terakhir page (`next_catalog`, `u64::MAX` = tidak ada).
//! - **B+Tree sekunder** — key `Vec<u8>` hasil `encode_key` (urutan byte =
//!   urutan nilai), leaf menyimpan `(key, data_offset:u32)` dengan **duplicate
//!   key** diizinkan (banyak doc bisa punya nilai field yang sama).
//!   - Internal node (type `4`): `[type][count][key_0..][children]`
//!     (children di-encode dari ujung page ke belakang).
//!   - Leaf node (type `3`): `[type][count][(key_len:u16,key,offset:u32)...]`
//!     + `next_leaf` di 8 byte terakhir.
//!
//! Invariant split (seperti B+Tree klasik): separator dipromosikan ke parent,
//! separator = key terkecil node baru. Karena duplicate key bisa menyeberang
//! batas antar child, `range` melakukan **overlap scan** di kedua child yang
//! berbagi separator dan dedup offset via `HashSet`.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::error::{KitmapError, KitmapResult};
use crate::format::{PageId, PAGE_SIZE};
use crate::storage::Storage;

// ─── Konstanta ────────────────────────────────────────────────────────────────

/// Page type: catalog index sekunder.
pub(crate) const NODE_CATALOG: u8 = 2;
/// Page type: leaf B+Tree sekunder.
pub(crate) const NODE_S_LEAF: u8 = 3;
/// Page type: internal B+Tree sekunder.
pub(crate) const NODE_S_INTERNAL: u8 = 4;

/// Kind byte di depan encoded key — menentukan urutan antar tipe.
const KEY_NULL: u8 = 0;
const KEY_BOOL: u8 = 1;
const KEY_NUM: u8 = 2;
const KEY_STR: u8 = 3;

/// `u64::MAX` = pointer null (chain/next leaf).
const NULL_PAGE: u64 = u64::MAX;

/// Panjang key maksimal yang di-index (lebih besar → dilewati). Menjamin satu
/// entry selalu muat di dalam satu page.
const MAX_KEY_LEN: usize = 2000;

/// Ambang byte untuk split node (leaf & internal). Di bawah kapasitas page
/// sehingga node pasca-split selalu bisa di-encode.
const SPLIT_BYTES: usize = 3800;

// ─── Key encoding (sortable) ──────────────────────────────────────────────────

/// Encode `serde_json::Value` → key `Vec<u8>` yang **sortable by byte order**.
/// `None` = tipe yang tidak di-index (array/object).
pub(crate) fn encode_key(value: &Value) -> Option<Vec<u8>> {
    match value {
        Value::Null => Some(vec![KEY_NULL]),
        Value::Bool(b) => Some(vec![KEY_BOOL, *b as u8]),
        Value::Number(n) => {
            let mut out = Vec::with_capacity(9);
            out.push(KEY_NUM);
            let f = n.as_f64().unwrap_or(0.0);
            out.extend_from_slice(&sortable_f64(f));
            Some(out)
        }
        Value::String(s) => {
            let mut out = Vec::with_capacity(1 + s.len());
            out.push(KEY_STR);
            out.extend_from_slice(s.as_bytes());
            Some(out)
        }
        Value::Array(_) | Value::Object(_) => None,
    }
}

/// Encode f64 IEEE-754 menjadi 8 byte dengan urutan byte == urutan numerik.
fn sortable_f64(f: f64) -> [u8; 8] {
    let bits = f.to_bits();
    let sorted = if bits & (1u64 << 63) != 0 {
        !bits
    } else {
        bits | (1u64 << 63)
    };
    sorted.to_be_bytes()
}

// ─── Node ─────────────────────────────────────────────────────────────────────

/// Node B+Tree sekunder (variabel-length key).
#[derive(Debug, Clone)]
enum SNode {
    Internal {
        seps: Vec<Vec<u8>>,
        children: Vec<PageId>,
    },
    Leaf {
        entries: Vec<(Vec<u8>, u32)>,
        next: Option<PageId>,
    },
}

/// `(k1, o1) < (k2, o2)` — urutan leaf entry: key lalu offset.
fn entry_lt(k: &[u8], o: u32, key: &[u8], off: u32) -> bool {
    match k.cmp(key) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => o < off,
    }
}

/// Byte yang dipakai node (untuk penentuan split).
fn node_bytes(node: &SNode) -> usize {
    match node {
        SNode::Internal { seps, children } => {
            5 + seps.iter().map(|k| 2 + k.len()).sum::<usize>() + 8 * (children.len())
        }
        SNode::Leaf { entries, .. } => {
            5 + entries.iter().map(|(k, _)| 2 + k.len() + 4).sum::<usize>() + 8
        }
    }
}

fn encode_node(node: &SNode) -> KitmapResult<Vec<u8>> {
    let mut buf = vec![0u8; PAGE_SIZE as usize];
    match node {
        SNode::Internal { seps, children } => {
            buf[0] = NODE_S_INTERNAL;
            buf[1..5].copy_from_slice(&(seps.len() as u32).to_le_bytes());
            let child_start = PAGE_SIZE as usize - 8 * (seps.len() + 1);
            let mut off = 5usize;
            for s in seps {
                if off + 2 + s.len() > child_start {
                    return Err(KitmapError::Serialize("sindex internal overflow".into()));
                }
                buf[off..off + 2].copy_from_slice(&(s.len() as u16).to_le_bytes());
                buf[off + 2..off + 2 + s.len()].copy_from_slice(s);
                off += 2 + s.len();
            }
            for (i, c) in children.iter().enumerate() {
                let o = child_start + i * 8;
                buf[o..o + 8].copy_from_slice(&c.0.to_le_bytes());
            }
        }
        SNode::Leaf { entries, next } => {
            buf[0] = NODE_S_LEAF;
            buf[1..5].copy_from_slice(&(entries.len() as u32).to_le_bytes());
            let mut off = 5usize;
            let end = PAGE_SIZE as usize - 8;
            for (k, d) in entries {
                if off + 2 + k.len() + 4 > end {
                    return Err(KitmapError::Serialize("sindex leaf overflow".into()));
                }
                buf[off..off + 2].copy_from_slice(&(k.len() as u16).to_le_bytes());
                buf[off + 2..off + 2 + k.len()].copy_from_slice(k);
                buf[off + 2 + k.len()..off + 2 + k.len() + 4].copy_from_slice(&d.to_le_bytes());
                off += 2 + k.len() + 4;
            }
            let nl = next.map(|p| p.0).unwrap_or(NULL_PAGE);
            buf[end..end + 8].copy_from_slice(&nl.to_le_bytes());
        }
    }
    Ok(buf)
}

fn decode_node(buf: &[u8]) -> KitmapResult<SNode> {
    let node_type = buf[0];
    let count = u32::from_le_bytes(buf[1..5].try_into().unwrap()) as usize;
    if node_type == 0 {
        // Page kosong (belum pernah di-write) = leaf kosong. Sama seperti
        // `SlotPage::append` memperlakukan zero-page sebagai slot page kosong —
        // dipakai untuk root index yang baru dialokasi.
        return Ok(SNode::Leaf {
            entries: Vec::new(),
            next: None,
        });
    }
    match node_type {
        NODE_S_LEAF => {
            let mut entries = Vec::with_capacity(count);
            let mut off = 5usize;
            let end = PAGE_SIZE as usize - 8;
            for _ in 0..count {
                let kl = u16::from_le_bytes(buf[off..off + 2].try_into().unwrap()) as usize;
                off += 2;
                let k = buf[off..off + kl].to_vec();
                off += kl;
                let d = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap());
                off += 4;
                entries.push((k, d));
            }
            let nl = u64::from_le_bytes(buf[end..end + 8].try_into().unwrap());
            let next = (nl != NULL_PAGE).then_some(PageId(nl));
            Ok(SNode::Leaf { entries, next })
        }
        NODE_S_INTERNAL => {
            let mut seps = Vec::with_capacity(count);
            let mut off = 5usize;
            let child_start = PAGE_SIZE as usize - 8 * (count + 1);
            for _ in 0..count {
                let kl = u16::from_le_bytes(buf[off..off + 2].try_into().unwrap()) as usize;
                off += 2;
                seps.push(buf[off..off + kl].to_vec());
                off += kl;
            }
            let mut children = Vec::with_capacity(count + 1);
            for i in 0..=count {
                let o = child_start + i * 8;
                children.push(PageId(u64::from_le_bytes(buf[o..o + 8].try_into().unwrap())));
            }
            Ok(SNode::Internal { seps, children })
        }
        _ => Err(KitmapError::InvalidFormat(format!(
            "unknown sindex node type: {node_type}"
        ))),
    }
}

// ─── SIndex tree ─────────────────────────────────────────────────────────────

/// B+Tree sekunder on-disk. `root` = page akar.
pub(crate) struct SIndex {
    root: PageId,
}

/// Batas scan `[lo, hi)` (inklusif/eksklusif per `lo_inc`/`hi_inc`).
struct ScanBounds {
    lo: Option<Vec<u8>>,
    hi: Option<Vec<u8>>,
    lo_inc: bool,
    hi_inc: bool,
}

impl SIndex {
    pub(crate) fn new(root: PageId) -> Self {
        Self { root }
    }

    /// Page akar saat ini (berubah saat root split).
    pub(crate) fn root(&self) -> PageId {
        self.root
    }

    fn read_node(&self, storage: &Storage, page: PageId) -> KitmapResult<SNode> {
        let data = storage.read_page(page)?;
        decode_node(&data)
    }

    fn write_node(&self, storage: &Storage, page: PageId, node: &SNode) -> KitmapResult<()> {
        let data = encode_node(node)?;
        storage.write_page_buffered(page, &data)
    }

    // ─── Insert ────────────────────────────────────────────────────────────

    /// Insert `(key, data_offset)`. Duplicate key diizinkan.
    pub(crate) fn insert(
        &mut self,
        storage: &Storage,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<()> {
        if key.len() > MAX_KEY_LEN {
            return Ok(()); // key terlalu besar → tidak di-index (dokumentasi).
        }
        let root = self.read_node(storage, self.root)?;
        match root {
            SNode::Internal { .. } => {
                if let Some((new_page, sep)) =
                    self.insert_internal(storage, self.root, key, data_offset)?
                {
                    self.split_root(storage, new_page, &sep)?;
                }
            }
            SNode::Leaf { .. } => {
                if let Some(new_page) = self.insert_leaf(storage, self.root, key, data_offset)? {
                    let sep = self.leaf_min_key(storage, new_page)?;
                    self.split_root(storage, new_page, &sep)?;
                }
            }
        }
        Ok(())
    }

    fn split_root(&mut self, storage: &Storage, new_page: PageId, sep: &[u8]) -> KitmapResult<()> {
        let old_root = self.root;
        let new_root_page = storage.allocate_page()?;
        let new_root_node = SNode::Internal {
            seps: vec![sep.to_vec()],
            children: vec![old_root, new_page],
        };
        self.write_node(storage, new_root_page, &new_root_node)?;
        self.root = new_root_page;
        Ok(())
    }

    fn insert_leaf(
        &self,
        storage: &Storage,
        page: PageId,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<Option<PageId>> {
        let mut node = self.read_node(storage, page)?;
        match node {
            SNode::Leaf {
                ref mut entries,
                ref mut next,
            } => {
                let pos = entries.partition_point(|(k, o)| entry_lt(k, *o, key, data_offset));
                entries.insert(pos, (key.to_vec(), data_offset));

                let bytes =
                    5 + entries.iter().map(|(k, _)| 2 + k.len() + 4).sum::<usize>() + 8;
                if bytes > SPLIT_BYTES {
                    // Split leaf — separuh kanan ke node baru, sambung chain.
                    let mid = entries.len() / 2;
                    let new_page = storage.allocate_page()?;
                    let new_entries = entries.split_off(mid);
                    let old_next = *next;
                    *next = Some(new_page);
                    let new_node = SNode::Leaf {
                        entries: new_entries,
                        next: old_next,
                    };
                    self.write_node(storage, new_page, &new_node)?;
                    self.write_node(storage, page, &node)?;
                    Ok(Some(new_page))
                } else {
                    self.write_node(storage, page, &node)?;
                    Ok(None)
                }
            }
            _ => Err(KitmapError::InvalidFormat("expected sindex leaf".into())),
        }
    }

    fn insert_internal(
        &self,
        storage: &Storage,
        page: PageId,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<Option<(PageId, Vec<u8>)>> {
        let mut node = self.read_node(storage, page)?;
        match node {
            SNode::Internal {
                ref mut seps,
                ref mut children,
            } => {
                // children[idx] berisi key >= seps[idx-1] (idx>0).
                let idx = seps.partition_point(|s| s.as_slice() <= key);
                let child_page = children[idx];
                let new_child = self.insert_to_node(storage, child_page, key, data_offset)?;

                if let Some((new_page, sep)) = new_child {
                    let pos = seps.partition_point(|s| s.as_slice() < sep.as_slice());
                    seps.insert(pos, sep);
                    children.insert(pos + 1, new_page);

                    let bytes =
                        5 + seps.iter().map(|k| 2 + k.len()).sum::<usize>() + 8 * children.len();
                    if bytes > SPLIT_BYTES {
                        // Split internal klasik — separator = seps[mid] dipromosikan
                        // ke parent; seps[mid] TIDAK disimpan di kedua anak.
                        let mid = seps.len() / 2;
                        let promoted = seps[mid].clone();
                        let new_page = storage.allocate_page()?;
                        let new_seps = seps.split_off(mid + 1);
                        let new_children = children.split_off(mid + 1);
                        let new_node = SNode::Internal {
                            seps: new_seps,
                            children: new_children,
                        };
                        self.write_node(storage, new_page, &new_node)?;
                        self.write_node(storage, page, &node)?;
                        return Ok(Some((new_page, promoted)));
                    }

                    self.write_node(storage, page, &node)?;
                }
                Ok(None)
            }
            _ => Err(KitmapError::InvalidFormat("expected sindex internal".into())),
        }
    }

    fn insert_to_node(
        &self,
        storage: &Storage,
        page: PageId,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<Option<(PageId, Vec<u8>)>> {
        let node = self.read_node(storage, page)?;
        match node {
            SNode::Leaf { .. } => {
                let new_page = self.insert_leaf(storage, page, key, data_offset)?;
                match new_page {
                    Some(p) => {
                        let sep = self.leaf_min_key(storage, p)?;
                        Ok(Some((p, sep)))
                    }
                    None => Ok(None),
                }
            }
            SNode::Internal { .. } => self.insert_internal(storage, page, key, data_offset),
        }
    }

    fn leaf_min_key(&self, storage: &Storage, page: PageId) -> KitmapResult<Vec<u8>> {
        match self.read_node(storage, page)? {
            SNode::Leaf { entries, .. } => entries
                .first()
                .map(|(k, _)| k.clone())
                .ok_or_else(|| KitmapError::InvalidFormat("sindex empty leaf".into())),
            _ => Err(KitmapError::InvalidFormat("expected sindex leaf".into())),
        }
    }

    // ─── Delete ────────────────────────────────────────────────────────────

    /// Hapus satu entry `(key, data_offset)`. Return `true` bila ditemukan.
    pub(crate) fn delete(
        &self,
        storage: &Storage,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<bool> {
        self.delete_from_node(storage, self.root, key, data_offset)
    }

    fn delete_from_node(
        &self,
        storage: &Storage,
        page: PageId,
        key: &[u8],
        data_offset: u32,
    ) -> KitmapResult<bool> {
        let mut node = self.read_node(storage, page)?;
        match node {
            SNode::Internal {
                ref mut seps,
                ref mut children,
            } => {
                let idx = seps.partition_point(|s| s.as_slice() <= key);
                if idx < children.len() {
                    self.delete_from_node(storage, children[idx], key, data_offset)
                } else {
                    Ok(false)
                }
            }
            SNode::Leaf {
                ref mut entries, ..
            } => {
                let idx = entries.partition_point(|(k, o)| entry_lt(k, *o, key, data_offset));
                if idx < entries.len()
                    && entries[idx].0.as_slice() == key
                    && entries[idx].1 == data_offset
                {
                    entries.remove(idx);
                    self.write_node(storage, page, &node)?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
        }
    }

    // ─── Range scan ────────────────────────────────────────────────────────

    /// Scan entry dengan key dalam `[lo, hi)` (inklusif/eksklusif sesuai
    /// `lo_inc`/`hi_inc`). Return **data_offset unik** (dedup via HashSet —
    /// duplicate key bisa ter-scan dua kali di boundary separator).
    pub(crate) fn range(
        &self,
        storage: &Storage,
        lo: Option<&[u8]>,
        hi: Option<&[u8]>,
        lo_inc: bool,
        hi_inc: bool,
    ) -> KitmapResult<Vec<u32>> {
        let bounds = ScanBounds {
            lo: lo.map(|l| l.to_vec()),
            hi: hi.map(|h| h.to_vec()),
            lo_inc,
            hi_inc,
        };
        let mut out = HashSet::new();
        self.range_node(storage, self.root, &bounds, &mut out)?;
        Ok(out.into_iter().collect())
    }

    fn range_node(
        &self,
        storage: &Storage,
        page: PageId,
        bounds: &ScanBounds,
        out: &mut HashSet<u32>,
    ) -> KitmapResult<()> {
        let node = self.read_node(storage, page)?;
        match node {
            SNode::Internal { seps, children } => {
                for (i, child) in children.iter().enumerate() {
                    // child i keys ∈ [lower, upper] (inklusif kedua ujung, overlap
                    // di separator agar duplicate key di boundary tidak terlewat).
                    let lower = (i > 0).then(|| seps[i - 1].clone());
                    let upper = (i < seps.len()).then(|| seps[i].clone());
                    if let (Some(u), Some(lo)) = (&upper, &bounds.lo)
                        && u < lo
                    {
                        continue; // semua key < lo
                    }
                    if let (Some(l), Some(hi)) = (&lower, &bounds.hi)
                        && l >= hi
                    {
                        continue; // semua key >= hi
                    }
                    self.range_node(storage, *child, bounds, out)?;
                }
            }
            SNode::Leaf { entries, next } => {
                for (k, d) in &entries {
                    let below = bounds.lo.as_ref().is_some_and(|l| {
                        if bounds.lo_inc {
                            k < l
                        } else {
                            k <= l
                        }
                    });
                    let above = bounds.hi.as_ref().is_some_and(|h| {
                        if bounds.hi_inc {
                            k > h
                        } else {
                            k >= h
                        }
                    });
                    if !below && !above {
                        out.insert(*d);
                    }
                }
                if let Some(nl) = next {
                    // Lanjut ke leaf berikut bila min key-nya masih < hi.
                    let next_min = match self.read_node(storage, nl)? {
                        SNode::Leaf { entries, .. } => entries.first().map(|(k, _)| k.clone()),
                        _ => None,
                    };
                    let continue_next = bounds.hi.as_ref().is_none_or(|h| match &next_min {
                        Some(m) => {
                            if bounds.hi_inc {
                                m.as_slice() <= h.as_slice()
                            } else {
                                m.as_slice() < h.as_slice()
                            }
                        }
                        None => false,
                    });
                    if continue_next {
                        self.range_node(storage, nl, bounds, out)?;
                    }
                }
            }
        }
        Ok(())
    }
}

// ─── Catalog (daftar index) ───────────────────────────────────────────────────

fn catalog_read_entries(data: &[u8]) -> KitmapResult<Vec<(String, u64)>> {
    if data[0] != NODE_CATALOG {
        return Err(KitmapError::InvalidFormat("expected catalog page".into()));
    }
    let count = u32::from_le_bytes(data[1..5].try_into().unwrap()) as usize;
    let mut out = Vec::with_capacity(count);
    let mut off = 5usize;
    for _ in 0..count {
        let fl = u16::from_le_bytes(data[off..off + 2].try_into().unwrap()) as usize;
        off += 2;
        let field = std::str::from_utf8(&data[off..off + fl])
            .map_err(|e| KitmapError::Serialize(format!("catalog field: {e}")))?
            .to_string();
        let root = u64::from_le_bytes(data[off + fl..off + fl + 8].try_into().unwrap());
        out.push((field, root));
        off += fl + 8;
    }
    Ok(out)
}

/// Baca semua index dari catalog (header `secondary_root` → chain page).
pub(crate) fn catalog_all(storage: &Storage) -> KitmapResult<Vec<(String, PageId)>> {
    let root = storage.header().read().secondary_root;
    if root.0 == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut page_id = root;
    loop {
        let data = storage.read_page(page_id)?;
        for (field, root) in catalog_read_entries(&data)? {
            out.push((field, PageId(root)));
        }
        let next = u64::from_le_bytes(
            data[PAGE_SIZE as usize - 8..PAGE_SIZE as usize].try_into().unwrap(),
        );
        if next == NULL_PAGE {
            break;
        }
        page_id = PageId(next);
    }
    Ok(out)
}

/// Daftar index → set field (untuk cek cepat ada/tidaknya).
pub(crate) fn catalog_fields(storage: &Storage) -> KitmapResult<HashSet<String>> {
    Ok(catalog_all(storage)?.into_iter().map(|(f, _)| f).collect())
}

/// Daftar index → `HashMap<field, root_page>` — dipakai `Kitmap` sebagai state
/// in-memory agar maintenance insert/update/delete tidak membaca catalog tiap
/// operasi (hanya di-load saat open / compact / create_index).
pub(crate) fn catalog_map(storage: &Storage) -> KitmapResult<HashMap<String, PageId>> {
    Ok(catalog_all(storage)?.into_iter().collect())
}

/// Tambah/update entry `field → root_page` di catalog (buat catalog bila belum
/// ada; chain ke page baru bila page penuh). Flush header (secondary_root).
pub(crate) fn catalog_set(storage: &Storage, field: &str, root_page: PageId) -> KitmapResult<()> {
    let current = storage.header().read().secondary_root;
    if current.0 == 0 {
        let page = storage.allocate_page()?;
        let mut data = vec![0u8; PAGE_SIZE as usize];
        data[0] = NODE_CATALOG;
        data[1..5].copy_from_slice(&1u32.to_le_bytes());
        data[5..7].copy_from_slice(&(field.len() as u16).to_le_bytes());
        data[7..7 + field.len()].copy_from_slice(field.as_bytes());
        data[7 + field.len()..7 + field.len() + 8].copy_from_slice(&root_page.0.to_le_bytes());
        let null = NULL_PAGE.to_le_bytes();
        data[PAGE_SIZE as usize - 8..PAGE_SIZE as usize].copy_from_slice(&null);
        storage.write_page_buffered(page, &data)?;
        storage.header().write().secondary_root = page;
        storage.flush_header(false)?;
        return Ok(());
    }

    let mut page_id = current;
    loop {
        let mut data = storage.read_page(page_id)?;
        if data[0] != NODE_CATALOG {
            return Err(KitmapError::InvalidFormat("expected catalog page".into()));
        }
        let mut count = u32::from_le_bytes(data[1..5].try_into().unwrap()) as usize;
        let mut off = 5usize;
        let mut found = false;
        for _ in 0..count {
            let fl = u16::from_le_bytes(data[off..off + 2].try_into().unwrap()) as usize;
            if &data[off + 2..off + 2 + fl] == field.as_bytes() {
                data[off + 2 + fl..off + 2 + fl + 8].copy_from_slice(&root_page.0.to_le_bytes());
                storage.write_page_buffered(page_id, &data)?;
                found = true;
                break;
            }
            off += 2 + fl + 8;
        }
        if found {
            return Ok(());
        }

        // Field belum ada di page ini → append entry.
        let entry_len = 2 + field.len() + 8;
        let page_end = PAGE_SIZE as usize - 8;
        if off + entry_len <= page_end {
            data[off..off + 2].copy_from_slice(&(field.len() as u16).to_le_bytes());
            data[off + 2..off + 2 + field.len()].copy_from_slice(field.as_bytes());
            data[off + 2 + field.len()..off + 2 + field.len() + 8]
                .copy_from_slice(&root_page.0.to_le_bytes());
            count += 1;
            data[1..5].copy_from_slice(&(count as u32).to_le_bytes());
            storage.write_page_buffered(page_id, &data)?;
            return Ok(());
        }

        // Page penuh → chain ke catalog page baru.
        let next = u64::from_le_bytes(data[PAGE_SIZE as usize - 8..].try_into().unwrap());
        if next == NULL_PAGE {
            let new_page = storage.allocate_page()?;
            let mut nd = vec![0u8; PAGE_SIZE as usize];
            nd[0] = NODE_CATALOG;
            nd[1..5].copy_from_slice(&1u32.to_le_bytes());
            nd[5..7].copy_from_slice(&(field.len() as u16).to_le_bytes());
            nd[7..7 + field.len()].copy_from_slice(field.as_bytes());
            nd[7 + field.len()..7 + field.len() + 8].copy_from_slice(&root_page.0.to_le_bytes());
            let null = NULL_PAGE.to_le_bytes();
            nd[PAGE_SIZE as usize - 8..PAGE_SIZE as usize].copy_from_slice(&null);
            storage.write_page_buffered(new_page, &nd)?;
            data[PAGE_SIZE as usize - 8..PAGE_SIZE as usize]
                .copy_from_slice(&new_page.0.to_le_bytes());
            storage.write_page_buffered(page_id, &data)?;
            return Ok(());
        }
        page_id = PageId(next);
    }
}

/// Hapus entry `field` dari catalog (bila ada). Halaman catalog tidak di-reclaim.
pub(crate) fn catalog_remove(storage: &Storage, field: &str) -> KitmapResult<()> {
    let root = storage.header().read().secondary_root;
    if root.0 == 0 {
        return Ok(());
    }
    let mut page_id = root;
    loop {
        let mut data = storage.read_page(page_id)?;
        if data[0] != NODE_CATALOG {
            return Err(KitmapError::InvalidFormat("expected catalog page".into()));
        }
        let count = u32::from_le_bytes(data[1..5].try_into().unwrap()) as usize;
        let mut off = 5usize;
        let mut new_off = 5usize;
        let mut removed = false;
        let mut new_count = 0;
        for _ in 0..count {
            let fl = u16::from_le_bytes(data[off..off + 2].try_into().unwrap()) as usize;
            let entry = data[off..off + 2 + fl + 8].to_vec();
            if &data[off + 2..off + 2 + fl] == field.as_bytes() {
                removed = true;
            } else {
                data[new_off..new_off + entry.len()].copy_from_slice(&entry);
                new_off += entry.len();
                new_count += 1;
            }
            off += 2 + fl + 8;
        }
        if removed {
            data[1..5].copy_from_slice(&(new_count as u32).to_le_bytes());
            storage.write_page_buffered(page_id, &data)?;
            return Ok(());
        }
        let next = u64::from_le_bytes(data[PAGE_SIZE as usize - 8..].try_into().unwrap());
        if next == NULL_PAGE {
            return Ok(());
        }
        page_id = PageId(next);
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn setup() -> (tempfile::TempDir, Storage) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex.kitmap");
        let storage = Storage::open(&path).unwrap();
        (dir, storage)
    }

    fn k(s: &str) -> Vec<u8> {
        encode_key(&Value::String(s.to_string())).unwrap()
    }

    #[test]
    fn encode_key_ordering_matches_value_ordering() {
        assert!(k("a") < k("b"));
        assert!(k("ali") < k("budi"));
        // number: 10 < 100, 1 < 2
        let n10 = encode_key(&serde_json::json!(10)).unwrap();
        let n100 = encode_key(&serde_json::json!(100)).unwrap();
        let n2 = encode_key(&serde_json::json!(2)).unwrap();
        assert!(n10 < n100);
        assert!(n2 < n10);
        // kind order: null < bool < number < string
        let null = encode_key(&Value::Null).unwrap();
        let b = encode_key(&serde_json::json!(true)).unwrap();
        assert!(null < b);
        assert!(b < n2);
        assert!(n2 < k("a"));
        // negative < positive
        let neg = encode_key(&serde_json::json!(-5)).unwrap();
        assert!(neg < n2);
    }

    #[test]
    fn insert_search_range() {
        let (_dir, storage) = setup();
        let root = storage.allocate_page().unwrap();
        let mut tree = SIndex::new(root);

        tree.insert(&storage, &k("ali"), 100).unwrap();
        tree.insert(&storage, &k("budi"), 200).unwrap();
        tree.insert(&storage, &k("citra"), 300).unwrap();
        tree.insert(&storage, &k("budi"), 400).unwrap(); // duplicate

        let eq = tree.range(&storage, Some(&k("budi")), Some(&k("budi")), true, true).unwrap();
        assert_eq!(eq.len(), 2, "budi harus punya 2 offset");
        assert!(eq.contains(&200) && eq.contains(&400));

        let lt_c = tree.range(&storage, None, Some(&k("citra")), true, false).unwrap();
        assert_eq!(lt_c.len(), 3, "a,budi,budi < citra");
        assert!(!lt_c.contains(&300));

        let all = tree.range(&storage, None, None, true, true).unwrap();
        assert_eq!(all.len(), 4);
    }

    #[test]
    fn insert_many_triggers_splits() {
        let (_dir, storage) = setup();
        let root = storage.allocate_page().unwrap();
        let mut tree = SIndex::new(root);

        for i in 0..2000u32 {
            let key = encode_key(&serde_json::json!(format!("user-{:04}", i))).unwrap();
            tree.insert(&storage, &key, i * 10).unwrap();
        }

        for i in 0..2000u32 {
            let key = encode_key(&serde_json::json!(format!("user-{:04}", i))).unwrap();
            let res = tree
                .range(&storage, Some(&key), Some(&key), true, true)
                .unwrap();
            assert!(res.contains(&(i * 10)), "key user-{i:04} harus ketemu");
        }

        // Range scan luas → semua ketemu.
        let all = tree.range(&storage, None, None, true, true).unwrap();
        assert_eq!(all.len(), 2000);
    }

    #[test]
    fn delete_removes_entry() {
        let (_dir, storage) = setup();
        let root = storage.allocate_page().unwrap();
        let mut tree = SIndex::new(root);
        tree.insert(&storage, &k("ali"), 100).unwrap();
        tree.insert(&storage, &k("budi"), 200).unwrap();

        assert!(tree.delete(&storage, &k("ali"), 100).unwrap());
        assert!(!tree.delete(&storage, &k("ali"), 100).unwrap());
        let res = tree.range(&storage, Some(&k("ali")), Some(&k("ali")), true, true).unwrap();
        assert!(res.is_empty());
        let all = tree.range(&storage, None, None, true, true).unwrap();
        assert_eq!(all, vec![200]);
    }

    #[test]
    fn catalog_set_get_remove_roundtrip() {
        let (_dir, storage) = setup();
        assert!(catalog_all(&storage).unwrap().is_empty());

        let root1 = storage.allocate_page().unwrap();
        let root2 = storage.allocate_page().unwrap();
        catalog_set(&storage, "name", root1).unwrap();
        catalog_set(&storage, "age", root2).unwrap();

        let all = catalog_all(&storage).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&("name".to_string(), root1)));
        assert!(all.contains(&("age".to_string(), root2)));

        // Update root yang sudah ada.
        let root3 = storage.allocate_page().unwrap();
        catalog_set(&storage, "name", root3).unwrap();
        let all = catalog_all(&storage).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&("name".to_string(), root3)));

        catalog_remove(&storage, "name").unwrap();
        let all = catalog_all(&storage).unwrap();
        assert_eq!(all.len(), 1);
        assert!(all.contains(&("age".to_string(), root2)));
    }

    #[test]
    fn catalog_persists_across_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("catalog_reopen.kitmap");
        let root;
        {
            let storage = Storage::open(&path).unwrap();
            root = storage.allocate_page().unwrap();
            catalog_set(&storage, "name", root).unwrap();
        }
        let storage = Storage::open(&path).unwrap();
        let all = catalog_all(&storage).unwrap();
        assert_eq!(all, vec![("name".to_string(), root)]);
    }
}
