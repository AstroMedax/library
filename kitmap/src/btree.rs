//! B+Tree index on-disk untuk primary key (field "id").
//!
//! Struktur:
//! - Internal node: [count: u32] [key_0..key_n] [child_page_id_0..child_page_id_n+1]
//! - Leaf node: [count: u32] [key_0..key_n] [data_offset_0..data_offset_n]
//! - Keys: u64 (dari field "id" document)

use crate::error::{KitmapError, KitmapResult};
use crate::format::{PageId, PAGE_SIZE};
use crate::storage::Storage;

// ─── Constants ────────────────────────────────────────────────────────────────

/// Maximum keys per internal node (branching factor).
/// Batas aman untuk layout on-disk: keys disimpan di `8 + i*8` (i < 199
/// berakhir di byte 1600) dan children di `1600 + i*8` — node penuh
/// (199 keys + 200 children) tidak boleh menabrak `children[0]`.
const MAX_KEYS: usize = 199;
/// Maximum keys per leaf node.
const LEAF_MAX_KEYS: usize = 180;

// ─── Node Types ───────────────────────────────────────────────────────────────

/// Node B+Tree — internal (indeks) atau leaf (data).
#[derive(Debug, Clone)]
pub enum BTreeNode {
    /// Node internal: key separator + child pages (count+1 children).
    Internal {
        keys: Vec<u64>,
        children: Vec<PageId>,
    },
    /// Node leaf: key + offset dokumen + pointer ke leaf berikutnya.
    Leaf {
        keys: Vec<u64>,
        /// Offset ke data page (offset = PageId.0 * PAGE_SIZE + record_offset dalam page)
        data_offsets: Vec<u32>,
        next_leaf: Option<PageId>,
    },
}

// ─── B+Tree ───────────────────────────────────────────────────────────────────

/// B+Tree on-disk.
pub struct BTree {
    root: PageId,
}

impl BTree {
    /// Buat tree baru dengan root page tertentu.
    pub fn new(root: PageId) -> Self {
        Self { root }
    }

    /// Page akar saat ini.
    pub fn root(&self) -> PageId {
        self.root
    }

    /// Buka tree yang sudah ada (atau buat baru dari root page).
    pub fn load(_storage: &Storage, root: PageId) -> KitmapResult<Self> {
        Ok(Self { root })
    }

    /// Semua node B+Tree yang hidup — DFS dari root, depth-first, diakhiri
    /// leaf. Return `(page_id, node)` untuk tiap page. Dipakai `export_raw`
    /// untuk dump struktur tree dalam JSON.
    pub fn dump_nodes(&self, storage: &Storage) -> KitmapResult<Vec<(PageId, BTreeNode)>> {
        let mut nodes = Vec::new();
        self.collect_nodes(storage, self.root, &mut nodes)?;
        Ok(nodes)
    }

    fn collect_nodes(
        &self,
        storage: &Storage,
        page: PageId,
        out: &mut Vec<(PageId, BTreeNode)>,
    ) -> KitmapResult<()> {
        let node = self.read_node(storage, page)?;
        if let BTreeNode::Internal { children, .. } = &node {
            for &child in children {
                self.collect_nodes(storage, child, out)?;
            }
        }
        out.push((page, node));
        Ok(())
    }

    // ─── Insert ────────────────────────────────────────────────────────────

    /// Insert key → data offset. Split node jika penuh.
    /// Tolak key yang sudah ada (atomik: dipanggil di dalam `tree.write()`).
    ///
    /// Desain B+Tree: internal node `keys[i]` adalah **separator klasik** —
    /// semua key di `children[i]` < `keys[i]` <= semua key di `children[i+1]`.
    /// Separator hasil split **dipromosikan naik ke parent** (tidak disimpan
    /// ulang di node anak). Leaf = penyimpan data, separator leaf = key
    /// terkecil node baru (tetap ada di leaf).
    pub fn insert(
        &mut self,
        storage: &Storage,
        key: u64,
        data_offset: u32,
    ) -> KitmapResult<()> {
        if self.search(storage, key)?.is_some() {
            return Err(KitmapError::KeyError(format!("duplicate id: {key}")));
        }

        let root = self.read_node(storage, self.root)?;

        match root {
            BTreeNode::Internal { .. } => {
                let new_root = self.insert_internal(storage, self.root, key, data_offset)?;
                if let Some((new_page, split_key)) = new_root {
                    // Root split — buat root baru
                    let old_root = self.root;
                    let new_root_page = storage.allocate_page()?;
                    let new_root_node = BTreeNode::Internal {
                        keys: vec![split_key],
                        children: vec![old_root, new_page],
                    };
                    self.write_node(storage, new_root_page, &new_root_node)?;
                    self.root = new_root_page;
                    storage.header().write().root_page_id = new_root_page;
                }
            }
            BTreeNode::Leaf { .. } => {
                let new_root = self.insert_leaf(storage, self.root, key, data_offset)?;
                if let Some(new_page) = new_root {
                    // Leaf split — buat root internal baru
                    let old_root = self.root;
                    let new_root_page = storage.allocate_page()?;
                    let split_key = self.get_leaf_split_key(storage, new_page)?;
                    let new_root_node = BTreeNode::Internal {
                        keys: vec![split_key],
                        children: vec![old_root, new_page],
                    };
                    self.write_node(storage, new_root_page, &new_root_node)?;
                    self.root = new_root_page;
                    storage.header().write().root_page_id = new_root_page;
                }
            }
        }

        Ok(())
    }

    /// Insert ke leaf node, return new_page jika split.
    fn insert_leaf(
        &self,
        storage: &Storage,
        page: PageId,
        key: u64,
        data_offset: u32,
    ) -> KitmapResult<Option<PageId>> {
        let mut node = self.read_node(storage, page)?;

        match node {
            BTreeNode::Leaf {
                ref mut keys,
                ref mut data_offsets,
                ref mut next_leaf,
            } => {
                // Insert posisi sorted
                let pos = keys.partition_point(|&k| k < key);
                keys.insert(pos, key);
                data_offsets.insert(pos, data_offset);

                if keys.len() > LEAF_MAX_KEYS {
                    // Split leaf — separuh kanan ke node baru, sambung chain
                    let mid = keys.len() / 2;
                    let new_page = storage.allocate_page()?;
                    let new_keys = keys.split_off(mid);
                    let new_offsets = data_offsets.split_off(mid);
                    let old_next = *next_leaf;
                    *next_leaf = Some(new_page);

                    let new_node = BTreeNode::Leaf {
                        keys: new_keys,
                        data_offsets: new_offsets,
                        next_leaf: old_next,
                    };
                    self.write_node(storage, new_page, &new_node)?;
                    self.write_node(storage, page, &node)?;

                    Ok(Some(new_page))
                } else {
                    self.write_node(storage, page, &node)?;
                    Ok(None)
                }
            }
            _ => Err(KitmapError::InvalidFormat("expected leaf node".into())),
        }
    }

    /// Insert ke internal node. Return `(new_page, separator)` saat split —
    /// separator dipromosikan ke parent (tidak disimpan di anak).
    fn insert_internal(
        &self,
        storage: &Storage,
        page: PageId,
        key: u64,
        data_offset: u32,
    ) -> KitmapResult<Option<(PageId, u64)>> {
        let mut node = self.read_node(storage, page)?;

        match node {
            BTreeNode::Internal {
                ref mut keys,
                ref mut children,
            } => {
                // Cari child yang sesuai — children[idx] berisi range
                // [keys[idx-1], keys[idx]) dengan keys[idx-1] <= key.
                let child_idx = keys.partition_point(|&k| k <= key);
                let child_page = children[child_idx];

                // Insert ke child
                let new_child = self.insert_to_node(storage, child_page, key, data_offset)?;

                if let Some((new_page, split_key)) = new_child {
                    // Child split — naikkan separator ke internal ini.
                    // separator dipromosikan: keys sebelum split tetap < split_key,
                    // keys mulai split_key dipindah ke node baru.
                    let insert_pos = keys.partition_point(|&k| k < split_key);
                    keys.insert(insert_pos, split_key);
                    children.insert(insert_pos + 1, new_page);

                    if keys.len() > MAX_KEYS {
                        // Split internal klasik — separator = keys[mid] dipromosikan
                        // ke parent; keys[mid] TIDAK disimpan di kedua anak.
                        let mid = keys.len() / 2;
                        let separator = keys[mid];
                        let new_page = storage.allocate_page()?;
                        let new_keys = keys.split_off(mid + 1);
                        let new_children = children.split_off(mid + 1);

                        let new_node = BTreeNode::Internal {
                            keys: new_keys,
                            children: new_children,
                        };
                        self.write_node(storage, new_page, &new_node)?;
                        self.write_node(storage, page, &node)?;

                        return Ok(Some((new_page, separator)));
                    }

                    self.write_node(storage, page, &node)?;
                }

                Ok(None)
            }
            _ => Err(KitmapError::InvalidFormat("expected internal node".into())),
        }
    }

    /// Insert ke node (leaf atau internal) — rekursif wrapper.
    /// Return `(new_page, split_key)` saat node ter-split.
    fn insert_to_node(
        &self,
        storage: &Storage,
        page: PageId,
        key: u64,
        data_offset: u32,
    ) -> KitmapResult<Option<(PageId, u64)>> {
        let node = self.read_node(storage, page)?;
        match node {
            BTreeNode::Leaf { .. } => {
                let new_page = self.insert_leaf(storage, page, key, data_offset)?;
                match new_page {
                    Some(p) => {
                        let split_key = self.get_leaf_split_key(storage, p)?;
                        Ok(Some((p, split_key)))
                    }
                    None => Ok(None),
                }
            }
            BTreeNode::Internal { .. } => self.insert_internal(storage, page, key, data_offset),
        }
    }

    // ─── Search ────────────────────────────────────────────────────────────

    /// Cari exact key → data_offset.
    pub fn search(&self, storage: &Storage, key: u64) -> KitmapResult<Option<u32>> {
        let mut current = self.root;
        loop {
            let node = self.read_node(storage, current)?;
            match node {
                BTreeNode::Internal { keys, children } => {
                    // children[idx] berisi key yang dicari:
                    // keys[idx-1] <= key < keys[idx]
                    let idx = keys.partition_point(|&k| k <= key);
                    current = children[idx];
                }
                BTreeNode::Leaf { keys, data_offsets, .. } => {
                    let idx = keys.partition_point(|&k| k < key);
                    if idx < keys.len() && keys[idx] == key {
                        return Ok(Some(data_offsets[idx]));
                    }
                    return Ok(None);
                }
            }
        }
    }

    /// Range scan: [min_key, max_key] — return sorted keys + offsets.
    pub fn range_scan(
        &self,
        storage: &Storage,
        min_key: Option<u64>,
        max_key: Option<u64>,
    ) -> KitmapResult<Vec<(u64, u32)>> {
        let mut results = Vec::new();
        self.range_scan_recursive(storage, self.root, min_key, max_key, &mut results)?;
        Ok(results)
    }

    fn range_scan_recursive(
        &self,
        storage: &Storage,
        page: PageId,
        min_key: Option<u64>,
        max_key: Option<u64>,
        results: &mut Vec<(u64, u32)>,
    ) -> KitmapResult<()> {
        let node = self.read_node(storage, page)?;
        match node {
            BTreeNode::Internal { keys, children } => {
                for (i, &child) in children.iter().enumerate() {
                    // children[i] berisi range [keys[i-1], keys[i]) —
                    // jika keys[i] <= min, seluruh isi children[i] < min → skip.
                    if let Some(m) = min_key
                        && i < keys.len() && keys[i] <= m
                    {
                        continue;
                    }
                    self.range_scan_recursive(storage, child, min_key, max_key, results)?;
                }
            }
            BTreeNode::Leaf { keys, data_offsets, next_leaf } => {
                for (i, &key) in keys.iter().enumerate() {
                    let below_min = min_key.is_some_and(|m| key < m);
                    let above_max = max_key.is_some_and(|m| key > m);
                    if !below_min && !above_max {
                        results.push((key, data_offsets[i]));
                    }
                }
                // Continue to next leaf
                if let Some(next) = next_leaf {
                    let above_max = max_key.is_none_or(|m| {
                        keys.last().is_some_and(|k| *k > m)
                    });
                    if !above_max {
                        self.range_scan_recursive(storage, next, min_key, max_key, results)?;
                    }
                }
            }
        }
        Ok(())
    }

    // ─── Delete ────────────────────────────────────────────────────────────

    /// Hapus key dari tree. Tombstone record ditangani caller (`delete_by_id`)
    /// via `storage.mark_record_deleted`. Tidak reclaim pages — compact nanti.
    pub fn delete(&self, storage: &Storage, key: u64) -> KitmapResult<bool> {
        self.delete_from_node(storage, self.root, key)
    }

    fn delete_from_node(
        &self,
        storage: &Storage,
        page: PageId,
        key: u64,
    ) -> KitmapResult<bool> {
        let mut node = self.read_node(storage, page)?;
        match &mut node {
            BTreeNode::Internal { keys, children } => {
                // children[idx] berisi range [keys[idx-1], keys[idx]) — key ada di sini
                let idx = keys.partition_point(|&k| k <= key);
                if idx < children.len() {
                    self.delete_from_node(storage, children[idx], key)
                } else {
                    Ok(false)
                }
            }
            BTreeNode::Leaf { keys, data_offsets, .. } => {
                let idx = keys.partition_point(|&k| k < key);
                if idx < keys.len() && keys[idx] == key {
                    keys.remove(idx);
                    data_offsets.remove(idx);
                    self.write_node(storage, page, &node)?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
        }
    }

    // ─── Helpers ───────────────────────────────────────────────────────────

    fn read_node(&self, storage: &Storage, page: PageId) -> KitmapResult<BTreeNode> {
        let data = storage.read_page(page)?;
        Self::decode_node(&data)
    }

    fn write_node(&self, storage: &Storage, page: PageId, node: &BTreeNode) -> KitmapResult<()> {
        let data = Self::encode_node(node);
        storage.write_page_buffered(page, &data)?;
        Ok(())
    }

    fn encode_node(node: &BTreeNode) -> Vec<u8> {
        let mut buf = vec![0u8; PAGE_SIZE as usize];
        match node {
            BTreeNode::Internal { keys, children } => {
                buf[0] = 1; // type: internal
                let count = keys.len() as u32;
                buf[1..5].copy_from_slice(&count.to_le_bytes());
                for (i, key) in keys.iter().enumerate() {
                    let off = 8 + i * 8;
                    buf[off..off + 8].copy_from_slice(&key.to_le_bytes());
                }
                for (i, child) in children.iter().enumerate() {
                    let off = 1600 + i * 8;
                    buf[off..off + 8].copy_from_slice(&child.0.to_le_bytes());
                }
            }
            BTreeNode::Leaf { keys, data_offsets, .. } => {
                buf[0] = 0; // type: leaf
                let count = keys.len() as u32;
                buf[1..5].copy_from_slice(&count.to_le_bytes());
                for (i, key) in keys.iter().enumerate() {
                    let off = 8 + i * 8;
                    buf[off..off + 8].copy_from_slice(&key.to_le_bytes());
                }
                for (i, offset) in data_offsets.iter().enumerate() {
                    let off = 1600 + i * 4;
                    buf[off..off + 4].copy_from_slice(&offset.to_le_bytes());
                }
            }
        }
        buf
    }

    fn decode_node(buf: &[u8]) -> KitmapResult<BTreeNode> {
        let node_type = buf[0];
        let count = u32::from_le_bytes(buf[1..5].try_into().unwrap()) as usize;

        match node_type {
            0 => {
                // Leaf
                let mut keys = Vec::with_capacity(count);
                let mut data_offsets = Vec::with_capacity(count);
                for i in 0..count {
                    let off = 8 + i * 8;
                    keys.push(u64::from_le_bytes(buf[off..off + 8].try_into().unwrap()));
                }
                for i in 0..count {
                    let off = 1600 + i * 4;
                    data_offsets.push(u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()));
                }
                Ok(BTreeNode::Leaf {
                    keys,
                    data_offsets,
                    next_leaf: None,
                })
            }
            1 => {
                // Internal
                let mut keys = Vec::with_capacity(count);
                let mut children = Vec::with_capacity(count + 1);
                for i in 0..count {
                    let off = 8 + i * 8;
                    keys.push(u64::from_le_bytes(buf[off..off + 8].try_into().unwrap()));
                }
                for i in 0..=count {
                    let off = 1600 + i * 8;
                    children.push(PageId(u64::from_le_bytes(buf[off..off + 8].try_into().unwrap())));
                }
                Ok(BTreeNode::Internal { keys, children })
            }
            _ => Err(KitmapError::InvalidFormat(format!(
                "unknown node type: {node_type}"
            ))),
        }
    }

    fn get_leaf_split_key(
        &self,
        storage: &Storage,
        page: PageId,
    ) -> KitmapResult<u64> {
        let node = self.read_node(storage, page)?;
        match node {
            BTreeNode::Leaf { keys, .. } => {
                Ok(keys.first().copied().unwrap_or(0))
            }
            _ => Err(KitmapError::InvalidFormat("expected leaf for split".into())),
        }
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Storage;
    use tempfile::tempdir;

    fn setup_storage() -> (tempfile::TempDir, Storage) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.kitmap");
        let storage = Storage::open(&path).unwrap();
        (dir, storage)
    }

    #[test]
    fn insert_and_search() {
        let (_dir, storage) = setup_storage();
        let root = storage.allocate_page().unwrap();
        let mut tree = BTree::new(root);

        tree.insert(&storage, 1, 100).unwrap();
        tree.insert(&storage, 2, 200).unwrap();
        tree.insert(&storage, 3, 300).unwrap();

        assert_eq!(tree.search(&storage, 1).unwrap(), Some(100));
        assert_eq!(tree.search(&storage, 2).unwrap(), Some(200));
        assert_eq!(tree.search(&storage, 3).unwrap(), Some(300));
        assert_eq!(tree.search(&storage, 4).unwrap(), None);
    }

    #[test]
    fn range_scan() {
        let (_dir, storage) = setup_storage();
        let root = storage.allocate_page().unwrap();
        let mut tree = BTree::new(root);

        for i in 1..=20u32 {
            tree.insert(&storage, i as u64, i * 100).unwrap();
        }

        let results = tree.range_scan(&storage, Some(5), Some(10)).unwrap();
        assert_eq!(results.len(), 6); // 5,6,7,8,9,10
        assert_eq!(results[0], (5, 500));
        assert_eq!(results[5], (10, 1000));
    }

    #[test]
    fn delete() {
        let (_dir, storage) = setup_storage();
        let root = storage.allocate_page().unwrap();
        let mut tree = BTree::new(root);

        tree.insert(&storage, 1, 100).unwrap();
        tree.insert(&storage, 2, 200).unwrap();

        assert!(tree.delete(&storage, 1).unwrap());
        assert_eq!(tree.search(&storage, 1).unwrap(), None);
        assert_eq!(tree.search(&storage, 2).unwrap(), Some(200));
    }

    #[test]
    fn insert_many_triggers_splits() {
        let (_dir, storage) = setup_storage();
        let root = storage.allocate_page().unwrap();
        let mut tree = BTree::new(root);

        for i in 1..=500u32 {
            tree.insert(&storage, i as u64, i * 10).unwrap();
        }

        // Cari semua 500 key
        for i in 1..=500u32 {
            assert_eq!(tree.search(&storage, i as u64).unwrap(), Some(i * 10));
        }
    }

    #[test]
    fn internal_node_full_roundtrip_no_overlap() {
        // Bug: MAX_KEYS=200 membuat `keys[199]` (byte 1600..1608) menimpa
        // `children[0]` (juga 1600..1608). Node internal penuh harus aman.
        let keys: Vec<u64> = (0..MAX_KEYS).map(|k| k as u64).collect();
        let children: Vec<PageId> = (0..=MAX_KEYS).map(|c| PageId(c as u64)).collect();
        let node = BTreeNode::Internal { keys, children };

        let buf = BTree::encode_node(&node);
        match BTree::decode_node(&buf).unwrap() {
            BTreeNode::Internal { keys, children } => {
                assert_eq!(keys.len(), MAX_KEYS);
                assert_eq!(children.len(), MAX_KEYS + 1);
                assert_eq!(keys[MAX_KEYS - 1], (MAX_KEYS - 1) as u64);
                assert_eq!(children[0], PageId(0), "children[0] tidak boleh tertimpa keys");
                assert_eq!(children[MAX_KEYS], PageId(MAX_KEYS as u64));
            }
            _ => panic!("expected internal node"),
        }
    }

    #[test]
    #[ignore = "debug: butuh ~15s, jalankan manual untuk analisa distribusi miss"]
    fn insert_40k_search_all_debug() {
        let (_dir, storage) = setup_storage();
        let root = storage.allocate_page().unwrap();
        let mut tree = BTree::new(root);

        let t = std::time::Instant::now();
        for i in 0..40_000u32 {
            tree.insert(&storage, i as u64, i * 10).unwrap();
        }
        println!("insert 40k dalam {:.2}s", t.elapsed().as_secs_f64());

        // Cek invariant internal model ini:
        // children[i] berisi range [keys[i-1], keys[i]) —
        // batas bawah: keys[0] children[i] >= keys[i-1] (i>0, duplikat separator);
        // batas atas: keys.last() children[i] < keys[i] (i<keys.len(), strict).
        let nodes = tree.dump_nodes(&storage).unwrap();
        for (page, node) in &nodes {
            if let BTreeNode::Internal { keys, children } = node {
                let mut bad = 0;
                for (i, child) in children.iter().enumerate() {
                    let (first, last) = match tree.read_node(&storage, *child).unwrap() {
                        BTreeNode::Leaf { keys, .. } | BTreeNode::Internal { keys, .. } => {
                            (
                                keys.first().copied().unwrap_or(u64::MAX),
                                keys.last().copied().unwrap_or(0),
                            )
                        }
                    };
                    if i > 0 && first < keys[i - 1] {
                        bad += 1;
                    }
                    if i < keys.len() && last >= keys[i] {
                        bad += 1;
                    }
                }
                println!(
                    "internal page={} keys={} sorted={} bad_invariant={}",
                    page.0,
                    keys.len(),
                    keys.windows(2).all(|w| w[0] < w[1]),
                    bad
                );
            }
        }

        let mut miss = 0;
        let mut first_miss: Option<u32> = None;
        let mut per_1k = std::collections::HashMap::new();
        for i in 0..40_000u32 {
            if tree.search(&storage, i as u64).unwrap() != Some(i * 10) {
                miss += 1;
                first_miss.get_or_insert(i);
                *per_1k.entry(i as usize / 1000).or_insert(0) += 1;
            }
        }
        let mut per_1k: Vec<_> = per_1k.into_iter().collect();
        per_1k.sort();
        println!("miss={miss} first={first_miss:?} per_1k={per_1k:?}");
    }
}
