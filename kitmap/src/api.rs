//! API utama: Kitmap struct + insert/update/delete/query/compact.

use std::collections::HashMap;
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
    DocRecord, Header, PageId, SlotPage, HEADER_SIZE, pack_offset, unpack_offset,
};
use crate::query::QueryBuilder;
use crate::sindex::{encode_key, SIndex};
use crate::storage::{Storage, StorageOptions};

// ─── KitmapOptions ────────────────────────────────────────────────────────────

/// Opsi pembukaan `Kitmap` — batas RAM cache, cross-process lock, dan index
/// sekunder (dibangun saat open bila tersedia).
#[derive(Debug, Clone)]
pub struct KitmapOptions {
    /// Batas total RAM cache (page index + blok cold payload) dalam byte.
    /// `None` = tanpa batas (perilaku lama: semua data di-RAM).
    pub cache_limit_bytes: Option<usize>,
    /// Ambil exclusive lock (`{path}.kitlock`) saat buka — mencegah dua proses
    /// membuka file yang sama bersamaan. `true` = default.
    pub lock: bool,
    /// Field yang di-index sekunder (ordered B+Tree persisten) saat open.
    pub indexes: Vec<String>,
}

impl Default for KitmapOptions {
    fn default() -> Self {
        Self {
            cache_limit_bytes: None,
            lock: true,
            indexes: Vec::new(),
        }
    }
}

impl KitmapOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builder: tambahkan field yang ikut di-index sekunder saat open/create.
    pub fn with_index(mut self, field: impl Into<String>) -> Self {
        self.indexes.push(field.into());
        self
    }

    /// Builder: set batas RAM cache (byte). Default `None` = tanpa batas.
    pub fn with_cache_limit_bytes(mut self, bytes: usize) -> Self {
        self.cache_limit_bytes = Some(bytes);
        self
    }

    /// Builder: set apakah sidecar cross-process lock `{path}.kitlock`
    /// diambil saat buka. Default `true`.
    pub fn with_lock(mut self, lock: bool) -> Self {
        self.lock = lock;
        self
    }
}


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
    /// Opsi buka (batas cache, lock, index sekunder) — dipakai compact.
    options: KitmapOptions,
    /// Index sekunder: `field → root_page` B+Tree. State in-memory — disinkron
    /// saat open (catalog), create_index, dan compact. Maintenance insert/
    /// update/delete membaca map ini (bukan catalog dari disk).
    indexes: RwLock<HashMap<String, PageId>>,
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

/// Info lengkap store — hasil [`Kitmap::info`].
#[derive(Debug, Clone, Serialize)]
pub struct StoreInfo {
    /// Path file `.kitmap` (dengan ekstensi).
    pub path: String,
    /// Ukuran file di disk dalam byte.
    pub file_size: u64,
    /// Isi header format V3.
    pub header: HeaderInfo,
    /// Index sekunder yang aktif (urut alfabet per field).
    pub indexes: Vec<IndexInfo>,
    /// Batas RAM cache (byte) dari opsi pembukaan. `None` = tanpa batas.
    pub cache_limit_bytes: Option<usize>,
    /// Apakah sidecar lock `{path}.kitlock` diambil saat buka.
    pub lock: bool,
}

/// Field-field metadata header `.kitmap` (format V3, 128 byte).
#[derive(Debug, Clone, Serialize)]
pub struct HeaderInfo {
    /// Versi format file (harus `== VERSION`).
    pub version: u32,
    /// Ukuran page dalam byte.
    pub page_size: u32,
    /// Jumlah document aktif.
    pub doc_count: u64,
    /// Page akar B+Tree primary key.
    pub root_page_id: u64,
    /// Kepala free-list (`u64::MAX` = kosong).
    pub free_page_id: u64,
    /// Index page berikutnya yang akan dialokasi.
    pub next_page_id: u64,
    /// Sidik jari skema (`type_name::<T>()` via `open_with_schema`); `0` = tanpa skema.
    pub schema_fingerprint: u64,
    /// Data page aktif (hot slot) — tempat append record baru.
    pub active_data_page: u64,
    /// Data page berikutnya yang akan dialokasi.
    pub next_data_page_id: u64,
    /// Offset byte awal cold region (setelah index + slack reserve).
    pub cold_start_offset: u64,
    /// Offset byte hot slot (4KB uncompressed).
    pub hot_slot_offset: u64,
    /// Root page catalog index sekunder (page type 2); `0` = tanpa index.
    pub secondary_root: u64,
}

/// Satu index sekunder yang aktif.
#[derive(Debug, Clone, Serialize)]
pub struct IndexInfo {
    /// Field yang di-index.
    pub field: String,
    /// Root page B+Tree sekunder.
    pub root_page_id: u64,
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

/// Pre-register index sekunder kosong (root page + catalog entry) untuk field
/// yang diminta `options.indexes` pada file baru hasil `create*`. File masih
/// kosong (tanpa doc) — index cukup berupa root page kosong di catalog;
/// maintenance mengisinya saat insert berikutnya. Handle storage dibuka singkat
/// lalu ditutup (sidecar lock dilepas otomatis via `Drop`).
fn pre_register_indexes(path: &Path, options: &KitmapOptions) -> KitmapResult<()> {
    if options.indexes.is_empty() {
        return Ok(());
    }
    let so = StorageOptions {
        cache_limit_bytes: options.cache_limit_bytes,
        lock: options.lock,
    };
    let storage = Storage::open_opt(path, so)?;
    let existing = crate::sindex::catalog_map(&storage)?;
    let mut seen = std::collections::HashSet::new();
    for field in &options.indexes {
        if !seen.insert(field.clone()) || existing.contains_key(field) {
            continue;
        }
        let root = storage.allocate_page()?;
        crate::sindex::catalog_set(&storage, field, root)?;
    }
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

    /// Buat file `.kitmap` kosong free-form dengan opsi — tanpa membukanya.
    ///
    /// Sama seperti [`Kitmap::create`], tapi opsi [`KitmapOptions`] dihormati:
    /// field di `options.indexes` di-**pre-register** sebagai index sekunder
    /// kosong di catalog file, sehingga `open` nanti (dengan opsi apa pun)
    /// langsung memakainya. **Overwrite** bila file sudah ada.
    ///
    /// ```rust,no_run
    /// use kitmap::prelude::*;
    /// let path = Kitmap::create_opt("data/users", KitmapOptions::new().with_index("name")).unwrap();
    /// let db = Kitmap::open(path).unwrap();
    /// ```
    pub fn create_opt(path: impl AsRef<Path>, options: KitmapOptions) -> KitmapResult<PathBuf> {
        let p = ensure_kitmap_ext(path.as_ref());
        Storage::create(&p, 0)?;
        pre_register_indexes(&p, &options)?;
        Ok(p)
    }

    /// Buat file `.kitmap` kosong untuk skema `T` dengan opsi — tanpa membukanya.
    ///
    /// Sama seperti [`Kitmap::create_with_schema`], tapi opsi [`KitmapOptions`]
    /// dihormati: field di `options.indexes` di-**pre-register** sebagai index
    /// sekunder kosong di catalog file, sehingga `open` nanti (dengan opsi apa
    /// pun) langsung memakainya. **Overwrite** bila file sudah ada.
    ///
    /// ```rust,no_run
    /// use kitmap::prelude::*;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Serialize, Deserialize)]
    /// struct User { id: u64, name: String }
    ///
    /// let path = Kitmap::create_with_schema_opt::<User>(
    ///     "data/users",
    ///     KitmapOptions::new().with_index("name"),
    /// ).unwrap();
    /// let db = Kitmap::open_with_schema::<User>(path).unwrap();
    /// ```
    pub fn create_with_schema_opt<T>(
        path: impl AsRef<Path>,
        options: KitmapOptions,
    ) -> KitmapResult<PathBuf>
    where
        T: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        let p = ensure_kitmap_ext(path.as_ref());
        Storage::create(&p, schema_fingerprint::<T>())?;
        pre_register_indexes(&p, &options)?;
        Ok(p)
    }

    /// Buka atau buat file `.kitmap` tanpa skema (free-form document).
    ///
    /// Ekstensi `.kitmap` **otomatis ditambahkan** bila path belum memilikinya —
    /// `open("data/users")` membuka `data/users.kitmap`.
    pub fn open(path: impl AsRef<Path>) -> KitmapResult<Kitmap<Value>> {
        Self::open_opt(path, KitmapOptions::default())
    }

    /// Buka atau buat file `.kitmap` tanpa skema dengan opsi khusus
    /// ([`KitmapOptions`]: batas cache RAM, lock, index sekunder).
    pub fn open_opt(path: impl AsRef<Path>, options: KitmapOptions) -> KitmapResult<Kitmap<Value>> {
        let p = ensure_kitmap_ext(path.as_ref());
        let so = StorageOptions {
            cache_limit_bytes: options.cache_limit_bytes,
            lock: options.lock,
        };
        let storage = match Storage::open_opt(&p, so) {
            Ok(s) => Arc::new(s),
            Err(KitmapError::AlreadyLocked) => return Err(KitmapError::AlreadyLocked),
            Err(e) => {
                // File ada tapi bukan kitmap valid / versi lama (V1) → drop:
                // migrasi ke `.old` lalu buat file baru (konsisten dengan
                // open_with_schema). User memilih tanpa migrasi data lama.
                if p.exists() {
                    migrate_to_old(&p)?;
                    Arc::new(Storage::open_opt(&p, so)?)
                } else {
                    return Err(e);
                }
            }
        };
        Kitmap::<Value>::assemble(p, storage, None, options)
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
        Self::open_with_schema_opt(path, KitmapOptions::default())
    }

    /// Buka file `.kitmap` dengan skema struct `T` + opsi khusus
    /// ([`KitmapOptions`]: batas cache RAM, lock, index sekunder).
    pub fn open_with_schema_opt<T>(
        path: impl AsRef<Path>,
        options: KitmapOptions,
    ) -> KitmapResult<Kitmap<T>>
    where
        T: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        let p = ensure_kitmap_ext(path.as_ref());
        let fp = schema_fingerprint::<T>();
        let validator: Arc<dyn SchemaValidator> = Arc::new(SerdeValidator::<T>(PhantomData));
        let so = StorageOptions {
            cache_limit_bytes: options.cache_limit_bytes,
            lock: options.lock,
        };

        // Cek keberadaan SEBELUM Storage::open (yang otomatis membuat file baru).
        let exists = p.exists();

        if !exists {
            let storage = Arc::new(Storage::open_opt(&p, so)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator), options);
        }

        // File existing.
        // File terlalu kecil untuk menjadi kitmap valid (mis. artefak/garbage)
        // → dianggap tidak sesuai, migrasi dulu sebelum Storage::open menimpa.
        if let Ok(meta) = std::fs::metadata(&p)
            && meta.len() < HEADER_SIZE
        {
            migrate_to_old(&p)?;
            let storage = Arc::new(Storage::open_opt(&p, so)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator), options);
        }

        let storage = match Storage::open_opt(&p, so) {
            Ok(s) => Arc::new(s),
            Err(KitmapError::AlreadyLocked) => return Err(KitmapError::AlreadyLocked),
            Err(e) => {
                // File ada tapi bukan kitmap valid → tidak sesuai → migrasi.
                if p.exists() {
                    migrate_to_old(&p)?;
                    let storage = Arc::new(Storage::open_opt(&p, so)?);
                    storage.header().write().schema_fingerprint = fp;
                    storage.flush_header(false)?;
                    return Kitmap::<T>::assemble(p, storage, Some(validator), options);
                }
                return Err(e);
            }
        };

        // Fast path: fingerprint sama → file sudah mengikuti skema ini.
        let stored = storage.header().read().schema_fingerprint;
        if stored == fp {
            return Kitmap::<T>::assemble(p, storage, Some(validator), options);
        }

        // Mismatch / legacy: scan semua doc, cek konformitas.
        let docs = scan_storage(&storage)?;
        let conforms = docs.iter().all(|d| validator.validate(&d.data).is_ok());

        if !conforms {
            drop(storage);
            migrate_to_old(&p)?;
            let storage = Arc::new(Storage::open_opt(&p, so)?);
            storage.header().write().schema_fingerprint = fp;
            storage.flush_header(false)?;
            return Kitmap::<T>::assemble(p, storage, Some(validator), options);
        }

        // Adopt: semua doc sesuai → catat fingerprint, biarkan file.
        storage.header().write().schema_fingerprint = fp;
        storage.flush_header(false)?;
        Kitmap::<T>::assemble(p, storage, Some(validator), options)
    }
}

impl<T> Kitmap<T> {
    /// Bangun `Kitmap` dari komponen yang sudah siap.
    fn assemble(
        path: PathBuf,
        storage: Arc<Storage>,
        validator: Option<Arc<dyn SchemaValidator>>,
        options: KitmapOptions,
    ) -> KitmapResult<Kitmap<T>> {
        let header = storage.header().clone();
        let h = header.read();
        let tree = BTree::new(h.root_page_id);
        drop(h);

        // Index sekunder: muat dari catalog, lalu bangun index yang diminta
        // opsi (`options.indexes`) tapi belum ada di file.
        let mut indexes = crate::sindex::catalog_map(&storage)?;
        let to_build: Vec<String> = options
            .indexes
            .iter()
            .filter(|f| !indexes.contains_key(*f))
            .cloned()
            .collect();
        if !to_build.is_empty() {
            let docs = scan_storage_with_offsets(&storage)?;
            let mut built: std::collections::HashSet<String> = std::collections::HashSet::new();
            for field in &to_build {
                if !built.insert(field.clone()) {
                    continue;
                }
                let root = storage.allocate_page()?;
                let mut itree = SIndex::new(root);
                for (_id, offset, data) in &docs {
                    if let Some(v) = data.get(field)
                        && let Some(key) = encode_key(v)
                    {
                        itree.insert(&storage, &key, *offset)?;
                    }
                }
                crate::sindex::catalog_set(&storage, field, itree.root())?;
                indexes.insert(field.clone(), itree.root());
            }
        }

        Ok(Self {
            path,
            storage,
            header,
            tree: Arc::new(RwLock::new(tree)),
            lifecycle: Arc::new(RwLock::new(())),
            validator,
            options,
            indexes: RwLock::new(indexes),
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
            options: self.options.clone(),
            indexes: RwLock::new(self.indexes.read().clone()),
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

        // Auto-compact bila index region nyaris menabrak cold region (V3).
        self.ensure_index_space()?;

        // Append ke hot slot (V3: page data aktif uncompressed; bila penuh
        // di-seal + dikompres ke cold region oleh storage).
        let (page_id, slot) = self.storage.append_hot(&encoded, fast)?;
        let data_offset = pack_offset(page_id.0, slot);

        // Insert ke B+Tree
        {
            let mut tree = self.tree.write();
            tree.insert(&self.storage, id, data_offset)?;
        }

        // Index sekunder: tambahkan entry field yang di-index (bila ada di doc).
        self.index_insert(&doc, data_offset)?;

        // Update header
        {
            let mut h = self.header.write();
            h.doc_count += 1;
        }
        self.storage.flush_header(fast)?;

        Ok(())
    }

    /// Auto-compact bila index region (fixed 4KB, tumbuh ke kanan) tinggal
    /// sedikit lagi menabrak cold region (append di ujung file). Menjaga
    /// invariant V3: index dan cold region tidak pernah saling menimpa.
    fn ensure_index_space(&self) -> KitmapResult<()> {
        if self.storage.index_space_exhausted() {
            self.compact_internal()?;
        }
        Ok(())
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
        let page_data = self.storage.read_data_page(PageId(page_id))?;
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

        // Ambil doc lama SEBELUM tombstone (nilai field di-index untuk cleanup).
        let old_doc = self.get_by_id_raw(id)?;

        // Tombstone record (soft delete, slot tetap stabil).
        self.storage.mark_record_deleted(offset, false)?;

        // Hapus key dari tree.
        {
            let tree = self.tree.write();
            tree.delete(&self.storage, id)?;
        }

        // Index sekunder: hapus entry doc yang dihapus.
        if let Some(doc) = old_doc {
            self.index_delete(&doc.data, offset)?;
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

    /// Ambil info lengkap store: isi header format V3, ukuran file, index
    /// sekunder yang aktif, dan opsi pembukaan (cache/lock). Berguna untuk
    /// diagnosis & instrumentasi.
    ///
    /// ```rust,no_run
    /// use kitmap::prelude::*;
    /// let db = Kitmap::open("data/users").unwrap();
    /// let info = db.info().unwrap();
    /// println!("{:?}", info.header);
    /// println!("indexes: {:?}", info.indexes.iter().map(|i| &i.field).collect::<Vec<_>>());
    /// ```
    pub fn info(&self) -> KitmapResult<StoreInfo> {
        let _guard = self.lifecycle.read();
        let h = self.header.read();
        let header = HeaderInfo {
            version: h.version,
            page_size: h.page_size,
            doc_count: h.doc_count,
            root_page_id: h.root_page_id.0,
            free_page_id: h.free_page_id.0,
            next_page_id: h.next_page_id,
            schema_fingerprint: h.schema_fingerprint,
            active_data_page: h.active_data_page.0,
            next_data_page_id: h.next_data_page_id,
            cold_start_offset: h.cold_start_offset,
            hot_slot_offset: h.hot_slot_offset,
            secondary_root: h.secondary_root.0,
        };
        drop(h);

        let mut indexes: Vec<IndexInfo> = self
            .indexes
            .read()
            .iter()
            .map(|(field, root)| IndexInfo {
                field: field.clone(),
                root_page_id: root.0,
            })
            .collect();
        indexes.sort_by(|a, b| a.field.cmp(&b.field));

        let file_size = std::fs::metadata(&self.path)
            .map(|m| m.len())
            .unwrap_or(0);

        Ok(StoreInfo {
            path: self.path.to_string_lossy().into_owned(),
            file_size,
            header,
            indexes,
            cache_limit_bytes: self.options.cache_limit_bytes,
            lock: self.options.lock,
        })
    }

    // ─── Compact ───────────────────────────────────────────────────────────

    /// Compact file: hapus deleted docs, reclaim pages (termasuk dead space
    /// blok cold), rewrite file. Eksekusi eksklusif (write guard).
    pub fn compact(&self) -> KitmapResult<()> {
        let _guard = self.lifecycle.write();
        self.compact_internal()
    }

    /// Implementasi compact tanpa lifecycle guard — dipanggil dari [`Kitmap::compact`]
    /// (guard dipegang caller) maupun auto-compact di [`Kitmap::ensure_index_space`]
    /// (guard write sudah dipegang oleh insert/update/delete).
    fn compact_internal(&self) -> KitmapResult<()> {
        let all_docs = self.scan_all()?;
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let temp_path = dir.join(format!(".compact.{}.kitmap", std::process::id()));
        let schema_fp = self.header.read().schema_fingerprint;

        // Bersihkan temp lama (bila ada dari compact sebelumnya yang gagal),
        // termasuk sidecar lock-nya.
        let _ = std::fs::remove_file(&temp_path);
        let _ = std::fs::remove_file(temp_path.with_extension("kitlock"));

        // Buat file baru — temp ini privat (fresh, hanya dipakai proses ini),
        // jadi buka dengan `lock: false` agar tidak membuat sidecar `.kitlock`.
        let no_lock = KitmapOptions {
            lock: false,
            ..KitmapOptions::default()
        };
        let new_db = Kitmap::open_opt(&temp_path, no_lock)?;
        new_db.header.write().schema_fingerprint = schema_fp;
        for doc in all_docs {
            new_db.insert_impl(doc.data, false)?;
        }
        // Persist header (penting untuk db kosong — insert tidak pernah flush).
        new_db.storage.flush_header(false)?;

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

        // Rebuild secondary index (roots baru di file hasil compact).
        let fields: Vec<String> = self.indexes.read().keys().cloned().collect();
        if !fields.is_empty() {
            let docs = scan_storage_with_offsets(&self.storage)?;
            let mut new_indexes = std::collections::HashMap::new();
            for field in fields {
                let root = self.storage.allocate_page()?;
                let mut itree = SIndex::new(root);
                for (_id, offset, data) in &docs {
                    if let Some(v) = data.get(&field)
                        && let Some(key) = encode_key(v)
                    {
                        itree.insert(&self.storage, &key, *offset)?;
                    }
                }
                crate::sindex::catalog_set(&self.storage, &field, itree.root())?;
                new_indexes.insert(field, itree.root());
            }
            *self.indexes.write() = new_indexes;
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
        let next_data_page_id = h.next_data_page_id;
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
        let btree_pages = btree_pages;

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
        // V3: data page id terpisah dari index page id. Page aktif dibaca dari
        // hot slot; page sealed didekompres dari blok cold (read_data_page).
        let mut data_pages: Vec<Value> = Vec::new();
        for i in 1..next_data_page_id {
            let page_data = match self.storage.read_data_page(PageId(i)) {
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
                "next_data_page_id": next_data_page_id,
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

    // ─── Index Sekunder ─────────────────────────────────────────────────────

    /// Insert doc ke semua index sekunder (field yang ada di doc).
    fn index_insert(&self, doc: &Value, data_offset: u32) -> KitmapResult<()> {
        let idx = self.indexes.read();
        if idx.is_empty() {
            return Ok(());
        }
        for (field, root) in idx.iter() {
            if let Some(v) = doc.get(field)
                && let Some(key) = encode_key(v)
            {
                let mut tree = SIndex::new(*root);
                tree.insert(&self.storage, &key, data_offset)?;
            }
        }
        Ok(())
    }

    /// Hapus doc dari semua index sekunder (field yang ada di doc).
    fn index_delete(&self, doc: &Value, data_offset: u32) -> KitmapResult<()> {
        let idx = self.indexes.read();
        if idx.is_empty() {
            return Ok(());
        }
        for (field, root) in idx.iter() {
            if let Some(v) = doc.get(field)
                && let Some(key) = encode_key(v)
            {
                let tree = SIndex::new(*root);
                tree.delete(&self.storage, &key, data_offset)?;
            }
        }
        Ok(())
    }

    /// Baca satu document langsung dari `data_offset` (dipakai query via index).
    fn read_doc_at(&self, offset: u32) -> KitmapResult<Option<Document>> {
        let (page_id, slot) = unpack_offset(offset);
        let page_data = self.storage.read_data_page(PageId(page_id))?;
        let pos = SlotPage::slot_pos(&page_data, slot)
            .ok_or_else(|| KitmapError::Serialize("invalid slot offset".into()))?;
        let (record, _) = DocRecord::decode(&page_data[pos..])?;
        if record.deleted {
            return Ok(None);
        }
        let data: Value = serde_json::from_slice(&record.json_bytes)
            .map_err(|e| KitmapError::Serialize(e.to_string()))?;
        Ok(Some(Document {
            id: record.id,
            data,
        }))
    }

    /// Doc kandidat untuk filter: via secondary index bila memungkinkan
    /// (tanpa full-scan), fallback `scan_all` bila filter tidak memakai index.
    fn docs_for_filter(&self, builder: &QueryBuilder) -> KitmapResult<Vec<Document>> {
        let candidate_offsets = match builder.combined_filter() {
            Some(f) => f.candidate_offsets(&self.storage)?,
            None => None,
        };
        match candidate_offsets {
            Some(offsets) => {
                let mut out = Vec::with_capacity(offsets.len());
                for off in offsets {
                    if let Some(d) = self.read_doc_at(off)? {
                        out.push(d);
                    }
                }
                Ok(out)
            }
            None => self.scan_all(),
        }
    }

    /// Buat index sekunder untuk `field` — bangun dari semua document saat ini.
    /// Idempoten: index yang sudah ada tidak dibuat ulang.
    pub fn create_index(&self, field: &str) -> KitmapResult<()> {
        let _guard = self.lifecycle.write();
        if self.indexes.read().contains_key(field) {
            return Ok(());
        }
        let root = self.storage.allocate_page()?;
        let mut tree = SIndex::new(root);
        let docs = scan_storage_with_offsets(&self.storage)?;
        for (_id, offset, data) in &docs {
            if let Some(v) = data.get(field)
                && let Some(key) = encode_key(v)
            {
                tree.insert(&self.storage, &key, *offset)?;
            }
        }
        crate::sindex::catalog_set(&self.storage, field, tree.root())?;
        self.indexes.write().insert(field.to_string(), tree.root());
        Ok(())
    }

    /// Hapus index sekunder `field`. Return `true` bila index ada & dihapus.
    pub fn drop_index(&self, field: &str) -> KitmapResult<bool> {
        let _guard = self.lifecycle.write();
        if !self.indexes.read().contains_key(field) {
            return Ok(false);
        }
        crate::sindex::catalog_remove(&self.storage, field)?;
        self.indexes.write().remove(field);
        Ok(true)
    }

    /// Daftar field yang sedang di-index sekunder (urut alfabet).
    pub fn indexes(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.indexes.read().keys().cloned().collect();
        keys.sort();
        keys
    }
}

/// Scan semua document dari storage (dipakai `scan_all` & `open_with_schema`).
/// Melalui B+Tree (range scan) agar tidak ambigu antara page node vs page data.
fn scan_storage(storage: &Storage) -> KitmapResult<Vec<Document>> {
    let mut results = Vec::new();
    let root = storage.header().read().root_page_id;
    let tree = BTree::load(storage, root)?;
    let pairs = tree.range_scan(storage, None, None)?;

    // Kelompokkan per page (pairs berurut id → record per page kontigu),
    // agar tiap page hanya dibaca + didekode sekali.
    let mut pages: Vec<(PageId, Vec<u32>)> = Vec::new();
    for (_id, offset) in pairs {
        let (pid, slot) = unpack_offset(offset);
        let pid = PageId(pid);
        match pages.last_mut() {
            Some((p, slots)) if *p == pid => slots.push(slot),
            _ => pages.push((pid, vec![slot])),
        }
    }

    for (page_id, slots) in pages {
        let page_data = match storage.read_data_page(page_id) {
            Ok(d) => d,
            Err(_) => continue,
        };
        for slot in slots {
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
    }

    Ok(results)
}

/// Scan semua doc aktif beserta `data_offset`-nya — dipakai membangun index
/// sekunder dari awal (`assemble` / `create_index` / compact rebuild).
fn scan_storage_with_offsets(storage: &Storage) -> KitmapResult<Vec<(u64, u32, Value)>> {
    let mut results = Vec::new();
    let root = storage.header().read().root_page_id;
    let tree = BTree::load(storage, root)?;
    let pairs = tree.range_scan(storage, None, None)?;

    // Kelompokkan per page — tiap page hanya dibaca + didekode sekali.
    let mut pages: Vec<(PageId, Vec<(u64, u32)>)> = Vec::new();
    for (id, offset) in pairs {
        let (pid, slot) = unpack_offset(offset);
        let pid = PageId(pid);
        match pages.last_mut() {
            Some((p, list)) if *p == pid => list.push((id, slot)),
            _ => pages.push((pid, vec![(id, slot)])),
        }
    }

    for (page_id, list) in pages {
        let page_data = match storage.read_data_page(page_id) {
            Ok(d) => d,
            Err(_) => continue,
        };
        for (id, slot) in list {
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
            results.push((id, pack_offset(page_id.0, slot), data));
        }
    }
    Ok(results)
}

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
        // Via secondary index bila memungkinkan (tanpa full-scan), lalu
        // eval penuh + sort + limit di memori.
        let all_docs = self.db.docs_for_filter(&self.builder)?;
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
        let all_docs = self.db.docs_for_filter(&self.builder)?;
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
        let all_docs = self.db.docs_for_filter(&self.builder)?;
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
    fn kitmap_options_default_lock_enabled() {
        // Regresi T-035: default lock harus `true`, bukan `false` (bekas
        // `#[derive(Default)]`). Kalau false, dua proses bisa buka file sama.
        assert!(KitmapOptions::default().lock);
        assert!(KitmapOptions::new().lock);
        assert!(Kitmap::open_opt(tempdir().unwrap().path().join("opts.kitmap"), KitmapOptions::default())
            .is_ok());
    }

    #[test]
    fn open_default_lock_creates_kitlock_and_rejects_second_open() {
        // Regresi T-035: `Kitmap::open` (tanpa opsi) harus membuat `.kitlock`
        // dan menolak proses kedua yang membuka path yang sama.
        let dir = tempdir().unwrap();
        let path = dir.path().join("lock.kitmap");

        let db = Kitmap::open(&path).unwrap();
        assert_eq!(db.count(), 0);
        assert!(
            dir.path().join("lock.kitlock").exists(),
            "open default harus membuat sidecar .kitlock"
        );

        match Kitmap::open(&path) {
            Err(KitmapError::AlreadyLocked) => {}
            other => panic!(
                "open kedua harus gagal dengan AlreadyLocked, dapat: {:?}",
                other.map(|_| "Ok".to_string())
            ),
        }
    }

    #[test]
    fn open_opt_lock_false_skips_kitlock() {
        // Opsi eksplisit `lock: false` tetap dihormati: tidak ada sidecar dan
        // proses kedua boleh membuka (opsi untuk skenario manual-concurrency).
        let dir = tempdir().unwrap();
        let path = dir.path().join("nolock.kitmap");
        let opts = KitmapOptions {
            lock: false,
            ..KitmapOptions::default()
        };

        let db = Kitmap::open_opt(&path, opts.clone()).unwrap();
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert!(
            !dir.path().join("nolock.kitlock").exists(),
            "lock:false tidak boleh membuat .kitlock"
        );

        let db2 = Kitmap::open_opt(&path, opts).unwrap();
        assert_eq!(db2.count(), 1, "buka kedua dengan lock:false harus sukses");
    }

    #[test]
    fn open_with_schema_default_lock_enforced() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Person {
            id: u64,
            name: String,
        }

        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_lock.kitmap");

        let _db: Kitmap<Person> = Kitmap::open_with_schema(&path).unwrap();
        assert!(
            dir.path().join("schema_lock.kitlock").exists(),
            "open_with_schema default juga harus membuat .kitlock"
        );

        match Kitmap::open_with_schema::<Person>(&path) {
            Err(KitmapError::AlreadyLocked) => {}
            other => panic!(
                "open_with_schema kedua harus AlreadyLocked, dapat: {:?}",
                other.map(|_| "Ok".to_string())
            ),
        }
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
    fn create_with_schema_opt_pre_registers_index() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct User {
            id: u64,
            name: String,
        }

        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_created_idx.kitmap");

        let options = KitmapOptions::new().with_index("name");
        let created = Kitmap::create_with_schema_opt::<User>(&path, options).unwrap();
        assert!(path.exists());

        // Buka ulang TANPA opsi → index tetap aktif (pre-register persist di catalog).
        let db = Kitmap::open_with_schema::<User>(&created).unwrap();
        assert!(
            db.indexes().contains(&"name".to_string()),
            "index 'name' harus pre-register saat create",
        );

        for (i, name) in ["ali", "budi", "citra", "dewi"].iter().enumerate() {
            db.insert(User { id: (i + 1) as u64, name: (*name).into() }).unwrap();
        }

        // Query Eq field 'name' → via index, hasil benar.
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
    }

    #[test]
    fn create_with_schema_opt_default_no_index() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct User {
            id: u64,
            name: String,
        }

        let dir = tempdir().unwrap();
        let path = dir.path().join("schema_created_no_idx.kitmap");

        Kitmap::create_with_schema_opt::<User>(&path, KitmapOptions::default()).unwrap();

        let db = Kitmap::open_with_schema::<User>(&path).unwrap();
        assert!(db.indexes().is_empty(), "tanpa opsi index → catalog kosong");
    }

    #[test]
    fn info_reports_header_file_and_indexes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("info.kitmap");
        let db = Kitmap::open(&path).unwrap();

        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        db.insert(json!({"id": 2, "name": "budi", "age": 25})).unwrap();
        db.create_index("name").unwrap();

        let info = db.info().unwrap();
        assert_eq!(info.path, path.to_string_lossy());
        assert!(info.file_size > 0, "file harus punya ukuran > 0");
        assert_eq!(info.header.version, 3);
        assert_eq!(info.header.doc_count, 2);
        assert_eq!(info.header.page_size, 4096);
        assert!(info.header.cold_start_offset > 0);
        assert!(info.header.hot_slot_offset >= info.header.cold_start_offset);
        assert_eq!(info.header.schema_fingerprint, 0, "open() tanpa skema → fingerprint 0");

        assert_eq!(
            info.indexes.iter().map(|i| i.field.as_str()).collect::<Vec<_>>(),
            vec!["name"],
        );
        assert!(info.indexes[0].root_page_id > 0);
        assert_eq!(info.cache_limit_bytes, None);
        assert!(info.lock, "default lock harus true");
    }

    #[test]
    fn info_reflects_options_and_schema_fingerprint() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct User {
            id: u64,
            name: String,
        }

        let dir = tempdir().unwrap();
        let path = dir.path().join("info_opts.kitmap");
        let options = KitmapOptions::new()
            .with_index("name")
            .with_cache_limit_bytes(1024 * 1024)
            .with_lock(false);
        let db = Kitmap::open_with_schema_opt::<User>(&path, options).unwrap();
        db.insert(User { id: 1, name: "ali".into() }).unwrap();

        let info = db.info().unwrap();
        assert_eq!(info.cache_limit_bytes, Some(1024 * 1024));
        assert!(!info.lock);
        assert_ne!(info.header.schema_fingerprint, 0, "open_with_schema → fingerprint ter-set");
        assert_eq!(
            info.indexes.iter().map(|i| i.field.as_str()).collect::<Vec<_>>(),
            vec!["name"],
        );
        assert_eq!(info.header.doc_count, 1);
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
        drop(db); // release lock sebelum buka ulang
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
        assert_eq!(parsed["version"], 3);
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

        drop(db); // release lock sebelum buka ulang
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
    fn compact_does_not_leave_temp_lock_sidecar() {
        // Regresi T-038: temp compact dibuka dengan `lock: false`, jadi tidak
        // ada sidecar `.compact.*.kitlock` yang tertinggal di direktori.
        let dir = tempdir().unwrap();
        let path = dir.path().join("lockless_compact.kitmap");
        let db = Kitmap::open(&path).unwrap();
        for i in 1..=50 {
            db.insert(json!({"id": i, "name": format!("user{i}")})).unwrap();
        }
        db.compact().unwrap();
        drop(db);

        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with(".compact."))
            .collect();
        assert!(
            leftovers.is_empty(),
            "compact tidak boleh meninggalkan file temp/kitlock, dapat: {:?}",
            leftovers.iter().map(|e| e.file_name().clone()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn packed_records_share_page_small_file() {
        use crate::format::{PAGE_SIZE, SLACK_SIZE};
        // V3: beberapa record dikemas per page — 7 doc kecil harus muat dalam
        // SATU page data (hot slot). Ukuran file = baseline V3
        // (header + slack reserve + hot slot), tidak membengkak per record.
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

        // File V3 = header (128) + slack reserve (3MB) + hot slot (4KB).
        let size = std::fs::metadata(&path).unwrap().len();
        let baseline = HEADER_SIZE + SLACK_SIZE + PAGE_SIZE as u64;
        assert!(
            size <= baseline + PAGE_SIZE as u64,
            "file V3 = header + slack + hot slot, dapat {size} bytes (baseline {baseline})"
        );

        // Semua record dalam SATU page data (hot slot); index cuma root page.
        let next_data = db.header.read().next_data_page_id;
        assert_eq!(next_data, 2, "hanya 1 page data yang dipakai: {next_data}");
        let next_page = db.header.read().next_page_id;
        assert_eq!(next_page, 1, "index hanya root page: {next_page}");
    }

    #[test]
    fn update_rewrites_record_without_page_bloat() {
        // Update = tombstone + append; page data yang sama harus dipakai lagi,
        // bukan alokasi page data baru per update.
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
        assert_eq!(
            db.header.read().next_data_page_id,
            2,
            "update memakai page data yang sama"
        );
        assert_eq!(
            db.header.read().next_page_id,
            1,
            "index tidak memakai page baru"
        );
    }

    #[test]
    fn open_opt_bounded_cache_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("opt_bounded.kitmap");
        let db = Kitmap::open_opt(
            &path,
            KitmapOptions {
                cache_limit_bytes: Some(1024),
                ..Default::default()
            },
        )
        .unwrap();
        db.insert(json!({"id": 1, "name": "ali", "age": 30})).unwrap();
        for i in 2..200u64 {
            db.insert(json!({"id": i, "name": format!("user-{i}"), "age": i}))
                .unwrap();
        }
        assert_eq!(db.count(), 199);
        assert_eq!(db.get_by_id(100).unwrap().unwrap().data["age"], 100);
        let ids = db
            .query()
            .which(json!({"age": {"<": 10}}))
            .unwrap()
            .collect_ids()
            .unwrap();
        assert_eq!(ids.len(), 8, "age < 10 → id 2..=9 (8 doc)");
    }

    #[test]
    fn open_opt_unlimited_matches_default() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("opt_unlimited.kitmap");
        let db = Kitmap::open_opt(&path, KitmapOptions::new()).unwrap();
        db.insert(json!({"id": 1, "name": "ali"})).unwrap();
        assert_eq!(db.get_by_id(1).unwrap().unwrap().data["name"], "ali");
    }

    // ─── T-036: Secondary index ─────────────────────────────────────────────

    fn indexed_db() -> (tempfile::TempDir, Kitmap) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.create_index("name").unwrap();
        (dir, db)
    }

    fn seed_users(db: &Kitmap) {
        for (i, name) in ["ali", "budi", "citra", "dewi", "eki"].iter().enumerate() {
            db.insert(json!({"id": (i + 1) as u64, "name": name, "age": 20 + i}))
                .unwrap();
        }
    }

    #[test]
    fn index_eq_query() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
        // field non-index tetap bisa di-query (fallback full-scan).
        let ids = db.query().which(json!({"age": 22})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
    }

    #[test]
    fn index_in_query() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        let mut ids = db.query().which(json!({"name": {"in": ["ali", "dewi"]}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 4]);
    }

    #[test]
    fn index_range_query() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        // range kombinasi pada field yang di-index.
        let mut ids = db.query().which(json!({"name": {">=": "citra", "<": "eki"}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![3, 4]);
        // range pada field index angka.
        let mut ids = db.query().which(json!({"age": {"<": 22}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn index_update_keeps_consistency() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        // pindahkan nilai field index lewat update.
        db.update_by_id(2, json!({"name": "zara"})).unwrap();
        let ids = db.query().which(json!({"name": "budi"})).unwrap().collect_ids().unwrap();
        assert!(ids.is_empty());
        let ids = db.query().which(json!({"name": "zara"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![2]);
        // patch yang tidak menyentuh field index tetap konsisten.
        db.update_by_id(1, json!({"age": 99})).unwrap();
        let ids = db.query().which(json!({"name": "ali"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![1]);
    }

    #[test]
    fn index_delete_keeps_consistency() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        db.delete_by_id(3).unwrap();
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert!(ids.is_empty());
        assert_eq!(db.count(), 4);
        let ids = db.query().which(json!({"name": "budi"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![2]);
    }

    #[test]
    fn index_duplicate_values() {
        let (_dir, db) = indexed_db();
        db.insert(json!({"id": 1, "name": "budi", "age": 21})).unwrap();
        db.insert(json!({"id": 2, "name": "budi", "age": 22})).unwrap();
        db.insert(json!({"id": 3, "name": "ali", "age": 23})).unwrap();
        let mut ids = db.query().which(json!({"name": "budi"})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn index_reopen_persists() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex_reopen.kitmap");
        {
            let db = Kitmap::open(&path).unwrap();
            db.create_index("name").unwrap();
            seed_users(&db);
        }
        // reopen tanpa index baru → index tetap aktif (baca catalog).
        let db = Kitmap::open(&path).unwrap();
        assert!(db.indexes().contains(&"name".to_string()));
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
        let mut ids = db.query().which(json!({"name": {"in": ["ali", "eki"]}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 5]);
    }

    #[test]
    fn index_open_with_options_builds_index() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex_opts.kitmap");
        let db = Kitmap::open_opt(
            &path,
            KitmapOptions {
                indexes: vec!["name".into()],
                ..Default::default()
            },
        )
        .unwrap();
        seed_users(&db);
        assert!(db.indexes().contains(&"name".to_string()));
        let ids = db.query().which(json!({"name": "dewi"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![4]);
    }

    #[test]
    fn index_created_after_data_includes_all_docs() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex_late.kitmap");
        let db = Kitmap::open(&path).unwrap();
        seed_users(&db);
        // index dibuat setelah data ada → semua doc harus ikut di-index.
        db.create_index("name").unwrap();
        let mut ids = db.query().which(json!({"name": {"in": ["ali", "citra", "zara"]}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 3]);
    }

    #[test]
    fn index_compact_rebuild_keeps_query_correct() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        db.delete_by_id(2).unwrap();
        db.insert(json!({"id": 6, "name": "fajar", "age": 25})).unwrap();
        db.compact().unwrap();
        assert_eq!(db.count(), 5);
        assert!(db.indexes().contains(&"name".to_string()));
        let ids = db.query().which(json!({"name": "fajar"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![6]);
        let ids = db.query().which(json!({"name": "budi"})).unwrap().collect_ids().unwrap();
        assert!(ids.is_empty());
        let mut ids = db.query().which(json!({"age": {"<": 23}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 3]);
    }

    #[test]
    fn index_drop_and_recreate() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        assert!(db.drop_index("name").unwrap());
        assert!(!db.indexes().contains(&"name".to_string()));
        // tanpa index → fallback full-scan tetap benar.
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
        assert!(!db.drop_index("name").unwrap());
        db.create_index("name").unwrap();
        let ids = db.query().which(json!({"name": "citra"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![3]);
    }

    #[test]
    fn index_non_encodable_value_falls_back() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        db.insert(json!({"id": 10, "name": "gani", "tags": ["a", "b"], "age": 30}))
            .unwrap();
        // Eq terhadap array (tak bisa di-encode) → harus fallback ke full-scan.
        let ids = db.query().which(json!({"tags": ["a", "b"]})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![10]);
        let ids = db.query().which(json!({"name": "gani"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![10]);
    }

    #[test]
    fn index_or_ne_notin_fall_back_to_scan() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        let mut ids = db.query().which(json!({"$or": [{"name": "ali"}, {"age": 22}]})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1, 3]);
        let ids = db.query().which(json!({"name": {"!=": "ali"}})).unwrap().collect_ids().unwrap();
        assert_eq!(ids.len(), 4);
        let ids = db.query().which(json!({"name": {"not_in": ["ali", "budi"]}})).unwrap().collect_ids().unwrap();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn index_number_ordering_correct() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sindex_num.kitmap");
        let db = Kitmap::open(&path).unwrap();
        db.create_index("score").unwrap();
        for i in [5u64, 1, 9, 3, 7] {
            db.insert(json!({"id": i, "score": i})).unwrap();
        }
        let mut ids = db.query().which(json!({"score": {">": 3, "<=": 7}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![5, 7]);
        let mut ids = db.query().which(json!({"score": {"<": 3}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![1]);
    }

    #[test]
    fn index_eq_non_encodable_on_indexed_field_falls_back() {
        let (_dir, db) = indexed_db();
        seed_users(&db);
        db.create_index("tags").unwrap();
        // Doc dengan nilai array pada field TER-index (tak bisa di-encode ke index).
        db.insert(json!({"id": 10, "name": "gani", "tags": ["a", "b"], "age": 30}))
            .unwrap();
        db.insert(json!({"id": 11, "name": "dini", "tags": "single", "age": 25}))
            .unwrap();
        // Eq terhadap array pada field yang di-index → harus fallback full-scan
        // (bukan hasil kosong dari index scan yang tak mengandung key tsb).
        let ids = db.query().which(json!({"tags": ["a", "b"]})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![10]);
        // In mencampur nilai encodable + non-encodable → fallback penuh.
        let mut ids = db.query().which(json!({"tags": {"in": ["single", ["a", "b"]]}})).unwrap().collect_ids().unwrap();
        ids.sort();
        assert_eq!(ids, vec![10, 11]);
        // Index tetap berfungsi normal untuk nilai encodable.
        let ids = db.query().which(json!({"tags": "single"})).unwrap().collect_ids().unwrap();
        assert_eq!(ids, vec![11]);
    }
}
