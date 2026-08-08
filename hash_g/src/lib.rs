#![allow(dead_code)]

//! hashG — konversi dari paket Go `hashG` (hashG.go + tio_token.go) ke Rust.
//!
//! Modul ini menggabungkan DUA file Go asli ke dalam SATU file Rust:
//!   1. hashG.go     -> hash helpers, Base64, HMAC, Stir/Separate (multi-layer
//!                      encryption), Random, ApsLock/ApsUnlock (Argon2id),
//!                      GenerateToken/OpenToken, dan CRAM (+ presetnya).
//!   2. tio_token.go -> TioToken/TioVerification (JSON token signed dengan CRAM)
//!                      beserta helper-helpernya (base64url, safeEqual, dll).
//!
//! Perilaku/format output dibuat SEPERSIS MUNGKIN dengan versi Go:
//!   - Stir/Separate menghasilkan string Base64URL-no-padding yang sama
//!     strukturnya: version(1) | salt(24) | nonce1(12) | nonce2(24) |
//!     ciphertext2 | mac(32).
//!   - CRAM menghasilkan hex string deterministik dengan algoritma 4 langkah
//!     yang identik (pepper blend -> key stretch -> MAC fusion -> slice).
//!   - TioToken menghasilkan token "header64.signature.payload64" yang sama.
//!
//! Catatan dependency (Cargo.toml):
//!   md-5, sha1, sha2, sha3, ripemd, blake2, hmac, pbkdf2 (feature "simple"),
//!   scrypt, argon2, aes-gcm, chacha20poly1305, base64, hex, rand,
//!   serde (+derive), serde_json, subtle, digest, generic-array.

use std::collections::HashMap;
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit as AeadKeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce as AesNonce};
use base64::Engine;
use blake2::Blake2bMac;
use chacha20poly1305::{Key as ChaKey, XChaCha20Poly1305, XNonce};
use base64::engine::general_purpose::{STANDARD as B64_STANDARD, URL_SAFE_NO_PAD as B64_URL_NO_PAD};
use digest::consts::{U32, U64};
use digest::{Digest, KeyInit, Mac};
use hmac::Hmac;
use rand::Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::Sha1;
use sha2::{Sha224, Sha256, Sha384, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512};
use subtle::ConstantTimeEq;

/// now_unix — setara `time.Now().Unix()` di Go: detik sejak Unix epoch (UTC).
pub fn now_unix() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time sebelum Unix epoch")
        .as_secs() as i64
}

/// Modul kalender minimal (tanpa dependency eksternal) untuk meniru semantik
/// `time.Time.AddDate(0, months, 0)` Go: menambah bulan dengan mempertahankan
/// jam/menit/detik, dan Go's behaviour saat tanggal hasil "overflow" (mis.
/// 31 Januari + 1 bulan -> 3 Maret, BUKAN clamp ke akhir Februari) — ini
/// memakai algoritma "normalize" yang sama seperti `time.Date` di Go, yaitu
/// hari dianggap berada dalam rentang yang dinormalisasi ulang oleh kalender
/// proleptic Gregorian (algoritma days_from_civil / civil_from_days, populer
/// dari Howard Hinnant, hasilnya identik dengan kalkulasi kalender Go/glibc).
mod calendar {
    /// Konversi (tahun, bulan 1-12, hari) proleptic Gregorian -> hari sejak epoch 1970-01-01.
    /// months_offset boleh di luar rentang 1-12 (dinormalisasi otomatis),
    /// sama seperti Go's time.Date menormalisasi overflow bulan.
    fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
        // Normalisasi bulan ke rentang [1,12], dorong kelebihannya ke tahun,
        // identik dengan perilaku normalisasi time.Date Go.
        let mut y = y;
        let mut m = m;
        // m bisa <=0 atau >12 setelah penambahan bulan; ratakan dulu.
        m -= 1; // jadikan 0-based sementara
        y += m.div_euclid(12);
        m = m.rem_euclid(12);
        m += 1; // balik ke 1-based

        let y_adj = if m <= 2 { y - 1 } else { y };
        let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
        let yoe = y_adj - era * 400; // [0, 399]
        let mp = (m + 9) % 12; // [0,11] -> Mar=0 ... Feb=11
        let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
        era * 146097 + doe - 719468
    }

    /// Konversi hari sejak epoch -> (tahun, bulan 1-12, hari).
    fn civil_from_days(z: i64) -> (i64, i64, i64) {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
        let mp = (5 * doy + 2) / 153; // [0, 11]
        let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
        let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
        let y = if m <= 2 { y + 1 } else { y };
        (y, m, d)
    }

    /// Tambah `months` bulan ke unix timestamp (detik), menjaga jam:menit:detik,
    /// sama seperti Go's `time.Unix(unixSec,0).AddDate(0, months, 0).Unix()`.
    pub fn add_months_unix(unix_sec: i64, months: i64) -> i64 {
        const SECS_PER_DAY: i64 = 86_400;
        let days_since_epoch = unix_sec.div_euclid(SECS_PER_DAY);
        let time_of_day = unix_sec.rem_euclid(SECS_PER_DAY);

        let (y, m, d) = civil_from_days(days_since_epoch);
        let new_days = days_from_civil(y, m + months, d);

        new_days * SECS_PER_DAY + time_of_day
    }
}

/* ================= STANDARD ERRORS =================
   Identik dengan blok `var (...)` di hashG.go.
*/

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HashGError {
    InvalidFormat,
    InvalidSalt,
    InvalidNonce,
    InvalidNonceSize,
    InvalidCiphertext,
    InvalidKey,
    InvalidKeySize,
    DecryptFailed,
    EmptyInput,
    InvalidBase64,
    InvalidMAC,
    /// Untuk error generik bertipe string (mis. dari GenerateToken/OpenToken/
    /// CRAM/scrypt) yang di Go direpresentasikan via `fmt.Errorf(...)`.
    Other(String),
}

impl fmt::Display for HashGError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HashGError::InvalidFormat => write!(f, "INVALID_FORMAT"),
            HashGError::InvalidSalt => write!(f, "INVALID_SALT"),
            HashGError::InvalidNonce => write!(f, "INVALID_NONCE"),
            HashGError::InvalidNonceSize => write!(f, "INVALID_NONCE_SIZE"),
            HashGError::InvalidCiphertext => write!(f, "INVALID_CIPHERTEXT"),
            HashGError::InvalidKey => write!(f, "INVALID_PRIVATE_KEY"),
            HashGError::InvalidKeySize => write!(f, "INVALID_KEY_SIZE"),
            HashGError::DecryptFailed => write!(f, "DECRYPTION_FAILED"),
            HashGError::EmptyInput => write!(f, "EMPTY_INPUT"),
            HashGError::InvalidBase64 => write!(f, "INVALID_BASE64"),
            HashGError::InvalidMAC => write!(f, "INVALID_MAC"),
            HashGError::Other(s) => write!(f, "{}", s),
        }
    }
}

impl std::error::Error for HashGError {}

/* ================= HASH HELPERS =================
   Identik dengan hashHex() + MD5/SHA1/.../RIPEMD160() di hashG.go.
*/

fn hash_hex_digest<D: Digest>(input: &str) -> String {
    let mut hasher = D::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn md5(input: &str) -> String {
    hash_hex_digest::<md5::Md5>(input)
}
pub fn sha1(input: &str) -> String {
    hash_hex_digest::<Sha1>(input)
}
pub fn sha224(input: &str) -> String {
    hash_hex_digest::<Sha224>(input)
}
pub fn sha256(input: &str) -> String {
    hash_hex_digest::<Sha256>(input)
}
pub fn sha384(input: &str) -> String {
    hash_hex_digest::<Sha384>(input)
}
pub fn sha512(input: &str) -> String {
    hash_hex_digest::<Sha512>(input)
}
pub fn sha3_224(input: &str) -> String {
    hash_hex_digest::<Sha3_224>(input)
}
pub fn sha3_256(input: &str) -> String {
    hash_hex_digest::<Sha3_256>(input)
}
pub fn sha3_384(input: &str) -> String {
    hash_hex_digest::<Sha3_384>(input)
}
pub fn sha3_512(input: &str) -> String {
    hash_hex_digest::<Sha3_512>(input)
}
pub fn ripemd160(input: &str) -> String {
    hash_hex_digest::<ripemd::Ripemd160>(input)
}

/// BLAKE2b-512 tanpa key (setara `blake2b.New512(nil)` di Go).
pub fn blake2b512(input: &str) -> String {
    use blake2::Blake2b512;
    let mut hasher = Blake2b512::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// BLAKE2s-256 tanpa key (setara `blake2s.New256(nil)` di Go).
pub fn blake2s256(input: &str) -> String {
    use blake2::Blake2s256;
    let mut hasher = Blake2s256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/* ================= BASE64 =================
   Identik dengan Base64encode()/Base64decode() di hashG.go.
   Go memakai base64.StdEncoding (dengan padding '=').
*/

pub fn base64_encode(value: &str) -> Result<String, HashGError> {
    if value.is_empty() {
        return Err(HashGError::EmptyInput);
    }
    Ok(B64_STANDARD.encode(value.as_bytes()))
}

pub fn base64_decode(value: &str) -> Result<String, HashGError> {
    if value.is_empty() {
        return Err(HashGError::EmptyInput);
    }
    let decoded = B64_STANDARD
        .decode(value.as_bytes())
        .map_err(|_| HashGError::InvalidBase64)?;
    String::from_utf8(decoded).map_err(|_| HashGError::InvalidBase64)
}

/* ================= HMAC =================
   Identik dengan HSM() di hashG.go:
   HMAC-SHA512(input, combination) -> SHA512 ulang -> potong ke `length` hex chars.
*/

pub fn hsm(input: &str, length: i64, combination: &str) -> String {
    let mut length = length;
    if length <= 0 {
        length = 64;
    }
    if length > 128 {
        length = 128;
    }

    // HMAC pertama: HMAC-SHA512(key = combination, data = input)
    let mut mac = <Hmac<Sha512> as KeyInit>::new_from_slice(combination.as_bytes())
        .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
    mac.update(input.as_bytes());
    let sum = mac.finalize().into_bytes();

    // Hash ulang (SHA-512 biasa) untuk meratakan distribusi prefix
    let mut hasher = Sha512::new();
    hasher.update(sum);
    let hashed = hasher.finalize();

    let hex_str = hex::encode(hashed);
    let length = length as usize;
    hex_str[..length.min(hex_str.len())].to_string()
}

/* ================= INPUT NORMALIZER =================
   Identik dengan toStringValue() di hashG.go.
   `Value` di sini berperan seperti parameter `any` di Go: bisa berupa string,
   number, bool, atau closure `func() any` (kita modelkan closure sebagai
   `AnyValue::Lazy(Box<dyn Fn() -> AnyValue>)`).
*/

/// Setara dengan parameter bertipe `any` pada fungsi-fungsi Go di file ini
/// (Stir, Separate, ApsLock, ApsUnlock, CRAM, dll). Mendukung string, angka,
/// boolean, dan closure (lazy value), sama seperti Go menerima `string`, `int`,
/// `float64`, atau `func() any`.
pub enum AnyValue {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    /// Setara `func() any` di Go: dievaluasi saat toStringValue dipanggil.
    Lazy(Box<dyn Fn() -> AnyValue>),
}

impl AnyValue {
    pub fn str<S: Into<String>>(s: S) -> Self {
        AnyValue::Str(s.into())
    }
}

impl From<&str> for AnyValue {
    fn from(s: &str) -> Self {
        AnyValue::Str(s.to_string())
    }
}
impl From<String> for AnyValue {
    fn from(s: String) -> Self {
        AnyValue::Str(s)
    }
}
impl From<i64> for AnyValue {
    fn from(v: i64) -> Self {
        AnyValue::Int(v)
    }
}
impl From<f64> for AnyValue {
    fn from(v: f64) -> Self {
        AnyValue::Float(v)
    }
}
impl From<bool> for AnyValue {
    fn from(v: bool) -> Self {
        AnyValue::Bool(v)
    }
}

/// Setara `toStringValue(v any) string` di Go.
pub fn to_string_value(v: &AnyValue) -> String {
    match v {
        AnyValue::Str(s) => s.clone(),
        AnyValue::Int(i) => i.to_string(),
        AnyValue::Float(f) => {
            // fmt.Sprint(float64) Go menampilkan representasi minimal; kita
            // pakai format umum yang sepadan untuk kasus pemakaian di file ini.
            format!("{}", f)
        }
        AnyValue::Bool(b) => b.to_string(),
        AnyValue::Lazy(f) => to_string_value(&f()),
    }
}

/* ================= OPTIMIZED MULTI-LAYER ENCRYPTION =================
   Identik dengan blok konstanta + deriveKeysOptimized/computeHMAC/
   verifyHMAC/xorObfuscate/Stir/Separate di hashG.go.
*/

pub const SALT_SIZE: usize = 24; // 192-bit salt
pub const NONCE_AES_SIZE: usize = 12; // standar GCM nonce
pub const NONCE_CHA_SIZE: usize = 24; // XChaCha20-Poly1305 nonce
pub const HMAC_SIZE: usize = 32; // 256-bit HMAC (BLAKE2b-256)
pub const VERSION_BYTE: u8 = 3; // Version 3: Optimized multi-layer

/// deriveKeysOptimized — Hybrid approach: BLAKE2b (cepat) + PBKDF2-SHA3 (aman).
/// Mengembalikan (aesKey[32], chachaKey[32], hmacKey[32]).
fn derive_keys_optimized(password: &[u8], salt: &[u8]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    // Step 1: BLAKE2b-512 keyed dengan salt sebagai pre-hash.
    // Go: hasher, _ := blake2b.New512(salt); hasher.Write(password)
    let mut pre_hasher =
        <Blake2bMac<U64> as KeyInit>::new_from_slice(salt).expect("salt <= 64 byte (block size Blake2b)");
    pre_hasher.update(password);
    let pre_hash = pre_hasher.finalize().into_bytes(); // 64 byte

    // Step 2: PBKDF2-HMAC-SHA3-256, 50_000 iterasi, output 96 byte.
    let mut master_key = [0u8; 96];
    pbkdf2::pbkdf2_hmac::<Sha3_256>(&pre_hash, salt, 50_000, &mut master_key);

    // Step 3: split dengan domain separation.
    let aes_key = master_key[0..32].to_vec();
    let chacha_key = master_key[32..64].to_vec();
    let hmac_key = master_key[64..96].to_vec();

    (aes_key, chacha_key, hmac_key)
}

/// computeHMAC — BLAKE2b-256 keyed sebagai MAC (setara computeHMAC() Go).
fn compute_hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut hasher = <Blake2bMac<U32> as KeyInit>::new_from_slice(key).expect("key <= 64 byte");
    hasher.update(data);
    hasher.finalize().into_bytes().to_vec()
}

/// verifyHMAC — constant-time comparison (setara verifyHMAC() Go).
fn verify_hmac(key: &[u8], data: &[u8], expected_mac: &[u8]) -> bool {
    let computed_mac = compute_hmac(key, data);
    if computed_mac.len() != expected_mac.len() {
        return false;
    }
    computed_mac.ct_eq(expected_mac).into()
}

/// xorObfuscate — XOR obfuscation layer (setara xorObfuscate() Go).
fn xor_obfuscate(data: &[u8], key: &[u8]) -> Vec<u8> {
    let key_len = key.len();
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key_len])
        .collect()
}

/// Stir — Enhanced Encryption dengan Multi-Layer Security (Optimized).
///
/// Format: Base64URL(version|salt|nonce1|nonce2|encrypted_data|hmac)
///
/// Security Layers:
/// 1. XOR Obfuscation
/// 2. AES-256-GCM
/// 3. XChaCha20-Poly1305
/// 4. BLAKE2b-HMAC (integrity verification)
///
/// Key Derivation: BLAKE2b + PBKDF2-SHA3 (hybrid approach).
///
/// Setara persis dengan `Stir(text any, privateKey any) (string, error)` di Go.
pub fn stir(text: &AnyValue, private_key: &AnyValue) -> Result<String, HashGError> {
    let plain_text = to_string_value(text).into_bytes();
    let key_text = to_string_value(private_key);

    if key_text.is_empty() {
        return Err(HashGError::InvalidKey);
    }

    // Generate cryptographically secure salt.
    let mut salt = vec![0u8; SALT_SIZE];
    rand::thread_rng().fill_bytes(&mut salt);

    // Derive keys.
    let (aes_key, chacha_key, hmac_key) = derive_keys_optimized(key_text.as_bytes(), &salt);

    // === LAYER 1: XOR Obfuscation ===
    let xor_key = compute_hmac(&aes_key, b"xor-layer-v3");
    let obfuscated = xor_obfuscate(&plain_text, &xor_key);

    // === LAYER 2: AES-256-GCM Encryption ===
    let aes_cipher = Aes256Gcm::new_from_slice(&aes_key).map_err(|_| HashGError::InvalidKeySize)?;
    let mut nonce1_bytes = [0u8; NONCE_AES_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce1_bytes);
    let nonce1 = AesNonce::from_slice(&nonce1_bytes);
    let ciphertext1 = aes_cipher
        .encrypt(
            nonce1,
            Payload {
                msg: &obfuscated,
                aad: &[],
            },
        )
        .map_err(|_| HashGError::InvalidKeySize)?;

    // === LAYER 3: XChaCha20-Poly1305 Encryption ===
    let cha_key = ChaKey::from_slice(&chacha_key);
    let cha_cipher = XChaCha20Poly1305::new(cha_key);
    let mut nonce2_bytes = [0u8; NONCE_CHA_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce2_bytes);
    let nonce2 = XNonce::from_slice(&nonce2_bytes);
    let ciphertext2 = cha_cipher
        .encrypt(
            nonce2,
            Payload {
                msg: &ciphertext1,
                aad: &[],
            },
        )
        .map_err(|_| HashGError::InvalidKeySize)?;

    // === Construct Final Package ===
    let mut buf: Vec<u8> = Vec::with_capacity(
        1 + SALT_SIZE + NONCE_AES_SIZE + NONCE_CHA_SIZE + ciphertext2.len() + HMAC_SIZE,
    );
    buf.push(VERSION_BYTE);
    buf.extend_from_slice(&salt);
    buf.extend_from_slice(&nonce1_bytes);
    buf.extend_from_slice(&nonce2_bytes);
    buf.extend_from_slice(&ciphertext2);

    // === LAYER 4: BLAKE2b-HMAC untuk Integrity ===
    let mac = compute_hmac(&hmac_key, &buf);
    buf.extend_from_slice(&mac);

    // Encode ke Base64URL (compact, URL-safe, no padding).
    Ok(B64_URL_NO_PAD.encode(&buf))
}

/// Separate — Enhanced Decryption dengan Multi-Layer Verification.
/// Setara persis dengan `Separate(text any, privateKey any) (string, error)` di Go.
pub fn separate(text: &AnyValue, private_key: &AnyValue) -> Result<String, HashGError> {
    let cipher_text = to_string_value(text);
    let key_text = to_string_value(private_key);

    if key_text.is_empty() {
        return Err(HashGError::InvalidKey);
    }

    // Decode Base64URL.
    let encrypted = B64_URL_NO_PAD
        .decode(cipher_text.as_bytes())
        .map_err(|_| HashGError::InvalidFormat)?;

    // Minimum size: version(1) + salt(24) + nonce1(12) + nonce2(24) + mac(32) = 93 bytes
    if encrypted.len() < 93 {
        return Err(HashGError::InvalidFormat);
    }

    let mut pos = 0usize;

    // Read and verify version.
    let version = encrypted[pos];
    pos += 1;
    if version != VERSION_BYTE {
        return Err(HashGError::InvalidFormat);
    }

    // Read salt.
    let salt = &encrypted[pos..pos + SALT_SIZE];
    pos += SALT_SIZE;

    // Derive keys (menggunakan salt yang sama).
    let (aes_key, chacha_key, hmac_key) = derive_keys_optimized(key_text.as_bytes(), salt);

    // Read nonces.
    let nonce1_bytes = &encrypted[pos..pos + NONCE_AES_SIZE];
    pos += NONCE_AES_SIZE;
    let nonce2_bytes = &encrypted[pos..pos + NONCE_CHA_SIZE];
    pos += NONCE_CHA_SIZE;

    // Read remaining data (ciphertext + MAC).
    let remaining = &encrypted[pos..];
    if remaining.len() < HMAC_SIZE {
        return Err(HashGError::InvalidMAC);
    }

    let split_at = remaining.len() - HMAC_SIZE;
    let ciphertext2 = &remaining[..split_at];
    let received_mac = &remaining[split_at..];

    // === LAYER 4: Verify BLAKE2b-HMAC ===
    let mut mac_data: Vec<u8> =
        Vec::with_capacity(1 + SALT_SIZE + NONCE_AES_SIZE + NONCE_CHA_SIZE + ciphertext2.len());
    mac_data.push(VERSION_BYTE);
    mac_data.extend_from_slice(salt);
    mac_data.extend_from_slice(nonce1_bytes);
    mac_data.extend_from_slice(nonce2_bytes);
    mac_data.extend_from_slice(ciphertext2);

    if !verify_hmac(&hmac_key, &mac_data, received_mac) {
        return Err(HashGError::InvalidMAC);
    }

    // === LAYER 3: XChaCha20-Poly1305 Decryption ===
    let cha_key = ChaKey::from_slice(&chacha_key);
    let cha_cipher = XChaCha20Poly1305::new(cha_key);
    let nonce2 = XNonce::from_slice(nonce2_bytes);
    let ciphertext1 = cha_cipher
        .decrypt(
            nonce2,
            Payload {
                msg: ciphertext2,
                aad: &[],
            },
        )
        .map_err(|_| HashGError::DecryptFailed)?;

    // === LAYER 2: AES-256-GCM Decryption ===
    let aes_cipher = Aes256Gcm::new_from_slice(&aes_key).map_err(|_| HashGError::InvalidKeySize)?;
    let nonce1 = AesNonce::from_slice(nonce1_bytes);
    let obfuscated = aes_cipher
        .decrypt(
            nonce1,
            Payload {
                msg: &ciphertext1,
                aad: &[],
            },
        )
        .map_err(|_| HashGError::DecryptFailed)?;

    // === LAYER 1: XOR De-obfuscation ===
    let xor_key = compute_hmac(&aes_key, b"xor-layer-v3");
    let plain_text = xor_obfuscate(&obfuscated, &xor_key);

    String::from_utf8(plain_text).map_err(|_| HashGError::DecryptFailed)
}

/* ================= RANDOM =================
   Identik dengan Random() di hashG.go (uniform random pakai crypto/rand
   melalui math/big.Int di Go; di Rust kita pakai rand::Rng::gen_range yang
   juga uniform di [0, len(chars))).
*/

pub fn random(length: i64, chars: &str) -> String {
    let length = if length <= 0 { 20 } else { length as usize };
    let chars: String = if chars.is_empty() {
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".to_string()
    } else {
        chars.to_string()
    };
    let chars_bytes = chars.as_bytes();

    let mut rng = rand::thread_rng();
    let mut out = Vec::with_capacity(length);
    for _ in 0..length {
        let idx = rng.gen_range(0..chars_bytes.len());
        out.push(chars_bytes[idx]);
    }
    // Catatan: identik dengan Go selama `chars` hanya berisi ASCII (seperti
    // default charset di atas). Bila `chars` mengandung multi-byte UTF-8,
    // perilaku Go (indexing per-byte) maupun versi Rust ini sama-sama
    // bekerja pada level byte, jadi hasilnya tetap sepadan.
    String::from_utf8_lossy(&out).into_owned()
}

/* ================= ARGON2 LOCK (tetap untuk password hashing) =================
   Identik dengan blok ApsLock/ApsUnlock di hashG.go.
*/

pub const APS_PEPPER: &[u8] = b"CHANGE_ME_SECRET_SERVER_SIDE";

pub const APS_MEMORY: u32 = 8 * 1024;
pub const APS_ITERATIONS: u32 = 2;
pub const APS_PARALLELISM: u32 = 2;
pub const APS_KEY_LEN: usize = 32;

/// ApsLock — setara `ApsLock(value any) (string, error)` di Go.
/// Menghasilkan token berformat "APS1." + base64url(no-pad) dari:
/// version(1) | memory(4,BE) | iterations(4,BE) | parallelism(1) | salt(16) | hash(32)
pub fn aps_lock(value: &AnyValue) -> Result<String, HashGError> {
    let v = to_string_value(value).into_bytes();

    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);

    let mut input = v;
    input.extend_from_slice(APS_PEPPER);

    let params = argon2::Params::new(APS_MEMORY, APS_ITERATIONS, APS_PARALLELISM, Some(APS_KEY_LEN))
        .map_err(|e| HashGError::Other(format!("ARGON2_PARAMS_INVALID: {e}")))?;
    let argon2_ctx = argon2::Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        params,
    );

    let mut hash = vec![0u8; APS_KEY_LEN];
    argon2_ctx
        .hash_password_into(&input, &salt, &mut hash)
        .map_err(|e| HashGError::Other(format!("ARGON2_HASH_FAILED: {e}")))?;

    let mut buf: Vec<u8> = Vec::with_capacity(1 + 4 + 4 + 1 + 16 + APS_KEY_LEN);
    buf.push(1u8);
    buf.extend_from_slice(&APS_MEMORY.to_be_bytes());
    buf.extend_from_slice(&APS_ITERATIONS.to_be_bytes());
    buf.push(APS_PARALLELISM as u8);
    buf.extend_from_slice(&salt);
    buf.extend_from_slice(&hash);

    let encoded = B64_URL_NO_PAD.encode(&buf);
    Ok(format!("APS1.{encoded}"))
}

/// ApsUnlock — setara `ApsUnlock(token string, value any) bool` di Go.
pub fn aps_unlock(token: &str, value: &AnyValue) -> bool {
    let Some(rest) = token.strip_prefix("APS1.") else {
        return false;
    };

    let Ok(raw) = B64_URL_NO_PAD.decode(rest.as_bytes()) else {
        return false;
    };

    // version(1) + memory(4) + iterations(4) + parallelism(1) + salt(16) + hash(32) = 58
    if raw.len() < 1 + 4 + 4 + 1 + 16 + 32 {
        return false;
    }

    let mut pos = 0usize;
    let version = raw[pos];
    pos += 1;
    if version != 1 {
        return false;
    }

    let memory = u32::from_be_bytes(raw[pos..pos + 4].try_into().unwrap());
    pos += 4;
    let iterations = u32::from_be_bytes(raw[pos..pos + 4].try_into().unwrap());
    pos += 4;
    let parallelism = raw[pos] as u32;
    pos += 1;

    let salt = &raw[pos..pos + 16];
    pos += 16;
    let hash = &raw[pos..pos + 32];

    let mut input = to_string_value(value).into_bytes();
    input.extend_from_slice(APS_PEPPER);

    let Ok(params) = argon2::Params::new(memory, iterations, parallelism, Some(hash.len())) else {
        return false;
    };
    let argon2_ctx = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

    let mut test_hash = vec![0u8; hash.len()];
    if argon2_ctx
        .hash_password_into(&input, salt, &mut test_hash)
        .is_err()
    {
        return false;
    }

    test_hash.ct_eq(hash).into()
}

/* ================= EXPIRE TYPE & TOKEN HELPERS =================
   Identik dengan ExpireType + GenerateToken/OpenToken di hashG.go.
*/

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpireType {
    Second,
    Minute,
    Day,
    Week,
    Month,
}

impl ExpireType {
    /// Representasi string, setara nilai literal `ExpireType` di Go
    /// (mis. untuk logging/debug). Tidak dipakai secara internal di file ini,
    /// dipertahankan untuk kelengkapan API yang setara dengan Go.
    #[allow(dead_code)]
    fn as_str(&self) -> &'static str {
        match self {
            ExpireType::Second => "second",
            ExpireType::Minute => "minute",
            ExpireType::Day => "day",
            ExpireType::Week => "week",
            ExpireType::Month => "month",
        }
    }
}

/// addMonths — sama dengan helper di tio_token.go: tambah `months` bulan ke
/// unix timestamp menggunakan aturan kalender (bukan sekadar +30 hari),
/// identik dengan semantik `time.Time.AddDate(0, months, 0)` di Go.
fn add_months(unix_sec: i64, months: i64) -> i64 {
    calendar::add_months_unix(unix_sec, months)
}

/// GenerateToken — setara `GenerateToken(unixID string, value int, expireType
/// ExpireType, privateKey string) (string, error)` di Go.
/// Menghasilkan token via Stir("<expiredUnix>|<unixID>", privateKey).
pub fn generate_token(
    unix_id: &str,
    value: i64,
    expire_type: ExpireType,
    private_key: &str,
) -> Result<String, HashGError> {
    let now = now_unix();

    let expired_at: i64 = match expire_type {
        ExpireType::Second => now + value,
        ExpireType::Minute => now + value * 60,
        ExpireType::Day => now + value * 86_400,
        ExpireType::Week => now + value * 7 * 86_400,
        ExpireType::Month => add_months(now, value),
    };

    let raw = format!("{}|{}", expired_at, unix_id);

    stir(&AnyValue::str(raw), &AnyValue::str(private_key.to_string()))
}

/// OpenToken — setara `OpenToken(token string, privateKey string) (bool,
/// string, error)` di Go. Mengembalikan (ok, payload, error_message_opsional).
pub fn open_token(token: &str, private_key: &str) -> (bool, String, Option<String>) {
    let separated = match separate(
        &AnyValue::str(token.to_string()),
        &AnyValue::str(private_key.to_string()),
    ) {
        Ok(s) => s,
        Err(_) => return (false, String::new(), Some("TOKEN_INVALID".to_string())),
    };

    let parts: Vec<&str> = separated.splitn(2, '|').collect();
    if parts.len() != 2 {
        return (
            false,
            String::new(),
            Some("INVALID_TOKEN_FORMAT".to_string()),
        );
    }

    let expired_at: i64 = match parts[0].parse() {
        Ok(v) => v,
        Err(_) => {
            return (
                false,
                String::new(),
                Some("INVALID_EXPIRED_TIMESTAMP".to_string()),
            )
        }
    };

    let now = now_unix();
    if now > expired_at {
        return (
            false,
            String::new(),
            Some("TOKEN_ALREADY_EXPIRED".to_string()),
        );
    }

    (true, parts[1].to_string(), None)
}

/* ================= CRAM — TYPES =================
   Identik dengan CRAMAlgo, CRAMStretch, CRAMOptions, cramDefaults di hashG.go.
*/

/// CRAMAlgo — algoritma HMAC yang didukung CRAM. Identik dengan `CRAMAlgo` Go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CramAlgo {
    Sha256,
    Sha512,
    Sha3_256,
    Sha3_512,
    Blake2b,
}

/// CRAMStretch — mode key stretch.
///   Pbkdf2 — PBKDF2-SHA512; cocok untuk password manusia (default)
///   Scrypt — scrypt; lebih tahan GPU/ASIC
///   Raw    — tanpa stretch; hanya HMAC-SHA512; untuk input high-entropy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CramStretch {
    Pbkdf2,
    Scrypt,
    Raw,
}

/// CRAMOptions — konfigurasi CRAM. Semua field opsional: gunakan
/// `CramOptions::default()` lalu override field yang diinginkan, identik
/// dengan pola `NewCRAMOptions()` + override di Go.
#[derive(Debug, Clone)]
pub struct CramOptions {
    /// Algoritma HMAC utama pada langkah MAC fusion. Default: Sha512.
    pub algo: Option<CramAlgo>,
    /// Ukuran digest BLAKE2b untuk secondary MAC (byte): 32 atau 64. Default: 32.
    pub blake2b_size: i64,
    /// Mode key stretch. Default: Pbkdf2.
    pub stretch: Option<CramStretch>,
    /// Jumlah iterasi untuk PBKDF2, atau dasar N untuk scrypt. Default: 10_000.
    pub iterations: i64,
    /// Pepper server-side — simpan di env var, JANGAN di database. Default: "".
    pub pepper: String,
    /// Panjang output hex (1-128 karakter). Default: 64.
    pub length: i64,
    /// Context string untuk domain separation. Default: "CRAM-v1".
    pub context: String,
}

impl Default for CramOptions {
    fn default() -> Self {
        cram_defaults()
    }
}

/// cramDefaults — nilai default yang aman, identik dengan CRAM_DEFAULTS Go.
fn cram_defaults() -> CramOptions {
    CramOptions {
        algo: Some(CramAlgo::Sha512),
        blake2b_size: 32,
        stretch: Some(CramStretch::Pbkdf2),
        iterations: 10_000,
        pepper: String::new(),
        length: 64,
        context: "CRAM-v1".to_string(),
    }
}

/* ─────────────────────────────────────────────────────────────────────────
   INTERNAL HELPERS
───────────────────────────────────────────────────────────────────────── */

fn cram_merge_defaults(mut opt: CramOptions) -> CramOptions {
    let defaults = cram_defaults();
    if opt.algo.is_none() {
        opt.algo = defaults.algo;
    }
    if opt.blake2b_size == 0 {
        opt.blake2b_size = defaults.blake2b_size;
    }
    if opt.stretch.is_none() {
        opt.stretch = defaults.stretch;
    }
    if opt.iterations == 0 {
        opt.iterations = defaults.iterations;
    }
    if opt.length == 0 {
        opt.length = defaults.length;
    }
    if opt.context.is_empty() {
        opt.context = defaults.context;
    }
    opt
}

fn cram_clamp(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// cramXorBytes — XOR dua slice byte-per-byte. Panjang output = min(len(a), len(b)).
fn cram_xor_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    let l = a.len().min(b.len());
    (0..l).map(|i| a[i] ^ b[i]).collect()
}

/// cramPrimaryMAC — HMAC dengan algoritma pilihan, kembalikan raw bytes.
/// Untuk Blake2b dipakai BLAKE2b-512 dalam keyed mode.
fn cram_primary_mac(algo: CramAlgo, key: &[u8], data: &[u8]) -> Vec<u8> {
    match algo {
        CramAlgo::Sha256 => {
            let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key)
                .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        CramAlgo::Sha3_256 => {
            let mut mac = <Hmac<Sha3_256> as KeyInit>::new_from_slice(key)
                .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        CramAlgo::Sha3_512 => {
            let mut mac = <Hmac<Sha3_512> as KeyInit>::new_from_slice(key)
                .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        CramAlgo::Blake2b => {
            // BLAKE2b dalam keyed mode bertindak sebagai MAC.
            // Batasi key ke 64 byte (persyaratan BLAKE2b-512).
            let k = if key.len() > 64 { &key[..64] } else { key };
            let mut hasher = <Blake2bMac<U64> as KeyInit>::new_from_slice(k).expect("key <= 64 byte");
            hasher.update(data);
            hasher.finalize().into_bytes().to_vec()
        }
        CramAlgo::Sha512 => {
            let mut mac = <Hmac<Sha512> as KeyInit>::new_from_slice(key)
                .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
    }
}

/// cramSecondaryMAC — BLAKE2b-keyed MAC untuk secondary MAC di CRAM.
///   size: 32 (256-bit) atau 64 (512-bit)
///   key dibatasi ke `size` byte pertama.
fn cram_secondary_mac(size: i64, key: &[u8], data: &[u8]) -> Vec<u8> {
    let k = if key.len() as i64 > size {
        &key[..size as usize]
    } else {
        key
    };

    if size == 64 {
        let mut hasher = <Blake2bMac<U64> as KeyInit>::new_from_slice(k).expect("key <= 64 byte");
        hasher.update(data);
        hasher.finalize().into_bytes().to_vec()
    } else {
        // default: 32 byte = BLAKE2b-256 (atau BLAKE2s-256 jika size selain 32/64
        // diinginkan; di Go hanya size==32 atau 64 yang dipakai, kita ikuti itu).
        let mut hasher = <Blake2bMac<U32> as KeyInit>::new_from_slice(k).expect("key <= 64 byte");
        hasher.update(data);
        hasher.finalize().into_bytes().to_vec()
    }
}

/* ─────────────────────────────────────────────────────────────────────────
   CRAM — FUNGSI UTAMA
───────────────────────────────────────────────────────────────────────── */

/// CRAM — Customizable Rapid Authentication MAC.
///
/// Output deterministik: input + combo + opts yang sama -> output yang sama.
/// JANGAN gunakan sebagai pengganti Stir/Separate bila data perlu di-decrypt.
///
/// Alur pemrosesan 4 langkah (identik dengan Go):
///   ① Pepper Blend
///   ② Key Stretch (domain separation via context)
///   ③ MAC Fusion
///   ④ Output: ambil `length` karakter pertama dari hex 128-char.
///
/// `opts` bersifat opsional, setara parameter variadic `opts ...CRAMOptions`
/// di Go — kirim `None` untuk memakai semua default.
pub fn cram(input: &AnyValue, combo: &AnyValue, opts: Option<CramOptions>) -> String {
    let opt = cram_merge_defaults(opts.unwrap_or_default());

    let input_str = to_string_value(input);
    let combo_str = to_string_value(combo);
    let length = cram_clamp(opt.length, 1, 128) as usize;
    let iters = if opt.iterations < 1 { 1 } else { opt.iterations };

    /* ── ① Pepper Blend ── */
    let pepper_key: Vec<u8> = if !opt.pepper.is_empty() {
        let mut mac = <Hmac<Sha512> as KeyInit>::new_from_slice(opt.pepper.as_bytes())
            .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
        mac.update(combo_str.as_bytes());
        mac.finalize().into_bytes().to_vec()
    } else {
        combo_str.clone().into_bytes()
    };

    // Domain separation: "{context}:{input}"
    let domain_input = format!("{}:{}", opt.context, input_str).into_bytes();

    /* ── ② Key Stretch ── */
    let stretched_key: Vec<u8> = match opt.stretch.unwrap_or(CramStretch::Pbkdf2) {
        CramStretch::Pbkdf2 => {
            let mut out = vec![0u8; 64];
            pbkdf2::pbkdf2_hmac::<Sha512>(&pepper_key, &domain_input, iters as u32, &mut out);
            out
        }
        CramStretch::Scrypt => {
            // N harus power-of-2; bulatkan ke atas dari iterations, minimum 1024.
            let raw_n = if iters < 1024 { 1024 } else { iters };
            let log_n = (raw_n as f64).log2().ceil() as u8;

            let mut out = vec![0u8; 64];
            match scrypt::Params::new(log_n, 8, 1, 64) {
                Ok(params) => {
                    if scrypt::scrypt(&pepper_key, &domain_input, &params, &mut out).is_err() {
                        // Fallback ke PBKDF2 jika scrypt gagal.
                        pbkdf2::pbkdf2_hmac::<Sha512>(
                            &pepper_key,
                            &domain_input,
                            iters as u32,
                            &mut out,
                        );
                    }
                }
                Err(_) => {
                    pbkdf2::pbkdf2_hmac::<Sha512>(&pepper_key, &domain_input, iters as u32, &mut out);
                }
            }
            out
        }
        CramStretch::Raw => {
            // Tidak ada iterasi: hanya HMAC-SHA512 satu kali.
            let mut mac = <Hmac<Sha512> as KeyInit>::new_from_slice(&pepper_key)
                .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
            mac.update(&domain_input);
            mac.finalize().into_bytes().to_vec()
        }
    };

    /* ── ③ MAC Fusion ── */
    let mac_a = cram_primary_mac(opt.algo.unwrap_or(CramAlgo::Sha512), &stretched_key, &domain_input);

    let key_for_b2 = if stretched_key.len() > 32 {
        &stretched_key[..32]
    } else {
        &stretched_key[..]
    };
    let mac_b = cram_secondary_mac(opt.blake2b_size, key_for_b2, &domain_input);

    let fused = cram_xor_bytes(&mac_a, &mac_b);

    let mut final_mac = <Hmac<Sha512> as KeyInit>::new_from_slice(&stretched_key)
        .expect("HMAC dapat diinisialisasi dengan key panjang berapa pun");
    final_mac.update(&fused);
    let final_hex = hex::encode(final_mac.finalize().into_bytes()); // selalu 128 char

    /* ── ④ Output Slice ── */
    final_hex[..length.min(final_hex.len())].to_string()
}

/* ─────────────────────────────────────────────────────────────────────────
   CRAM PRESETS — konfigurasi siap pakai untuk kasus umum
   Identik dengan CRAM_Fast, CRAM_Auth, CRAM_Heavy di Go.
───────────────────────────────────────────────────────────────────────── */

/// CRAM_Fast — untuk API key / request signing (tanpa key stretch).
/// Setara `CRAM_Fast(input, combo any, length ...int) string` di Go;
/// `length: None` artinya pakai default 64.
pub fn cram_fast(input: &AnyValue, combo: &AnyValue, length: Option<i64>) -> String {
    let l = length.filter(|&v| v > 0).unwrap_or(64);
    cram(
        input,
        combo,
        Some(CramOptions {
            stretch: Some(CramStretch::Raw),
            algo: Some(CramAlgo::Sha3_256),
            length: l,
            context: "CRAM-fast-v1".to_string(),
            ..Default::default()
        }),
    )
}

/// CRAM_Auth — untuk password / PIN hashing ringan (PBKDF2 10k + pepper).
pub fn cram_auth(input: &AnyValue, combo: &AnyValue, pepper: &str, length: Option<i64>) -> String {
    let l = length.filter(|&v| v > 0).unwrap_or(64);
    cram(
        input,
        combo,
        Some(CramOptions {
            stretch: Some(CramStretch::Pbkdf2),
            algo: Some(CramAlgo::Sha512),
            iterations: 10_000,
            pepper: pepper.to_string(),
            length: l,
            context: "CRAM-auth-v1".to_string(),
            ..Default::default()
        }),
    )
}

/// CRAM_Heavy — keamanan tinggi, setara Argon2 ringan (scrypt + SHA3-512 + BLAKE2b-64).
pub fn cram_heavy(input: &AnyValue, combo: &AnyValue, pepper: &str, length: Option<i64>) -> String {
    let l = length.filter(|&v| v > 0).unwrap_or(128);
    cram(
        input,
        combo,
        Some(CramOptions {
            stretch: Some(CramStretch::Scrypt),
            algo: Some(CramAlgo::Sha3_512),
            blake2b_size: 64,
            iterations: 16_384, // N untuk scrypt = 2^14, sudah power-of-2
            pepper: pepper.to_string(),
            length: l,
            context: "CRAM-heavy-v1".to_string(),
        }),
    )
}

/* =========================================================
   TIO TOKEN — TYPES
   Identik dengan TioHeader, TioTokenInput, TioVerifyInput, VerifyResult
   di tio_token.go.
========================================================= */

/// TioHeader — struktur header token, identik dengan TS/Go `TioHeader`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TioHeader {
    pub typ: String,
    pub alg: String,
    pub iat: i64,
    pub exp: i64,
    pub jti: String,
}

/// TioTokenInput — parameter untuk membuat token.
/// `json_payload` setara field `JSON any` di Go (bisa `map[string]any` atau
/// struct apa pun) — di Rust kita pakai `serde_json::Value` agar fleksibel.
pub struct TioTokenInput {
    pub key: String,
    pub expire_type: ExpireType,
    pub time: i64,
    pub json_payload: Value,
    /// Opsional, default "".
    pub pepper: String,
}

/// TioVerifyInput — parameter untuk memverifikasi token.
pub struct TioVerifyInput {
    pub token: String,
    pub key: String,
    /// Opsional, default "".
    pub pepper: String,
}

/// VerifyResult — hasil verifikasi token.
#[derive(Debug, Clone)]
pub struct VerifyResult {
    pub payload: HashMap<String, Value>,
    pub valid: bool,
    pub message: String,
}

/* =========================================================
   ERRORS
   Identik dengan blok const Err* di tio_token.go.
========================================================= */

pub const ERR_TOKEN_INVALID_FORMAT: &str = "TOKEN_INVALID_FORMAT";
pub const ERR_TOKEN_INVALID_ENCODING: &str = "TOKEN_INVALID_ENCODING";
pub const ERR_TOKEN_INVALID_JSON: &str = "TOKEN_INVALID_JSON";
pub const ERR_TOKEN_INVALID_HEADER: &str = "TOKEN_INVALID_HEADER";
pub const ERR_TOKEN_INVALID_TYPE: &str = "TOKEN_INVALID_TYPE";
pub const ERR_TOKEN_INVALID_ALGORITHM: &str = "TOKEN_INVALID_ALGORITHM";
pub const ERR_TOKEN_INVALID_EXPIRE: &str = "TOKEN_INVALID_EXPIRE";
pub const ERR_TOKEN_INVALID_ISSUED_AT: &str = "TOKEN_INVALID_ISSUED_AT";
pub const ERR_TOKEN_INVALID_JTI: &str = "TOKEN_INVALID_JTI";
pub const ERR_TOKEN_INVALID_SIGNATURE: &str = "TOKEN_INVALID_SIGNATURE";
pub const ERR_TOKEN_EXPIRED: &str = "TOKEN_EXPIRED";

/* =========================================================
   BASE64 URL HELPERS
   Identik dengan base64url() dan unbase64url() di TS/Go (toBase64URL /
   fromBase64URL).
========================================================= */

/// toBase64URL — encode string ke base64url tanpa padding.
fn to_base64_url(input: &str) -> Result<String, HashGError> {
    if input.is_empty() {
        return Err(HashGError::EmptyInput);
    }
    Ok(B64_URL_NO_PAD.encode(input.as_bytes()))
}

/// fromBase64URL — decode base64url string kembali ke string asli.
fn from_base64_url(input: &str) -> Result<String, HashGError> {
    let decoded = B64_URL_NO_PAD
        .decode(input.as_bytes())
        .map_err(|_| HashGError::Other("BASE64_DECODE_FAILED".to_string()))?;
    String::from_utf8(decoded).map_err(|_| HashGError::Other("BASE64_DECODE_FAILED".to_string()))
}

/* =========================================================
   TIMING SAFE COMPARE
   Identik dengan safeEqual() di TS/Go.
========================================================= */

fn safe_equal(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    ab.ct_eq(bb).into()
}

/* =========================================================
   DATE HELPERS
   Identik dengan addMonths() dan makeExpire() di TS/Go.
========================================================= */

/// makeExpire — hitung unix timestamp expired dari sekarang.
fn make_expire(exp_type: ExpireType, value: i64) -> Result<i64, HashGError> {
    let now = now_unix();

    let result = match exp_type {
        ExpireType::Second => now + value,
        ExpireType::Minute => now + value * 60,
        ExpireType::Day => now + value * 86_400,
        ExpireType::Week => now + value * 7 * 86_400,
        ExpireType::Month => add_months(now, value),
    };
    Ok(result)
}

/* =========================================================
   RANDOM JTI
   Identik dengan crypto.randomBytes(12).toString("hex") di TS/Go.
========================================================= */

fn random_jti() -> Result<String, HashGError> {
    let mut b = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut b);
    Ok(hex::encode(b))
}

/* =========================================================
   CRAM SIGNATURE HELPER
   Selalu gunakan config yang sama di create & verify.
   Identik dengan cramSign() di TS/Go.
========================================================= */

fn cram_sign(body: &str, key: &str, pepper: &str) -> String {
    cram(
        &AnyValue::str(body.to_string()),
        &AnyValue::str(key.to_string()),
        Some(CramOptions {
            algo: Some(CramAlgo::Sha512),
            stretch: Some(CramStretch::Pbkdf2),
            iterations: 100_000,
            pepper: pepper.to_string(),
            context: "json-token:v1".to_string(),
            length: 128,
            ..Default::default()
        }),
    )
}

/* =========================================================
   TOKEN CREATE
   Identik dengan TioToken() di TS/Go.

   Format: header64.signature.payload64
   (bukan JWT standard header.payload.sig — signature di tengah agar
    payload64 tidak mudah di-strip tanpa invalidate signature)
========================================================= */

/// TioToken — buat token baru.
pub fn tio_token(input: TioTokenInput) -> Result<String, HashGError> {
    let now = now_unix();

    // Hitung expiry.
    let exp = make_expire(input.expire_type, input.time)?;

    // Generate JTI unik.
    let jti = random_jti()?;

    // Build header.
    let header = TioHeader {
        typ: "JTK".to_string(),
        alg: "CRAM-SHA512".to_string(),
        iat: now,
        exp,
        jti,
    };

    let header_json = serde_json::to_string(&header)
        .map_err(|_| HashGError::Other("HEADER_MARSHAL_FAILED".to_string()))?;
    let header64 = to_base64_url(&header_json)?;

    // Build payload.
    let payload_json = serde_json::to_string(&input.json_payload)
        .map_err(|_| HashGError::Other("PAYLOAD_MARSHAL_FAILED".to_string()))?;
    let payload64 = if payload_json.is_empty() {
        String::new()
    } else {
        to_base64_url(&payload_json)?
    };

    // Sign: body = header64 + "." + payload64.
    let body = format!("{}.{}", header64, payload64);
    let signature = cram_sign(&body, &input.key, &input.pepper);

    // Format: header64.signature.payload64
    Ok(format!("{}.{}.{}", header64, signature, payload64))
}

/* =========================================================
   TOKEN VERIFY
   Identik dengan TioVerification() di TS/Go.
========================================================= */

/// TioVerification — verifikasi token dan kembalikan payload.
pub fn tio_verification(input: TioVerifyInput) -> VerifyResult {
    fn fail(msg: &str) -> VerifyResult {
        VerifyResult {
            payload: HashMap::new(),
            valid: false,
            message: msg.to_string(),
        }
    }

    // Split token.
    let parts: Vec<&str> = input.token.split('.').collect();
    if parts.len() != 3 {
        return fail(ERR_TOKEN_INVALID_FORMAT);
    }

    let header64 = parts[0];
    let signature = parts[1];
    let payload64 = parts[2];

    if header64.is_empty() || signature.is_empty() || payload64.is_empty() {
        return fail(ERR_TOKEN_INVALID_FORMAT);
    }

    // Decode header.
    let header_raw = match from_base64_url(header64) {
        Ok(s) => s,
        Err(_) => return fail(ERR_TOKEN_INVALID_ENCODING),
    };

    // Decode payload.
    let payload_raw = match from_base64_url(payload64) {
        Ok(s) => s,
        Err(_) => return fail(ERR_TOKEN_INVALID_ENCODING),
    };

    // Parse header JSON.
    let header: TioHeader = match serde_json::from_str(&header_raw) {
        Ok(h) => h,
        Err(_) => return fail(ERR_TOKEN_INVALID_JSON),
    };

    // Parse payload JSON.
    let payload: HashMap<String, Value> = match serde_json::from_str(&payload_raw) {
        Ok(p) => p,
        Err(_) => return fail(ERR_TOKEN_INVALID_JSON),
    };

    /* ===================================================== */
    /* HEADER VALIDATION (urutan sama dengan TS/Go)           */
    /* ===================================================== */

    if header.typ != "JTK" {
        return fail(ERR_TOKEN_INVALID_TYPE);
    }

    if header.alg != "CRAM-SHA512" {
        return fail(ERR_TOKEN_INVALID_ALGORITHM);
    }

    if header.exp == 0 {
        return fail(ERR_TOKEN_INVALID_EXPIRE);
    }

    if header.iat == 0 {
        return fail(ERR_TOKEN_INVALID_ISSUED_AT);
    }

    if header.jti.is_empty() {
        return fail(ERR_TOKEN_INVALID_JTI);
    }

    /* ===================================================== */
    /* SIGNATURE VERIFY                                       */
    /* ===================================================== */

    let body = format!("{}.{}", header64, payload64);
    let expected = cram_sign(&body, &input.key, &input.pepper);

    if !safe_equal(signature, &expected) {
        return fail(ERR_TOKEN_INVALID_SIGNATURE);
    }

    /* ===================================================== */
    /* EXPIRE CHECK                                           */
    /* ===================================================== */

    let now = now_unix();
    if now >= header.exp {
        return fail(ERR_TOKEN_EXPIRED);
    }

    VerifyResult {
        payload,
        valid: true,
        message: "SUCCEED".to_string(),
    }
}

/* =========================================================
   CONVENIENCE: TioTokenMeta
   Bonus — baca header tanpa verifikasi (untuk debugging / logging).
========================================================= */

/// TioTokenMeta — baca header token tanpa verifikasi signature.
/// JANGAN gunakan untuk keputusan security — gunakan TioVerification.
pub fn tio_token_meta(token: &str) -> Result<TioHeader, HashGError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(HashGError::Other(ERR_TOKEN_INVALID_FORMAT.to_string()));
    }

    let header_raw = from_base64_url(parts[0])
        .map_err(|_| HashGError::Other(ERR_TOKEN_INVALID_ENCODING.to_string()))?;

    let header: TioHeader = serde_json::from_str(&header_raw)
        .map_err(|_| HashGError::Other(ERR_TOKEN_INVALID_JSON.to_string()))?;

    Ok(header)
}

/* =========================================================
   CONVENIENCE: TioTokenIsExpired
   Bonus — cek expired tanpa verifikasi signature.
========================================================= */

/// TioTokenIsExpired — cek apakah token sudah expired (tanpa verifikasi).
/// Gunakan ini hanya untuk UX hint, bukan security check.
pub fn tio_token_is_expired(token: &str) -> bool {
    match tio_token_meta(token) {
        Ok(meta) => now_unix() >= meta.exp,
        Err(_) => true,
    }
}

/* =========================================================
   CONVENIENCE: TioTokenTTL
   Bonus — sisa waktu hidup token dalam detik.
========================================================= */

/// TioTokenTTL — sisa detik sebelum token expired. Negatif berarti sudah expired.
pub fn tio_token_ttl(token: &str) -> i64 {
    match tio_token_meta(token) {
        Ok(meta) => meta.exp - now_unix(),
        Err(_) => -1,
    }
}

/* =========================================================
   CONVENIENCE: TioTokenRemainingString
   Bonus — sisa waktu hidup dalam format human-readable.
========================================================= */

/// TioTokenRemainingString — sisa waktu dalam format "2h 30m 15s".
pub fn tio_token_remaining_string(token: &str) -> String {
    let ttl = tio_token_ttl(token);

    if ttl <= 0 {
        return "expired".to_string();
    }

    let hours = ttl / 3600;
    let minutes = (ttl % 3600) / 60;
    let seconds = ttl % 60;

    if hours > 0 {
        return format!("{}h {}m {}s", hours, minutes, seconds);
    }

    if minutes > 0 {
        return format!("{}m {}s", minutes, seconds);
    }

    format!("{}s", seconds)
}

// Tests in separate file: src/tests.rs
#[cfg(test)]
mod tests;
