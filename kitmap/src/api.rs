//! API utama: Kitmap struct + insert/update/delete/query/compact.

use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::RwLock;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use crate::btree::{BTree, BTreeNode};
use crate::error::{KitmapError, KitmapResult};
use crate::format::{
    DocRecord, Header, PageId, SlotPage, HEADER_SIZE, PAGE_SIZE, pack_offset, unpack_offset,
};
use crate::query::QueryBuilder;
use crate::storage::Storage;

// ─── Kitmap ───────────────────────────────────────────────────────────────────

/// Embedded document store untuk file `.kitmap`.
///
/// # Contoh
/// ```rust,no_run
/// use kitmap::prelude::*;
/// use serde_json::json;
///
/// let db = Kitmap::open("data/users").unwrap(); // ekstensi .kitmap otomatis
/// db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
/// let users = db.query()
///     .which(json!({"age": {">": 25}})).unwrap()
///     .sort("age").collect().unwrap();
/// db.update()
///     .which(json!({"id": 1})).unwrap()
///     .set(json!({"age": 31})).run().unwrap();
/// db.delete()
///     .which(json!({"age": {">": 50}})).unwrap()
///     .run().unwrap();
/// ```
pub struct Kitmap<T = Value> {
    path: PathBuf,
    storage: Arc<Storage>,
    header: Arc<RwLock<Header>>,
    tree: Arc<RwLock<BTree>>,
    lifecycle: Arc<RwLock<()>>,
    /// Validator skema (jika dibuka via `open_with_schema`). Di-share oleh `clone_ref`.
    validator: Option<Arc<dyn SchemaValidator>>,
    /// Tipe struct skema (untuk insert yang divalidasi saat compile).
    _marker: PhantomData<fn() -> T>,
}

/// Representasi document yang sudah di-decode.
#[derive(Debug, Clone)]
pub struct Document {
    /// Primary key (dari field `"id"` atau auto-generate).
    pub id: u64,
    /// Isi document (`serde_json::Value`).
    pub data: Value,
}

/// Validator skema dokumen — menolak doc yang tidak mengikuti struct.
trait SchemaValidator: Send + Sync {
    fn validate(&self, doc: &Value) -> KitmapResult<()>;
}

/// Validator serde: cek doc dengan `serde_json::from_value::<T>`.
/// Struct dengan `#[serde(deny_unknown_fields)]` menolak field tak dikenal.
struct SerdeValidator<T>(PhantomData<T>);

impl<T> SchemaValidator for SerdeValidator<T>
where
    T: Serialize + DeserializeOwned + Send + Sync,
{
    fn validate(&self, doc: &Value) -> KitmapResult<()> {
        serde_json::from_value::<T>(doc.clone())
            .map(|_| ())
            .map_err(|e| KitmapError::Schema(format!("doc does not match schema: {e}")))
    }
}

/// Sidik jari skema dari nama tipe (digunakan untuk deteksi "aturan sama").
fn schema_fingerprint<T>() -> u64 {
    crc32fast::hash(std::any::type_name::<T>().as_bytes()) as u64
}

/// Pastikan `doc` punya field `"id"` yang sama dengan `id` (inject bila hilang).
fn ensure_id(doc: &mut Value, id: u64) -> KitmapResult<()> {
    if let Value::Object(map) = doc {
        map.insert("id".into(), Value::from(id));
        Ok(())
    } else {
        Err(KitmapError::KeyError("doc must be a JSON object".into()))
    }
}

/// Tambahkan ekstensi `.kitmap` otomatis bila path belum memilikinya.
/// `open("data/users")` → `data/users.kitmap`; `open("x.kitmap")` dibiarkan.
fn ensure_kitmap_ext(path: &Path) -> PathBuf {
    let has_ext = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("kitmap"));
    if has_ext {
        path.to_path_buf()
    } else {
        let mut os = path.as_os_str().to_os_string();
        os.push(".kitmap");
        PathBuf::from(os)
    }
}

/// Migrasi: file `path` diganti nama jadi `path.old` (hapus `.old` lama bila ada).
fn migrate_to_old(path: &Path) -> KitmapResult<()> {
    let mut os = path.as_os_str().to_os_string();
    os.push(".old");
    let old_path = PathBuf::from(os);
    if old_path.exists() {
        std::fs::remove_file(&old_path)?;
    }
    std::fs::rename(path, &old_path)?;
    Ok(())
}

impl Kitmap<Value> {
    /// Buat file `.kitmap` kosong yang valid **tanpa membukanya**.
    ///
    /// Berbeda dari [`Kitmap::open`] yang membuka handle file dan menahan
    /// resource — `create` hanya menulis file kosong (header + root page) ke
    /// disk lalu menutup handle. Cocok untuk menyiapkan file sebelum dipakai.
    ///
    /// - Ekstensi `.kitmap` **otomatis ditambahkan** bila path belum memilikinya.
    /// - Folder parent otomatis dibuat bila belum ada.
    /// - **Overwrite**: bila file sudah ada, isinya diganti file kosong baru.
    ///
    /// Return path final (dengan ekstensi `.kitmap`). File hasil create bisa
    /// langsung dibuka via [`Kitmap::open`].
    ///
    /// ```rust,no_run
    /// use kitmap::prelude::*;
    /// let path = Kitmap::create("data/users").unwrap(); // → data/users.kitmap
    /// let db = Kitmap::open(path).unwrap();
    /// ```
    pub fn create(path: impl AsRef<Path>) -> KitmapResult<PathBuf> {
        let p = ensure_kitmap_ext(path.as_ref());
        Storage::create(&p, 0)?;
        Ok(p)
    }

    /// Buat file `.kitmap` kosong yang valid untuk skema `T` — tanpa membukanya.
    ///
    /// Sama seperti [`Kitmap::create`], tapi file dibuat dengan
    /// `schema_fingerprint` dari `T` sudah ter-set, sehingga file ini bisa
    /// langsung dibuka via [`Kitmap::open_with_schema`] tanpa proses scan/
    /// migrasi (fast path). **Overwrite** bila file sudah ada.
    ///
    /// ```rust,no_run
    /// use kitmap::prelude::*;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Serialize, Deserialize)]
    /// struct User { id: u64, name: String }
    ///
    /// let path = Kitmap::create_with_schema::<User>("data/users").unwrap();
    /// let db = Kitmap::open_with_schema::<User>(path).unwrap();
    /// ```
    pub fn create_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<PathBuf>
    where
        T: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        let p = ensure_kitmap_ext(path.as_ref());
        Storage::create(&p, schema_fingerprint::<T>())?;
        Ok(p)
    }

    /// Buka atau buat file `.kitmap` tanpa skema (free-form document).
    ///
    /// Ekstensi `.kitmap` **otomatis ditambahkan** bila path belum memilikinya —
    /// `open("data/users")` membuka `data/users.kitmap`.
    pub fn open(path: impl AsRef<Path>) -> KitmapResult<Kitmap<Value>> {
        let p = ensure_kitmap_ext(path.as_ref());
        let storage = match Storage::open(&p) {
            Ok(s) => Arc::new(s),
            Err(e) => {
                // File ada tapi bukan kitmap valid / versi lama (V1) → drop:
                // migrasi ke `.old` lalu buat file baru (konsisten dengan
                // open_with_schema). User memilih tanpa migrasi data lama.
                if p.exists() {
                    migrate_to_old(&p)?;
                    Arc::new(Storage::open(&p)?)
                } else {
                    return Err(e);
                }
            }
        };
        Kitmap::<Value>::assemble(p, storage, None)
    }

    /// Buka file `.kitmap` dengan skema struct `T` (opsional, per-sesi).
    ///
    /// Mengembalikan [`Kitmap<T>`] — maka `insert`/`insert_fast` menerima `T`
    /// langsung, jadi field salah / hilang / ekstra (tipe struct) ditolak saat
    /// **compile-time** oleh Rust (bukan runtime). Untuk update (patch parsial)
    /// yang tetap menerima `Value`, doc hasil merge divalidasi terhadap `T`.
    ///
    /// Aturan:
    /// - Field ekstra ditolak hanya jika `T` memakai `#[serde(deny_unknown_fields)]`.
    /// - Doc auto-id selalu di-inject field `"id"` sebelum disimpan.
    /// - Jika file sudah ada dan **tidak sesuai** dengan struct (doc yang ada gagal
    ///   validasi), file diganti nama jadi `{path}.old` dan file baru (kosong)
    ///   dibuat dengan aturan struct ini. Jika sesuai, file dibiarkan apa adanya.
    ///
    /// Catatan: fingerprint = `type_name::<T>()`. Saat mengubah bentuk struct,
    /// ganti nama tipe (atau hapus file) agar migrasi terdeteksi.
    pub fn open_with_schema<T>(path: impl AsRef<Path>) -> KitmapResult<Kitmap<T>>
    where
        T: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        let p = ensure_kitmap_ext(path.as_ref());
        let fp = schema_fingerprint::<T>();
        let validator: Arc<dyn SchemaValidator> = Arc::new(SerdeValidator::<T>(PhantomData));

        // Cek keberadaan SEBELUM Storage::open (yang otomatis membuat file baru).
        let exists = p.exists();

        if !exists {
            let storage = Arc::new(Storage::open(&p)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator));
        }

        // File existing.
        // File terlalu kecil untuk menjadi kitmap valid (mis. artefak/garbage)
        // → dianggap tidak sesuai, migrasi dulu sebelum Storage::open menimpa.
        if let Ok(meta) = std::fs::metadata(&p)
            && meta.len() < HEADER_SIZE
        {
            migrate_to_old(&p)?;
            let storage = Arc::new(Storage::open(&p)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator));
        }

        let storage = match Storage::open(&p) {
            Ok(s) => Arc::new(s),
            Err(e) => {
                // File ada tapi bukan kitmap valid → tidak sesuai → migrasi.
                if p.exists() {
                    migrate_to_old(&p)?;
                    let storage = Arc::new(Storage::open(&p)?);
                    storage.header().write().schema_fingerprint = fp;
                    storage.flush_header(false)?;
                    return Kitmap::<T>::assemble(p, storage, Some(validator));
                }
                return Err(e);
            }
        };

        // Fast path: fingerprint sama → file sudah mengikuti skema ini.
        let stored = storage.header().read().schema_fingerprint;
        if stored == fp {
            return Kitmap::<T>::assemble(p, storage, Some(validator));
        }

        // Mismatch / legacy: scan semua doc, cek konformitas.
        let docs = scan_storage(&storage)?;
        let conforms = docs.iter().all(|d| validator.validate(&d.data).is_ok());

        if !conforms {
            drop(storage);
            migrate_to_old(&p)?;
            let storage = Arc::new(Storage::open(&p)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator));
        }

        // Adopt: semua doc sesuai → catat fingerprint, biarkan file.
        storage.header().write().schema_fingerprint = fp;
        storage.flush_header(false)?;
        Kitmap::<T>::assemble(p, storage, Some(validator))
    }
}

impl<T> Kitmap<T> {
    /// Bangun `Kitmap` dari komponen yang sudah siap.
    fn assemble(
        path: PathBuf,
        storage: Arc<Storage>,
        validator: Option<Arc<dyn SchemaValidator>>,
    ) -> KitmapResult<Kitmap<T>> {
        let header = storage.header().clone();
        let h = header.read();
        let tree = BTree::new(h.root_page_id);
        drop(h);

        Ok(Self {
            path,
            storage,
            header,
            tree: Arc::new(RwLock::new(tree)),
            lifecycle: Arc::new(RwLock::new(())),
            validator,
            _marker: PhantomData,
        })
    }

    /// Clone referensi (shallow) — berbagi storage/header/tree yang sama.
    /// Cocok untuk meneruskan DB ke fungsi/handler lain tanpa menyalin data.
    /// ```rust,no_run
    /// # use kitmap::prelude::*;
    /// let db = Kitmap::open("data").unwrap(); // → data.kitmap
    /// let db2 = db.clone_ref(); // handle lain, state yang sama
    /// assert_eq!(db.count(), db2.count());
    /// ```
    pub fn clone_ref(&self) -> Self {
        Self {
            path: self.path.clone(),
            storage: Arc::clone(&self.storage),
            header: Arc::clone(&self.header),
            tree: Arc::clone(&self.tree),
            lifecycle: Arc::clone(&self.lifecycle),
            validator: self.validator.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T> Kitmap<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    // ─── Insert (typed — field salah = error compile-time) ─────────────────

    /// Insert document bertipe `T` (mis. `User { .. }`).
    /// Field wajib/tipe dievaluasi **saat compile** oleh Rust — doc yang tidak
    /// mengikuti struct `T` dari `open_with_schema` tidak akan ter-compile.
    /// Serialized: mutasi ambil write guard (storage pwrite in-place per page).
    pub fn insert(&self, doc: T) -> KitmapResult<u64> {
        let value = serde_json::to_value(doc)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;
        let _guard = self.lifecycle.write();
        self.insert_impl(value, false)
    }

    /// Insert document bertipe `T` (fast — pwrite langsung, tanpa fsync).
    pub fn insert_fast(&self, doc: T) -> KitmapResult<u64> {
        let value = serde_json::to_value(doc)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;
        let _guard = self.lifecycle.write();
        self.insert_impl(value, true)
    }
}

impl<T> Kitmap<T> {

    fn insert_impl(&self, doc: Value, fast: bool) -> KitmapResult<u64> {
        let id = self.extract_or_generate_id(&doc)?;
        self.validate_unique_id(id)?;
        self.insert_with_id(id, doc, fast)?;
        Ok(id)
    }

    /// Insert dengan id eksplisit (tanpa generate/validasi unique — caller
    /// menjamin id belum dipakai). Dipakai update (id lama sudah dihapus).
    fn insert_with_id(&self, id: u64, mut doc: Value, fast: bool) -> KitmapResult<()> {
        ensure_id(&mut doc, id)?;

        let json_bytes = serde_json::to_vec(&doc)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;
        let record = DocRecord {
            id,
            deleted: false,
            json_bytes,
        };
        let encoded = record.encode();

        let (page_id, slot) = self.append_record(&encoded, fast)?;
        let data_offset = pack_offset(page_id.0, slot);

        // Insert ke B+Tree
        {
            let mut tree = self.tree.write();
            tree.insert(&self.storage, id, data_offset)?;
        }

        // Update header
        {
            let mut h = self.header.write();
            h.doc_count += 1;
        }
        self.storage.flush_header(fast)?;

        Ok(())
    }

    /// Append record ke page data aktif (slot-page V2). Kalau page aktif penuh,
    /// alokasi page baru lalu jadikan page aktif. Mengembalikan `(page_id, slot)`.
    fn append_record(&self, encoded: &[u8], fast: bool) -> KitmapResult<(PageId, u32)> {
        // Baca page aktif. Mutasi serialized oleh lifecycle write guard, jadi
        // aman tanpa memegang lock header selama proses (hindari deadlock dengan
        // allocate_page yang mengambil header.write()).
        let mut page_id = self.header.read().active_page;
        if page_id.0 == 0 {
            page_id = self.storage.allocate_page()?;
            self.header.write().active_page = page_id;
        }

        let mut page_buf = [0u8; PAGE_SIZE as usize];
        // Page aktif yang belum pernah dialokasi/ditulis (mis. page 1 di file
        // baru) → anggap page kosong (SlotPage::append menormalkan zero-page).
        let next_page_id = self.header.read().next_page_id;
        if page_id.0 < next_page_id {
            let data = self.storage.read_page(page_id)?;
            page_buf.copy_from_slice(&data[..PAGE_SIZE as usize]);
        }

        if let Some(slot) = SlotPage::append(&mut page_buf, encoded) {
            if fast {
                self.storage.write_page_fast(page_id, &page_buf)?;
            } else {
                self.storage.write_page_buffered(page_id, &page_buf)?;
            }
            return Ok((page_id, slot));
        }

        // Page aktif penuh → alokasi page baru.
        let new_page = self.storage.allocate_page()?;
        self.header.write().active_page = new_page;
        let mut new_buf = [0u8; PAGE_SIZE as usize];
        SlotPage::empty().encode(&mut new_buf);
        let slot = SlotPage::append(&mut new_buf, encoded).ok_or_else(|| {
            KitmapError::Serialize("record lebih besar dari satu page".into())
        })?;
        if fast {
            self.storage.write_page_fast(new_page, &new_buf)?;
        } else {
            self.storage.write_page_buffered(new_page, &new_buf)?;
        }
        Ok((new_page, slot))
    }

    fn extract_or_generate_id(&self, doc: &Value) -> KitmapResult<u64> {
        // Aturan id:
        // - id angka positif (> 0) → dipakai sebagai primary key.
        // - id == 0 (placeholder serde default) → dianggap "belum ada" → auto-generate.
        // - id bukan angka u64 (float/negatif) → error.
        // - tanpa field "id" → auto-generate UUID → hash ke u64.
        if let Some(id_val) = doc.get("id") {
            match id_val {
                Value::Number(n) => match n.as_u64() {
                    Some(0) => {} // placeholder → lanjut ke auto-generate
                    Some(id) => return Ok(id),
                    None => {
                        return Err(KitmapError::KeyError(
                            "id must be a positive integer".into(),
                        ))
                    }
                },
                _ => return Err(KitmapError::KeyError("id must be a number".into())),
            }
        }
        // Auto-generate UUID → hash ke u64
        let uuid = uuid::Uuid::new_v4();
        let hash = u64::from_le_bytes(uuid.as_bytes()[0..8].try_into().unwrap());
        Ok(hash)
    }

    fn validate_unique_id(&self, id: u64) -> KitmapResult<()> {
        let tree = self.tree.read();
        if tree.search(&self.storage, id)?.is_some() {
            Err(KitmapError::KeyError(format!("duplicate id: {id}")))
        } else {
            Ok(())
        }
    }

    /// Validasi doc terhadap skema (no-op bila dibuka tanpa `open_with_schema`).
    fn validate_schema(&self, doc: &Value) -> KitmapResult<()> {
        if let Some(v) = self.validator.as_ref() {
            v.validate(doc)?;
        }
        Ok(())
    }

    // ─── Read ──────────────────────────────────────────────────────────────

    /// Baca document berdasarkan ID.
    pub fn get_by_id(&self, id: u64) -> KitmapResult<Option<Document>> {
        let _guard = self.lifecycle.read();
        self.get_by_id_raw(id)
    }

    fn get_by_id_raw(&self, id: u64) -> KitmapResult<Option<Document>> {
        let tree = self.tree.read();
        let offset = match tree.search(&self.storage, id)? {
            Some(o) => o,
            None => return Ok(None),
        };
        drop(tree);

        let (page_id, slot) = unpack_offset(offset);
        let page_data = self.storage.read_page(PageId(page_id))?;
        let pos = SlotPage::slot_pos(&page_data, slot)
            .ok_or_else(|| KitmapError::Serialize("invalid slot offset".into()))?;
        let (record, _) = DocRecord::decode(&page_data[pos..])?;
        if record.deleted {
            return Ok(None);
        }

        let data: Value = serde_json::from_slice(&record.json_bytes)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;

        Ok(Some(Document { id: record.id, data }))
    }

    // ─── Update ────────────────────────────────────────────────────────────

    /// Update document berdasarkan ID.
    /// Serialized: mutasi ambil write guard (storage rewrite seluruh file).
    pub fn update_by_id(&self, id: u64, patch: Value) -> KitmapResult<bool> {
        let _guard = self.lifecycle.write();
        self.update_by_id_impl(id, patch)
    }

    fn update_by_id_impl(&self, id: u64, patch: Value) -> KitmapResult<bool> {
        let existing = self.get_by_id_raw(id)?.ok_or(KitmapError::DocNotFound(id))?;
        let mut merged = existing.data;
        Self::merge_json(&mut merged, &patch);

        // Primary key tidak boleh diubah lewat update.
        if let Some(v) = merged.get("id")
            && v.as_u64() != Some(id)
        {
            return Err(KitmapError::KeyError(format!(
                "id cannot be changed (doc {id})"
            )));
        }
        ensure_id(&mut merged, id)?;
        self.validate_schema(&merged)?;

        // Hapus yang lama (tombstone + hapus dari tree), insert yang baru
        // dengan id sama (append record baru).
        self.delete_by_id_raw(id)?;
        self.insert_with_id(id, merged, false)?;

        Ok(true)
    }

    /// Update semua document yang match filter.
    pub fn update_by_filter(&self, where_clause: Value, patch: Value) -> KitmapResult<usize> {
        self.update().which(where_clause)?.set(patch).run()
    }

    // ─── Delete ────────────────────────────────────────────────────────────

    /// Hapus document berdasarkan ID.
    /// Serialized: mutasi ambil write guard (storage rewrite seluruh file).
    pub fn delete_by_id(&self, id: u64) -> KitmapResult<bool> {
        let _guard = self.lifecycle.write();
        self.delete_by_id_raw(id)
    }

    fn delete_by_id_raw(&self, id: u64) -> KitmapResult<bool> {
        // Ambil data offset dulu (tombstone per-record, bukan per-page).
        let offset = {
            let tree = self.tree.read();
            tree.search(&self.storage, id)?
        };
        let Some(offset) = offset else {
            return Ok(false);
        };

        // Tombstone record (soft delete, slot tetap stabil).
        self.storage.mark_record_deleted(offset, false)?;

        // Hapus key dari tree.
        {
            let tree = self.tree.write();
            tree.delete(&self.storage, id)?;
        }

        // Update header
        {
            let mut h = self.header.write();
            h.doc_count = h.doc_count.saturating_sub(1);
        }
        self.storage.flush_header(false)?;

        Ok(true)
    }

    /// Hapus semua document yang match filter.
    pub fn delete_by_filter(&self, where_clause: Value) -> KitmapResult<usize> {
        self.delete().which(where_clause)?.run()
    }

    // ─── Query ─────────────────────────────────────────────────────────────

    /// Mulai query builder.
    pub fn query(&self) -> QueryHandle<'_, T> {
        QueryHandle {
            db: self,
            builder: QueryBuilder::new(),
        }
    }

    /// Mulai update builder (filter + set + run).
    pub fn update(&self) -> UpdateHandle<'_, T> {
        UpdateHandle {
            db: self,
            builder: QueryBuilder::new(),
            patch: None,
        }
    }

    /// Mulai delete builder (filter + run).
    pub fn delete(&self) -> DeleteHandle<'_, T> {
        DeleteHandle {
            db: self,
            builder: QueryBuilder::new(),
        }
    }

    /// Hitung semua document.
    pub fn count(&self) -> u64 {
        let _guard = self.lifecycle.read();
        self.header.read().doc_count
    }

    // ─── Compact ───────────────────────────────────────────────────────────

    /// Compact file: hapus deleted docs, reclaim pages, rewrite file.
    /// Eksekusi eksklusif (write guard) — menunggu semua operasi lain selesai.
    pub fn compact(&self) -> KitmapResult<()> {
        let _guard = self.lifecycle.write();
        let all_docs = self.scan_all()?;
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let temp_path = dir.join(format!(".compact.{}.kitmap", std::process::id()));
        let schema_fp = self.header.read().schema_fingerprint;

        // Buat file baru
        let new_db = Kitmap::open(&temp_path)?;
        new_db.header.write().schema_fingerprint = schema_fp;
        for doc in all_docs {
            new_db.insert_impl(doc.data, false)?;
        }

        // Replace file lama
        drop(new_db);
        std::fs::rename(&temp_path, &self.path)?;

        // Reload storage in-place
        self.storage.reload()?;

        // Rebuild B+Tree from new root
        {
            let h = self.header.read();
            let new_tree = BTree::new(h.root_page_id);
            *self.tree.write() = new_tree;
        }

        Ok(())
    }

    // ─── Flush ─────────────────────────────────────────────────────────────

    /// Paksa semua data ke disk.
    /// Serialized: mutasi ambil write guard (storage: pwrite in-place per page).
    pub fn flush(&self) -> KitmapResult<()> {
        let _guard = self.lifecycle.write();
        self.storage.flush_header(false)?;
        Ok(())
    }

    // ─── Export ────────────────────────────────────────────────────────────

    /// Ekspor isi file `.kitmap` **secara lengkap** ke file JSON, disimpan
    /// **sejajar** dengan file `.kitmap` (nama file sama, ekstensi diganti
    /// `.json`): `data/users.kitmap` → `data/users.json`.
    ///
    /// Hasilnya bukan array doc saja, melainkan **dump penuh struktur file**:
    /// - `header` — metadata file (`doc_count`, `root_page_id`,
    ///   `free_page_id`, `next_page_id`, `schema_fingerprint`)
    /// - `btree` — semua page node B+Tree (keys, children untuk internal;
    ///   keys + `data_offsets` untuk leaf)
    /// - `data_pages` — halaman berisi record dokumen (`id`, `deleted`,
    ///   `doc`); doc yang sudah dihapus TETAP diekspor dengan `deleted: true`
    /// - `free_list` — daftar page yang dibebaskan (bisa diklaim kembali)
    ///
    /// Ditulis atomik via `velox::write`. Mengembalikan path file JSON.
    pub fn export_raw(&self) -> KitmapResult<PathBuf> {
        let _guard = self.lifecycle.read();
        let header = self.storage.header();
        let h = header.read();

        let file_path = self.storage.path().to_string_lossy().to_string();
        let version = h.version;
        let page_size = h.page_size;
        let doc_count = h.doc_count;
        let root_page_id = h.root_page_id.0;
        let free_head = h.free_page_id.0;
        let next_page_id = h.next_page_id;
        let schema_fingerprint = h.schema_fingerprint;

        // ─── B+Tree nodes ────────────────────────────────────────────────────
        let tree = BTree::load(&self.storage, h.root_page_id)?;
        let mut nodes = tree.dump_nodes(&self.storage)?;
        nodes.sort_by_key(|(page, _)| page.0);

        let mut btree_pages: Vec<Value> = Vec::with_capacity(nodes.len());
        for (page_id, node) in &nodes {
            btree_pages.push(match node {
                BTreeNode::Internal { keys, children } => json!({
                    "page_id": page_id.0,
                    "type": "internal",
                    "count": keys.len(),
                    "keys": keys,
                    "children": children.iter().map(|c| c.0).collect::<Vec<u64>>(),
                }),
                BTreeNode::Leaf {
                    keys,
                    data_offsets,
                    next_leaf,
                } => json!({
                    "page_id": page_id.0,
                    "type": "leaf",
                    "count": keys.len(),
                    "keys": keys,
                    "data_offsets": data_offsets,
                    "next_leaf": next_leaf.map(|p| p.0),
                }),
            });
        }
        let btree_visited: Vec<u64> = nodes.iter().map(|(p, _)| p.0).collect();

        // ─── Free list ───────────────────────────────────────────────────────
        // Tiap free page menyimpan pointer next_free di 8 byte pertama.
        let mut free_list: Vec<u64> = Vec::new();
        let mut cur = free_head;
        while cur != u64::MAX {
            free_list.push(cur);
            let page = self.storage.read_page(PageId(cur))?;
            cur = u64::from_le_bytes(page[..8].try_into().unwrap());
        }

        // ─── Data pages ──────────────────────────────────────────────────────
        // Page yang bukan node B+Tree dan bukan free-list = page record dokumen.
        // V2: tiap page berisi beberapa record (slot-page).
        let mut data_pages: Vec<Value> = Vec::new();
        for i in 0..next_page_id {
            if btree_visited.contains(&i) || free_list.contains(&i) {
                continue;
            }
            let page_data = match self.storage.read_page(PageId(i)) {
                Ok(d) => d,
                Err(_) => continue,
            };
            if page_data.iter().all(|&b| b == 0) {
                continue;
            }
            let count = SlotPage::decode(&page_data).count();
            for slot in 0..count {
                let Some(pos) = SlotPage::slot_pos(&page_data, slot as u32) else {
                    continue;
                };
                let (record, _) = match DocRecord::decode(&page_data[pos..]) {
                    Ok(r) => r,
                    Err(_) => continue,
                };
                let doc: Value = match serde_json::from_slice(&record.json_bytes) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                data_pages.push(json!({
                    "page_id": i,
                    "slot": slot,
                    "id": record.id,
                    "deleted": record.deleted,
                    "doc": doc,
                }));
            }
        }
        drop(h);

        let dump = json!({
            "format": "kitmap",
            "magic": "KMAP",
            "version": version,
            "page_size": page_size,
            "file": file_path,
            "header": {
                "doc_count": doc_count,
                "root_page_id": root_page_id,
                "free_page_id": free_head,
                "next_page_id": next_page_id,
                "schema_fingerprint": schema_fingerprint,
            },
            "btree": {
                "root_page_id": root_page_id,
                "pages": btree_pages,
            },
            "data_pages": data_pages,
            "free_list": free_list,
        });

        let json = serde_json::to_string_pretty(&dump)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;
        let out = self.path.with_extension("json");
        velox::write(&out, json.as_bytes())?;
        Ok(out)
    }

    // ─── Helpers ───────────────────────────────────────────────────────────

    /// Scan semua document (untuk compact/iter).
    fn scan_all(&self) -> KitmapResult<Vec<Document>> {
        scan_storage(&self.storage)
    }

    /// Merge JSON patch ke doc.
    fn merge_json(doc: &mut Value, patch: &Value) {
        if let (Value::Object(doc_map), Value::Object(patch_map)) = (doc, patch) {
            for (key, val) in patch_map {
                doc_map.insert(key.clone(), val.clone());
            }
        }
    }
}

/// Scan semua document dari storage (dipakai `scan_all` & `open_with_schema`).
/// Melalui B+Tree (range scan) agar tidak ambigu antara page node vs page data.
fn scan_storage(storage: &Storage) -> KitmapResult<Vec<Document>> {
    let mut results = Vec::new();
    let root = storage.header().read().root_page_id;
    let tree = BTree::load(storage, root)?;
    let pairs = tree.range_scan(storage, None, None)?;

    for (_id, offset) in pairs {
        let (page_id, slot) = unpack_offset(offset);
        let page_data = match storage.read_page(PageId(page_id)) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let Some(pos) = SlotPage::slot_pos(&page_data, slot) else {
            continue;
        };
        let (record, _) = match DocRecord::decode(&page_data[pos..]) {
            Ok(r) => r,
            Err(_) => continue,
        };

        if record.deleted {
            continue;
        }

        let data: Value = match serde_json::from_slice(&record.json_bytes) {
            Ok(v) => v,
            Err(_) => continue,
        };

        results.push(Document {
            id: record.id,
            data,
        });
    }

    Ok(results)
}

// ─── Query Handle ─────────────────────────────────────────────────────────────

/// Handle untuk query chaining.
pub struct QueryHandle<'a, T = Value> {
    db: &'a Kitmap<T>,
    builder: QueryBuilder,
}

impl<'a, T> QueryHandle<'a, T> {
    /// Tambah filter dari `json!{}` (return Result karena parse).
    pub fn which(self, clause: Value) -> KitmapResult<Self> {
        Ok(Self {
            builder: self.builder.which(clause)?,
            ..self
        })
    }

    /// Sort ascending by field.
    pub fn sort(self, field: &str) -> Self {
        Self {
            builder: self.builder.sort(field),
            ..self
        }
    }

    /// Sort descending by field.
    pub fn sort_desc(self, field: &str) -> Self {
        Self {
            builder: self.builder.sort_desc(field),
            ..self
        }
    }

    /// Batasi jumlah hasil.
    pub fn limit(self, n: usize) -> Self {
        Self {
            builder: self.builder.limit(n),
            ..self
        }
    }

    /// Kumpulkan hasil ke Vec<Document>.
    pub fn collect(self) -> KitmapResult<Vec<Document>> {
        let _guard = self.db.lifecycle.read();
        self.collect_inner()
    }

    /// Kumpulkan hasil ke `Vec<T>` — deserialize tiap document langsung ke
    /// struct typed (`T: DeserializeOwned`). Field `id` tidak disertakan ke
    /// `T`; untuk id gunakan `collect_ids()`.
    ///
    /// ```rust
    /// use kitmap::prelude::*;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Serialize, Deserialize)]
    /// struct User { name: String, age: u8 }
    ///
    /// let dir = std::env::temp_dir().join("kitmap_doctest_collect_typed");
    /// let _ = std::fs::remove_dir_all(&dir);
    /// let db = Kitmap::open_with_schema::<User>(dir.join("db")).unwrap();
    /// db.insert(User { name: "ali".into(), age: 30 }).unwrap();
    ///
    /// let users: Vec<User> = db.query().which(serde_json::json!({})).unwrap().collect_typed().unwrap();
    /// assert_eq!(users[0].name, "ali");
    /// # let _ = std::fs::remove_dir_all(&dir);
    /// ```
    pub fn collect_typed<U>(self) -> KitmapResult<Vec<U>>
    where
        U: DeserializeOwned,
    {
        let docs = self.collect()?;
        docs.into_iter()
            .map(|d| serde_json::from_value(d.data).map_err(KitmapError::from))
            .collect()
    }

    fn collect_inner(&self) -> KitmapResult<Vec<Document>> {
        let all_docs = self.db.scan_all()?;
        let mut results: Vec<Document> = all_docs
            .into_iter()
            .filter(|d| self.builder.matches(&d.data))
            .collect();

        // Sort
        if let Some(field) = self.builder.sort_field() {
            let desc = self.builder.is_sort_desc();
            results.sort_by(|a, b| {
                let va = a.data.get(field);
                let vb = b.data.get(field);
                match (va, vb) {
                    (Some(Value::Number(a)), Some(Value::Number(b))) => {
                        let cmp = a.as_f64().unwrap_or(0.0)
                            .partial_cmp(&b.as_f64().unwrap_or(0.0))
                            .unwrap_or(std::cmp::Ordering::Equal);
                        if desc { cmp.reverse() } else { cmp }
                    }
                    (Some(Value::String(a)), Some(Value::String(b))) => {
                        let cmp = a.cmp(b);
                        if desc { cmp.reverse() } else { cmp }
                    }
                    _ => std::cmp::Ordering::Equal,
                }
            });
        }

        // Limit
        if let Some(n) = self.builder.limit_value() {
            results.truncate(n);
        }

        Ok(results)
    }

    /// Kumpulkan ID saja.
    pub fn collect_ids(self) -> KitmapResult<Vec<u64>> {
        let _guard = self.db.lifecycle.read();
        Ok(self.collect_inner()?.into_iter().map(|d| d.id).collect())
    }
}

// ─── Update Handle ────────────────────────────────────────────────────────────

/// Handle untuk update chaining: `db.update().which(json!{}).set(patch).run()`.
/// Handle untuk update chaining: `db.update().which(json!{}).set(patch).run()`.
pub struct UpdateHandle<'a, T = Value> {
    db: &'a Kitmap<T>,
    builder: QueryBuilder,
    patch: Option<Value>,
}

impl<'a, T> UpdateHandle<'a, T> {
    /// Tambah filter (return Result karena parse).
    pub fn which(mut self, clause: Value) -> KitmapResult<Self> {
        self.builder = self.builder.which(clause)?;
        Ok(self)
    }

    /// Set patch yang akan di-merge ke semua document yang match.
    pub fn set(mut self, patch: Value) -> Self {
        self.patch = Some(patch);
        self
    }

    /// Jalankan update — merge patch ke semua document yang match.
    /// Return jumlah document yang ter-update.
    pub fn run(self) -> KitmapResult<usize> {
        let _guard = self.db.lifecycle.write();
        let patch = self.patch.ok_or_else(|| {
            KitmapError::QueryError("update requires .set(patch)".into())
        })?;
        let all_docs = self.db.scan_all()?;
        let mut count = 0;
        for doc in all_docs {
            if self.builder.matches(&doc.data) {
                self.db.update_by_id_impl(doc.id, patch.clone())?;
                count += 1;
            }
        }
        Ok(count)
    }
}

// ─── Delete Handle ────────────────────────────────────────────────────────────

/// Handle untuk delete chaining: `db.delete().which(json!{}).run()`.
pub struct DeleteHandle<'a, T = Value> {
    db: &'a Kitmap<T>,
    builder: QueryBuilder,
}

impl<'a, T> DeleteHandle<'a, T> {
    /// Tambah filter (return Result karena parse).
    pub fn which(mut self, clause: Value) -> KitmapResult<Self> {
        self.builder = self.builder.which(clause)?;
        Ok(self)
    }

    /// Jalankan delete — hapus semua document yang match.
    /// Return jumlah document yang terhapus.
    pub fn run(self) -> KitmapResult<usize> {
        let _guard = self.db.lifecycle.write();
        let all_docs = self.db.scan_all()?;
        let mut count = 0;
        for doc in all_docs {
            if self.builder.matches(&doc.data) {
                self.db.delete_by_id_raw(doc.id)?;
                count += 1;
            }
        }
        Ok(count)
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn test_db(name: &str) -> (tempfile::TempDir, Kitmap) {
        let dir = tempdir().unwrap();
        let path = dir.path().join(format!("{name}.kitmap"));
        let db = Kitmap::open(&path).unwrap();
        (dir, db)
    }

    #[test]
    fn query_after_file_deleted_recreates_file() {
        // File .kitmap dihapus saat server berjalan → operasi berikutnya
        // auto-recreate file (kosong-valid) di path yang sama, bukan panic/Err.
        let dir = tempdir().unwrap();
        let path = dir.path().join("fresh.kitmap");
        let db = Kitmap::open(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        let result = db
            .query()
            .which(json!({}))
            .unwrap()
            .collect_typed::<serde_json::Value>();
        assert!(result.is_ok(), "query harus berhasil dengan auto-recreate");
        assert!(path.exists(), "file harus dibuat ulang di path yang sama");
        assert!(result.unwrap().is_empty(), "file baru kosong");
    }

    #[test]
    fn insert_after_file_deleted_recreates_file_and_keeps_ram() {
        // Data di RAM tidak boleh hilang: setelah file dihapus, insert tetap
        // jalan, file ter-recreate, dan data lama (dari cache) tetap terbaca.
        let dir = tempdir().unwrap();
        let path = dir.path().join("keep.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert_eq!(db.count(), 1);

        std::fs::remove_file(&path).unwrap();

        db.insert(json!({"id": 2, "name": "budi"})).unwrap();
        assert_eq!(db.count(), 2);
        assert!(path.exists(), "insert harus membuat ulang file");
        assert_eq!(
            db.get_by_id(1).unwrap().unwrap().data,
            json!({"id": 1, "name": "ali"}),
            "data lama di RAM (cache) tetap dipertahankan"
        );
    }

    #[test]
    fn update_after_file_deleted_recreates_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("upd.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();

        std::fs::remove_file(&path).unwrap();

        db.update_by_id(1, json!({"age": 31})).unwrap();
        assert!(path.exists(), "update harus membuat ulang file");
        assert_eq!(db.get_by_id(1).unwrap().unwrap().data["age"], 31);
    }

    #[test]
    fn create_writes_valid_empty_kitmap_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("created.kitmap");

        let created = Kitmap::create(&path).unwrap();
        assert_eq!(created, path);
        assert!(path.exists(), "create harus menulis file ke disk");

        // File hasil create harus bisa dibuka seperti normal.
        let db = Kitmap::open(&path).unwrap();
        assert_eq!(db.count(), 0);
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert_eq!(db.count(), 1);
    }

    #[test]
    fn create_adds_kitmap_extension_automatically() {
        let dir = tempdir().unwrap();
        let no_ext = dir.path().join("created_noext");
        let with_ext = dir.path().join("created_noext.kitmap");

        let created = Kitmap::create(&no_ext).unwrap();
        assert_eq!(created, with_ext, "ekstensi .kitmap otomatis ditambahkan");
        assert!(with_ext.exists());
        assert!(!no_ext.exists());
    }

    #[test]
    fn create_creates_parent_directories() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a/b/c/created.kitmap");

        let created = Kitmap::create(&path).unwrap();
        assert!(path.exists(), "parent folder harus dibuat otomatis");

        let db = Kitmap::open(&created).unwrap();
        assert_eq!(db.count(), 0);
    }

    #[test]
    fn create_overwrites_existing_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("overwrite.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert_eq!(db.count(), 1);
        drop(db);

        // create menimpa isi file lama → kosong lagi.
        Kitmap::create(&path).unwrap();
        let db2 = Kitmap::open(&path).unwrap();
        assert_eq!(db2.count(), 0, "create harus menimpa file lama menjadi kosong");
    }

    #[test]
    fn create_with_schema_sets_fingerprint_for_fast_open() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct User {
            id: u64,
            name: String,
        }

        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_created.kitmap");

        let created = Kitmap::create_with_schema::<User>(&path).unwrap();
        assert!(path.exists());

        // Buka ulang via open_with_schema → fast path (fingerprint cocok), tanpa scan.
        let db = Kitmap::open_with_schema::<User>(&created).unwrap();
        db.insert(User { id: 1, name: "ali".into() }).unwrap();
        let doc = db.get_by_id(1).unwrap().unwrap();
        assert_eq!(doc.data["name"], "ali");
    }

    #[test]
    fn insert_and_get() {
        let (_dir, db) = test_db("insert_get");
        let id = db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        assert_eq!(id, 1);

        let doc = db.get_by_id(1).unwrap().unwrap();
        assert_eq!(doc.data["name"], "ali");
        assert_eq!(doc.data["age"], 30);
    }

    #[test]
    fn open_adds_kitmap_extension_automatically() {
        let dir = tempdir().unwrap();
        let no_ext = dir.path().join("users_noext");
        let with_ext = dir.path().join("users_noext.kitmap");

        let db = Kitmap::open(&no_ext).unwrap();
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();

        assert!(with_ext.exists(), "file harus dibuat dengan ekstensi .kitmap");
        assert_eq!(db.count(), 1);

        // Buka ulang pakai path apa pun (dengan atau tanpa ekstensi) → file sama.
        let db2 = Kitmap::open(&with_ext).unwrap();
        assert_eq!(db2.count(), 1);
        assert_eq!(db2.get_by_id(1).unwrap().unwrap().data["name"], "ali");
    }

    #[test]
    fn open_keeps_existing_kitmap_extension() {
        let dir = tempdir().unwrap();
        let base = dir.path().join("keep_ext");
        let with_ext = dir.path().join("keep_ext.kitmap");

        let db = Kitmap::open(&with_ext).unwrap();
        db.insert(json!({"id": 1})).unwrap();

        assert!(with_ext.exists(), "file .kitmap harus dibuat");
        assert!(!base.exists(), "tidak boleh menambahkan ekstensi ganda");
        assert!(!dir.path().join("keep_ext.kitmap.kitmap").exists());
        assert_eq!(db.count(), 1);
    }

    #[test]
    fn export_raw_writes_json_next_to_kitmap() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("export_raw.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();

        let out = db.export_raw().unwrap();
        let expected = dir.path().join("export_raw.json");
        assert_eq!(out, expected, "JSON harus sejajar dengan file .kitmap");

        let text = std::fs::read_to_string(&out).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed["format"], "kitmap");
        assert_eq!(parsed["magic"], "KMAP");
        assert_eq!(parsed["header"]["doc_count"], 2);
        let data_pages = parsed["data_pages"].as_array().unwrap();
        assert_eq!(data_pages.len(), 2);
        let names: Vec<&str> = data_pages
            .iter()
            .map(|p| p["doc"]["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"ali"));
        assert!(names.contains(&"budi"));
    }

    #[test]
    fn export_raw_includes_full_structure() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("export_struct.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
        db.insert(User { id: 2, name: "budi".into(), age: 25 }).unwrap();
        db.insert(User { id: 3, name: "cici".into(), age: 22 }).unwrap();

        let out = db.export_raw().unwrap();
        let parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();

        // Header — metadata file lengkap.
        assert_eq!(parsed["version"], 2);
        assert_eq!(parsed["page_size"], 4096);
        assert_eq!(parsed["header"]["doc_count"], 3);
        assert!(parsed["header"]["root_page_id"].is_number());
        assert!(parsed["header"]["free_page_id"].is_number());
        assert!(parsed["header"]["next_page_id"].is_number());
        assert!(parsed["header"]["schema_fingerprint"].is_number());

        // B+Tree — root page (0) harus leaf berisi key 1, 2, 3.
        let pages = parsed["btree"]["pages"].as_array().unwrap();
        assert!(!pages.is_empty());
        let root = pages
            .iter()
            .find(|p| p["page_id"] == 0)
            .expect("root page ada di dump");
        assert_eq!(root["type"], "leaf");
        assert_eq!(root["keys"], serde_json::json!([1u64, 2, 3]));

        // Data pages + free list.
        let data_pages = parsed["data_pages"].as_array().unwrap();
        assert_eq!(data_pages.len(), 3);
        assert!(parsed["free_list"].is_array());
        assert!(parsed["file"].as_str().unwrap().contains("export_struct.kitmap"));
    }

    #[test]
    fn export_raw_marks_deleted_docs_and_works_with_schema() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("export_schema.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
        db.insert_fast(User { id: 2, name: "budi".into(), age: 25 }).unwrap();
        db.delete_by_id(2).unwrap();

        let out = db.export_raw().unwrap();
        assert_eq!(out, dir.path().join("export_schema.json"));

        let parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(parsed["header"]["doc_count"], 1, "doc aktif = 1");

        // Doc terhapus TIDAK dihilangkan — diekspor dengan flag `deleted: true`.
        let data_pages = parsed["data_pages"].as_array().unwrap();
        assert_eq!(data_pages.len(), 2);
        let deleted: Vec<&serde_json::Value> = data_pages
            .iter()
            .filter(|p| p["deleted"] == true)
            .collect();
        assert_eq!(deleted.len(), 1);
        assert_eq!(deleted[0]["id"], 2);
        let active: Vec<&serde_json::Value> = data_pages
            .iter()
            .filter(|p| p["deleted"] == false)
            .collect();
        assert_eq!(active[0]["doc"]["name"], "ali");
    }

    #[test]
    fn open_with_schema_adds_kitmap_extension_automatically() {
        let dir = tempdir().unwrap();
        let no_ext = dir.path().join("schema_noext");
        let with_ext = dir.path().join("schema_noext.kitmap");

        let db = Kitmap::open_with_schema::<User>(&no_ext).unwrap();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();

        assert!(with_ext.exists(), "file harus dibuat dengan ekstensi .kitmap");
        assert_eq!(
            db.header.read().schema_fingerprint,
            schema_fingerprint::<User>()
        );

        let db2 = Kitmap::open_with_schema::<User>(&no_ext).unwrap();
        assert_eq!(db2.count(), 1);
        assert!(!old_path(&with_ext).exists(), "fp sama → fast path");
    }

    #[test]
    fn insert_auto_id() {
        let (_dir, db) = test_db("insert_auto");
        let id = db.insert(json!({"name": "ali"})).unwrap();
        assert!(id > 0);
        assert!(db.get_by_id(id).unwrap().is_some());
    }

    #[test]
    fn insert_fast() {
        let (_dir, db) = test_db("insert_fast");
        let id = db.insert_fast(json!({"id": 100, "name": "budi"})).unwrap();
        assert_eq!(id, 100);
        let doc = db.get_by_id(100).unwrap().unwrap();
        assert_eq!(doc.data["name"], "budi");
    }

    #[test]
    fn duplicate_id_rejected() {
        let (_dir, db) = test_db("dup_id");
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert!(db.insert(json!({"id": 1, "name": "budi"})).is_err());
    }

    #[test]
    fn concurrent_insert_unique_ids() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("concurrent_insert.kitmap");
        let db = Arc::new(Kitmap::open(&path).unwrap());

        let mut handles = Vec::new();
        for t in 0..8u64 {
            let db = db.clone();
            handles.push(std::thread::spawn(move || {
                for i in 0..100u64 {
                    db.insert(json!({"id": t * 100 + i + 1, "t": t})).unwrap();
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(db.count(), 800);
        assert!(db.get_by_id(799).unwrap().is_some());
        assert!(db.get_by_id(1).unwrap().is_some());
    }

    #[test]
    fn concurrent_insert_same_id_only_one_wins() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("concurrent_dup.kitmap");
        let db = Arc::new(Kitmap::open(&path).unwrap());

        let mut handles = Vec::new();
        for _ in 0..8 {
            let db = db.clone();
            handles.push(std::thread::spawn(move || {
                db.insert(json!({"id": 42, "t": "x"})).is_ok()
            }));
        }
        let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        let ok = results.iter().filter(|&&r| r).count();

        assert_eq!(ok, 1, "harusnya cuma satu insert yang sukses, dapat: {ok}");
        assert_eq!(db.count(), 1);
        assert!(db.get_by_id(42).unwrap().is_some());
    }

    #[test]
    fn update_by_id() {
        let (_dir, db) = test_db("update");
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        db.update_by_id(1, json!({"age": 31})).unwrap();

        let doc = db.get_by_id(1).unwrap().unwrap();
        assert_eq!(doc.data["age"], 31);
        assert_eq!(doc.data["name"], "ali"); // preserved
    }

    #[test]
    fn clone_ref_shares_state() {
        let (_dir, db) = test_db("clone_ref");
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();

        let db2 = db.clone_ref();
        assert_eq!(db2.count(), 1);

        db2.insert(json!({"id": 2, "name": "budi"})).unwrap();
        assert_eq!(db.count(), 2);
        assert!(db.get_by_id(2).unwrap().is_some());

        db.update().which(json!({"id": 1})).unwrap().set(json!({"name": "new"})).run().unwrap();
        assert_eq!(db2.get_by_id(1).unwrap().unwrap().data["name"], "new");
    }

    #[test]
    fn delete_by_id() {
        let (_dir, db) = test_db("delete");
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert!(db.delete_by_id(1).unwrap());
        assert!(db.get_by_id(1).unwrap().is_none());
        assert_eq!(db.count(), 0);
    }

    #[test]
    fn query_collect_typed() {
        #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
        struct Person {
            name: String,
            age: u8,
        }

        let _dir = tempdir().unwrap();
        let db: Kitmap<Person> = Kitmap::open_with_schema(_dir.path().join("query_typed")).unwrap();

        db.insert(Person { name: "ali".into(), age: 30 }).unwrap();
        db.insert(Person { name: "budi".into(), age: 25 }).unwrap();

        let people: Vec<Person> = db
            .query()
            .which(json!({}))
            .unwrap()
            .collect_typed()
            .unwrap();
        assert_eq!(people.len(), 2);
        assert!(people.contains(&Person { name: "ali".into(), age: 30 }));

        let filtered: Vec<Person> = db
            .query()
            .which(json!({"age": 25}))
            .unwrap()
            .collect_typed()
            .unwrap();
        assert_eq!(filtered, vec![Person { name: "budi".into(), age: 25 }]);
    }

    #[test]
    fn query_equality() {
        let (_dir, db) = test_db("query_eq");
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();

        let results = db.query()
            .which(json!({"name": "ali"}))
            .unwrap()
            .collect()
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, 1);
    }

    #[test]
    fn query_range() {
        let (_dir, db) = test_db("query_range");
        for i in 1..=10 {
            db.insert(json!({"id": i, "age": i * 10})).unwrap();
        }

        let results = db.query()
            .which(json!({"age": {">": 25, "<=": 50}}))
            .unwrap()
            .collect()
            .unwrap();
        assert_eq!(results.len(), 3); // 30, 40, 50
    }

    #[test]
    fn query_nested_field() {
        let (_dir, db) = test_db("query_nested");
        db.insert(json!({"id": 1, "address": {"city": "jakarta"}})).unwrap();
        db.insert(json!({"id": 2, "address": {"city": "bandung"}})).unwrap();

        let results = db.query()
            .which(json!({"address.city": "jakarta"}))
            .unwrap()
            .collect()
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, 1);
    }

    #[test]
    fn query_sort_and_limit() {
        let (_dir, db) = test_db("query_sort");
        for i in 1..=5 {
            db.insert(json!({"id": i, "age": (6 - i) * 10})).unwrap();
        }

        let results = db.query()
            .sort("age")
            .limit(3)
            .collect()
            .unwrap();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].data["age"], 10);
        assert_eq!(results[2].data["age"], 30);
    }

    #[test]
    fn query_or() {
        let (_dir, db) = test_db("query_or");
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();
        db.insert(json!({"id": 3, "name": "citra", "age": 35})).unwrap();

        let results = db.query()
            .which(json!({
                "$or": [
                    {"name": "ali"},
                    {"age": {">=": 35}}
                ]
            }))
            .unwrap()
            .collect()
            .unwrap();
        assert_eq!(results.len(), 2); // ali + citra
    }

    #[test]
    fn count() {
        let (_dir, db) = test_db("count");
        assert_eq!(db.count(), 0);
        db.insert(json!({"id": 1})).unwrap();
        db.insert(json!({"id": 2})).unwrap();
        assert_eq!(db.count(), 2);
        db.delete_by_id(1).unwrap();
        assert_eq!(db.count(), 1);
    }

    #[test]
    fn delete_by_filter() {
        let (_dir, db) = test_db("delete_filter");
        for i in 1..=10 {
            db.insert(json!({"id": i, "age": i * 10})).unwrap();
        }
        let deleted = db.delete_by_filter(json!({"age": {">": 50}})).unwrap();
        assert_eq!(deleted, 5);
        assert_eq!(db.count(), 5);
    }

    #[test]
    fn update_builder_which() {
        let (_dir, db) = test_db("update_builder");
        for i in 1..=5 {
            db.insert(json!({"id": i, "age": i * 10, "city": "jakarta"})).unwrap();
        }
        db.insert(json!({"id": 6, "age": 10, "city": "bandung"})).unwrap();

        let updated = db.update()
            .which(json!({"age": {">": 20}})).unwrap()
            .set(json!({"city": "surabaya"}))
            .run().unwrap();
        assert_eq!(updated, 3); // id 3,4,5 (age 30,40,50)

        assert_eq!(db.get_by_id(3).unwrap().unwrap().data["city"], "surabaya");
        assert_eq!(db.get_by_id(6).unwrap().unwrap().data["city"], "bandung"); // untouched
    }

    #[test]
    fn update_builder_requires_set() {
        let (_dir, db) = test_db("update_builder_no_set");
        db.insert(json!({"id": 1, "age": 30})).unwrap();
        assert!(db.update().which(json!({"age": {">": 20}})).unwrap().run().is_err());
    }

    #[test]
    fn delete_builder_which() {
        let (_dir, db) = test_db("delete_builder");
        for i in 1..=10 {
            db.insert(json!({"id": i, "age": i * 10})).unwrap();
        }

        let deleted = db.delete()
            .which(json!({"age": {">": 50}})).unwrap()
            .run().unwrap();
        assert_eq!(deleted, 5);
        assert_eq!(db.count(), 5);
        assert!(db.get_by_id(5).unwrap().is_some());  // age 50, tidak match
        assert!(db.get_by_id(6).unwrap().is_none());  // age 60, match
    }

    // ─── Schema (open_with_schema) — typed, error saat compile ──────────────

    #[derive(serde::Serialize, serde::Deserialize)]
    struct User {
        id: u64,
        name: String,
        age: u8,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StrictUser {
        id: u64,
        name: String,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct AutoUser {
        name: String,
        age: u8,
    }

    fn old_path(path: &std::path::Path) -> std::path::PathBuf {
        let mut os = path.as_os_str().to_os_string();
        os.push(".old");
        std::path::PathBuf::from(os)
    }

    #[test]
    fn open_with_schema_creates_new_with_fingerprint() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_new.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        assert_eq!(db.count(), 0);
        assert_eq!(
            db.header.read().schema_fingerprint,
            schema_fingerprint::<User>()
        );
    }

    #[test]
    fn open_with_schema_typed_insert_and_reopen() {
        // `db.insert(User { .. })` — field salah/missing/ekstra TIDAK bisa di-compile.
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_typed.kitmap");
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
            db.insert_fast(User { id: 2, name: "budi".into(), age: 25 }).unwrap();
            assert_eq!(db.count(), 2);
        }
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            assert_eq!(db.count(), 2);
            let doc = db.get_by_id(1).unwrap().unwrap();
            assert_eq!(doc.data["name"], "ali");
            assert_eq!(doc.data["id"].as_u64(), Some(1));
            assert!(!old_path(&path).exists(), "fp sama → fast path, tanpa migrasi");
        }
    }

    #[test]
    fn open_with_schema_typed_insert_auto_id() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_auto.kitmap");
        let db = Kitmap::open_with_schema::<AutoUser>(&path).unwrap();
        let id = db.insert(AutoUser { name: "ali".into(), age: 30 }).unwrap();
        let doc = db.get_by_id(id).unwrap().unwrap();
        assert_eq!(doc.data["id"].as_u64(), Some(id));
        assert_eq!(doc.data["name"], "ali");
    }

    #[test]
    fn open_with_schema_update_violation_rejected() {
        // Update menerima patch Value (parsial) → doc hasil merge divalidasi runtime.
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_update.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();

        let r = db.update_by_id(1, json!({"age": "banyak"})); // age harus angka
        assert!(matches!(r, Err(KitmapError::Schema(_))));
        let r2 = db.update()
            .which(json!({"id": 1})).unwrap()
            .set(json!({"name": 5})) // name harus string
            .run();
        assert!(matches!(r2, Err(KitmapError::Schema(_))));
        // Doc lama tidak berubah
        assert_eq!(db.get_by_id(1).unwrap().unwrap().data["age"], 30);
    }

    #[test]
    fn open_with_schema_update_rejects_id_change() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_id_change.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();

        let r = db.update_by_id(1, json!({"id": 99}));
        assert!(matches!(r, Err(KitmapError::KeyError(_))));
        assert!(db.get_by_id(1).unwrap().is_some(), "doc lama tetap ada");
        assert!(db.get_by_id(99).unwrap().is_none(), "tidak pindah id");
    }

    #[test]
    fn legacy_untyped_file_with_conforming_docs_adopted() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy_adopt.kitmap");
        {
            // User tanpa deny_unknown_fields → doc dengan field ekstra "note" tetap konform.
            let db = Kitmap::open(&path).unwrap();
            db.insert(json!({"id": 1, "name": "ali", "age": 30, "note": "x"}))
                .unwrap();
        }
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            assert_eq!(db.count(), 1, "file sesuai → biarkan, data utuh");
            assert!(!old_path(&path).exists(), "tidak boleh migrasi");
            assert_eq!(
                db.header.read().schema_fingerprint,
                schema_fingerprint::<User>()
            );
        }
    }

    #[test]
    fn legacy_file_with_nonconforming_docs_migrates_to_old() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy_migrate.kitmap");
        {
            let db = Kitmap::open(&path).unwrap();
            db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        }
        {
            // StrictUser deny_unknown_fields → field "age" ekstra → tidak konform → migrasi.
            let db = Kitmap::open_with_schema::<StrictUser>(&path).unwrap();
            assert_eq!(db.count(), 0, "file baru harus kosong");
        }
        assert!(old_path(&path).exists(), "file lama harus jadi .old");
    }

    #[test]
    fn open_with_schema_invalid_file_migrates_to_old() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("invalid.kitmap");
        std::fs::write(&path, b"this is not a kitmap file at all").unwrap();

        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        assert_eq!(db.count(), 0);
        assert!(old_path(&path).exists());
    }

    #[test]
    fn open_with_schema_then_plain_open_still_works() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_plain.kitmap");
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
        }
        {
            // Tanpa skema → tetap bisa dibuka & dibaca (free-form).
            let db = Kitmap::open(&path).unwrap();
            assert_eq!(db.count(), 1);
            assert_eq!(db.get_by_id(1).unwrap().unwrap().data["name"], "ali");
        }
    }

    #[test]
    fn insert_auto_id_injects_id_field() {
        let (_dir, db) = test_db("auto_id_inject");
        let id = db.insert(json!({"name": "ali"})).unwrap();
        let doc = db.get_by_id(id).unwrap().unwrap();
        assert_eq!(doc.data["id"].as_u64(), Some(id));
    }

    #[test]
    fn insert_id_zero_auto_generates() {
        // id: 0 = placeholder (serde default) → harus auto-generate, bukan tersimpan 0.
        let (_dir, db) = test_db("auto_id_zero");
        let id = db.insert(json!({"id": 0, "name": "ali"})).unwrap();
        assert!(id > 0, "id 0 harus auto-generate, dapat {id}");
        let doc = db.get_by_id(id).unwrap().unwrap();
        assert_eq!(doc.data["id"].as_u64(), Some(id));
        assert_eq!(doc.data["name"], "ali");
        assert_eq!(db.count(), 1);

        // id eksplisit positif tetap dipakai.
        let id2 = db.insert(json!({"id": 42, "name": "budi"})).unwrap();
        assert_eq!(id2, 42);
    }

    #[test]
    fn update_rejects_id_change() {
        let (_dir, db) = test_db("update_id_change");
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();

        let r = db.update_by_id(1, json!({"id": 99}));
        assert!(matches!(r, Err(KitmapError::KeyError(_))));
        assert!(db.get_by_id(1).unwrap().is_some(), "doc lama tetap ada");
        assert!(db.get_by_id(99).unwrap().is_none(), "tidak pindah id");
    }

    #[test]
    fn clone_ref_shares_validator() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_clone.kitmap");
        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        let db2 = db.clone_ref();
        db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();

        // Validator di-share → update via db2 yang melanggar skema tetap ditolak.
        let r = db2.update_by_id(1, json!({"age": "banyak"}));
        assert!(matches!(r, Err(KitmapError::Schema(_))));
        assert_eq!(db.get_by_id(1).unwrap().unwrap().data["age"], 30);
    }

    #[test]
    fn compact_preserves_fingerprint() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_compact.kitmap");
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            db.insert(User { id: 1, name: "ali".into(), age: 30 }).unwrap();
            db.insert(User { id: 2, name: "budi".into(), age: 25 }).unwrap();
            db.delete_by_id(2).unwrap();
            db.compact().unwrap();
        }
        {
            let db = Kitmap::open_with_schema::<User>(&path).unwrap();
            assert_eq!(db.count(), 1, "compact tidak kehilangan doc");
            assert_eq!(
                db.header.read().schema_fingerprint,
                schema_fingerprint::<User>()
            );
            assert!(!old_path(&path).exists());
        }
    }

    #[test]
    fn packed_records_share_page_small_file() {
        // V2: beberapa record dikemas per page — file 7 doc kecil harus jauh
        // lebih ringan dari 1-record-per-page (sebelumnya ~17KB).
        let dir = tempdir().unwrap();
        let path = dir.path().join("packed.kitmap");
        let db = Kitmap::open(&path).unwrap();
        for i in 1..=7 {
            db.insert(json!({"id": i, "name": format!("user{i}"), "age": 20 + i}))
                .unwrap();
        }
        assert_eq!(db.count(), 7);

        // Semua record ada + isi benar (roundtrip).
        for i in 1..=7u64 {
            let doc = db.get_by_id(i).unwrap().expect("doc ada");
            assert_eq!(doc.data["name"], json!(format!("user{i}")));
        }

        let size = std::fs::metadata(&path).unwrap().len();
        assert!(
            size < 10_000,
            "7 doc kecil harus muat < 10KB, dapat {size} bytes"
        );

        // Semua record dalam SATU page data (selain root btree).
        let next_page = db.header.read().next_page_id;
        assert_eq!(next_page, 2, "hanya 1 page data yang dipakai: {next_page}");
    }

    #[test]
    fn update_rewrites_record_without_page_bloat() {
        // Update = tombstone + append; page yang sama harus dipakai lagi,
        // bukan alokasi page baru per update.
        let dir = tempdir().unwrap();
        let path = dir.path().join("packed_update.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.insert(json!({"id": 1, "name": "a", "age": 1})).unwrap();
        db.insert(json!({"id": 2, "name": "b", "age": 2})).unwrap();
        db.insert(json!({"id": 3, "name": "c", "age": 3})).unwrap();

        for _ in 0..5 {
            db.update_by_id(1, json!({"age": 99})).unwrap();
        }

        assert_eq!(db.count(), 3);
        let doc = db.get_by_id(1).unwrap().unwrap();
        assert_eq!(doc.data["age"], 99);
        assert_eq!(db.header.read().next_page_id, 2, "update memakai page yang sama");
    }
}
