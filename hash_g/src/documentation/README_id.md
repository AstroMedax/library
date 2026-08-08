# hash_g Documentation (Bahasa Indonesia)

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 29 pass

Pustaka kriptografi all-in-one: hash, Base64, HMAC, enkripsi multi-layer, password hashing (Argon2id), CRAM authentication, dan JSON token system. Port dari paket Go `hashG` (hashG.go + tio_token.go).

---

## Daftar Isi

- [Instalasi](#instalasi)
- [Modul](#modul)
  - [1. Hash](#1-hash)
  - [2. Base64](#2-base64)
  - [3. HMAC (HSM)](#3-hmac-hsm)
  - [4. Multi-Layer Encryption (Stir/Separate)](#4-multi-layer-encryption-stirseparate)
  - [5. Random](#5-random)
  - [6. Argon2 Password Hashing (APS)](#6-argon2-password-hashing-aps)
  - [7. Simple Token (GenerateToken/OpenToken)](#7-simple-token-generatetokenopentoken)
  - [8. CRAM](#8-cram)
  - [9. TioToken (JSON Token)](#9-tiotoken-json-token)
  - [10. Utility](#10-utility)
- [Tipe Data](#tipe-data)
- [Konstanta](#konstanta)
- [Error Handling](#error-handling)
- [Perbandingan dengan Go](#perbandingan-dengan-go)
- [Dependensi](#dependensi)
- [License](#license)

---

## Instalasi

```toml
# Cargo.toml
[dependencies]
hash_g = { path = "library/hash_g" }
```

```rust
use hash_g::*;
```

---

## Modul

### 1. Hash

13 fungsi hash — semua `input: &str` → `String` (hex lowercase).

```rust
use hash_g::{md5, sha1, sha224, sha256, sha384, sha512,
             sha3_224, sha3_256, sha3_384, sha3_512,
             ripemd160, blake2b512, blake2s256};
```

#### Fungsi

| Fungsi | Algoritma | Output Length (hex) | Contoh Output |
|--------|-----------|---------------------|---------------|
| `md5("abc")` | MD5 | 32 | `900150983cd24fb0d6963f7d28e17f72` |
| `sha1("abc")` | SHA-1 | 40 | `a9993e364706816aba3e25717850c26c9cd0d89d` |
| `sha224("abc")` | SHA-224 | 56 | `23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7` |
| `sha256("abc")` | SHA-256 | 64 | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| `sha384("abc")` | SHA-384 | 96 | `cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7` |
| `sha512("abc")` | SHA-512 | 128 | `ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f` |
| `sha3_224("abc")` | SHA3-224 | 56 | `e642824c3f8cb273f440c95569d2b04676d1e85a409bba7eab4e1e25c40131e6` |
| `sha3_256("abc")` | SHA3-256 | 64 | `3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532` |
| `sha3_384("abc")` | SHA3-384 | 96 | `ec01498288516fc926459f268c0c056bd89147faf890123bc6ff7c516bdcad123c321402b2da93f1a90e6f0b6c6a0d58` |
| `sha3_512("abc")` | SHA3-512 | 128 | `b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0` |
| `ripemd160("test")` | RIPEMD-160 | 40 | `5e52fee47e6b070565f74372468cdc699de89107` |
| `blake2b512("test")` | BLAKE2b-512 | 128 | _(128 karakter hex)_ |
| `blake2s256("test")` | BLAKE2s-256 | 64 | _(64 karakter hex)_ |

#### Contoh Pemakaian

```rust
use hash_g::{sha256, blake2b512};

let hash = sha256("password123");
println!("SHA-256: {}", hash);
// Output: SHA-256: ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f

let blake = blake2b512("hello world");
println!("BLAKE2b-512 panjang: {} karakter", blake.len());
// Output: BLAKE2b-512 panjang: 128 karakter
```

---

### 2. Base64

Encode/decode Base64 standar (dengan padding `=`).

```rust
use hash_g::{base64_encode, base64_decode};
```

#### Fungsi

| Fungsi | Parameter | Return | Error |
|--------|-----------|--------|-------|
| `base64_encode(value)` | `&str` | `Result<String, HashGError>` | `EmptyInput` |
| `base64_decode(value)` | `&str` | `Result<String, HashGError>` | `EmptyInput`, `InvalidBase64` |

#### Contoh

```rust
// Cara 1: match
let encoded = match base64_encode("Halo, dunia!") {
    Ok(v) => v,
    Err(e) => panic!("base64_encode gagal: {}", e),
};
println!("{}", encoded);
// Output: SGFsbywgZHVuaWEh

// Cara 2: expect (crash dengan pesan jelas)
let decoded = base64_decode(&encoded).expect("base64_decode harus berhasil");
println!("{}", decoded);
// Output: Halo, dunia!

// Mendukung Unicode
let emoji = base64_encode("Hello 🌏").expect("encode emoji harus berhasil");
let back = base64_decode(&emoji).expect("decode emoji harus berhasil");
assert_eq!(back, "Hello 🌏");

// Error: input kosong
assert!(base64_encode("").is_err());
```

---

### 3. HMAC (HSM)

HMAC-SHA512 → SHA-512 rehash → ambil `length` hex karakter.

```rust
use hash_g::hsm;
```

#### Fungsi

```rust
pub fn hsm(input: &str, length: i64, combination: &str) -> String
```

| Parameter | Tipe | Keterangan |
|-----------|------|------------|
| `input` | `&str` | Data yang akan di-hash |
| `length` | `i64` | Panjang output hex (1-128). 0 atau negatif → default 64 |
| `combination` | `&str` | Key HMAC |

#### Contoh

```rust
// Default length (64)
let h1 = hsm("data", 0, "combo");
assert_eq!(h1.len(), 64);

// Custom length
let h2 = hsm("data", 32, "combo");
assert_eq!(h2.len(), 32);

// Dicapped ke 128
let h3 = hsm("data", 999, "combo");
assert_eq!(h3.len(), 128);

// Beda combination → beda output
assert_ne!(hsm("data", 32, "key1"), hsm("data", 32, "key2"));
```

---

### 4. Multi-Layer Encryption (Stir/Separate)

Enkripsi/dekripsi multi-layer 4 lapisan keamanan. Output Base64URL tanpa padding.

```rust
use hash_g::{stir, separate, AnyValue};
```

#### Arsitektur Keamanan

```
Input → ① XOR Obfuscation → ② AES-256-GCM → ③ XChaCha20-Poly1305 → ④ BLAKE2b-HMAC → Base64URL
```

| Layer | Fungsi | Keterangan |
|-------|--------|------------|
| 1 | XOR Obfuscation | XOR byte-per-byte dengan key dari HMAC |
| 2 | AES-256-GCM | Enkripsi simetris authenticated |
| 3 | XChaCha20-Poly1305 | Enkripsi simetris authenticated (nonce 192-bit) |
| 4 | BLAKE2b-256 HMAC | Integrity verification |

**Key Derivation:** BLAKE2b-512 keyed (pre-hash) → PBKDF2-SHA3-256 (50.000 iterasi) → 3 key terpisah (AES, ChaCha, HMAC)

#### Fungsi

| Fungsi | Parameter | Return | Keterangan |
|--------|-----------|--------|------------|
| `stir(text, private_key)` | `&AnyValue, &AnyValue` | `Result<String, HashGError>` | Enkripsi |
| `separate(text, private_key)` | `&AnyValue, &AnyValue` | `Result<String, HashGError>` | Dekripsi |

#### Format Biner (sebelum Base64URL)

```
version(1B) | salt(24B) | nonce1(12B) | nonce2(24B) | ciphertext | mac(32B)
```

#### Contoh

```rust
use hash_g::{stir, separate, AnyValue};

// Enkripsi
let plaintext = AnyValue::str("Rahasia negara: 12345!!");
let key = AnyValue::str("super-secret-key");

let encrypted = match stir(&plaintext, &key) {
    Ok(v) => v,
    Err(e) => panic!("stir gagal: {}", e),
};
println!("Terenkripsi: {}", encrypted);
// Output: terenkripsi (Base64URL, setiap run beda karena random salt+nonce)

// Dekripsi
let decrypted = separate(
    &AnyValue::str(encrypted.clone()),
    &key
).expect("separate harus berhasil");
println!("Terenkripsi: {}", decrypted);
// Output: Terenkripsi: Rahasia negara: 12345!!

// Non-deterministic: setiap enkripsi menghasilkan output berbeda
let encrypted2 = stir(&plaintext, &key).expect("stir kedua harus berhasil");
assert_ne!(encrypted, encrypted2);
// Tapi keduanya bisa di-dekripsi ke plaintext yang sama
assert_eq!(
    separate(&AnyValue::str(encrypted2), &key).expect("separate kedua harus berhasil"),
    "Rahasia negara: 12345!!"
);

// Error: key kosong
let err = stir(&plaintext, &AnyValue::str(""));
assert_eq!(err, Err(HashGError::InvalidKey));

// Error: key salah
let wrong = separate(&AnyValue::str(encrypted), &AnyValue::str("key-salah"));
assert!(wrong.is_err());
```

---

### 5. Random

Generate string random dari charset yang ditentukan.

```rust
use hash_g::random;
```

#### Fungsi

```rust
pub fn random(length: i64, chars: &str) -> String
```

| Parameter | Tipe | Default |
|-----------|------|---------|
| `length` | `i64` | 0 atau negatif → 20 |
| `chars` | `&str` | `""` → `a-z A-Z 0-9` |

#### Contoh

```rust
// Default (alfanumerik, panjang 20)
let r1 = random(0, "");
assert_eq!(r1.len(), 20);

// Custom panjang
let r2 = random(10, "");
assert_eq!(r2.len(), 10);

// Custom charset
let r3 = random(50, "ab");
assert_eq!(r3.len(), 50);
assert!(r3.chars().all(|c| c == 'a' || c == 'b'));

// Hex random
let hex = random(16, "0123456789abcdef");
assert_eq!(hex.len(), 16);
```

---

### 6. Argon2 Password Hashing (APS)

Password hashing menggunakan Argon2id dengan pepper server-side.

```rust
use hash_g::{aps_lock, aps_unlock, AnyValue};
```

#### Fungsi

| Fungsi | Parameter | Return |
|--------|-----------|--------|
| `aps_lock(value)` | `&AnyValue` | `Result<String, HashGError>` |
| `aps_unlock(token, value)` | `&str, &AnyValue` | `bool` |

#### Format Token

```
APS1.<base64url>
```

Biner di dalam base64url:
```
version(1B) | memory(4B,BE) | iterations(4B,BE) | parallelism(1B) | salt(16B) | hash(32B)
```

#### Parameter Default

| Parameter | Nilai |
|-----------|-------|
| Memory | 8192 KB (8 MB) |
| Iterations | 2 |
| Parallelism | 2 |
| Key Length | 32 byte |
| Pepper | `CHANGE_ME_SECRET_SERVER_SIDE` |

#### Contoh

```rust
use hash_g::{aps_lock, aps_unlock, AnyValue};

// Hash password — gunakan match untuk handle error
let token = match aps_lock(&AnyValue::str("password123")) {
    Ok(t) => t,
    Err(e) => panic!("aps_lock gagal: {}", e),
};
println!("{}", token);
// Output: APS1.AQAAAAIAAAABAAAA... (panjang ~90 karakter)

assert!(token.starts_with("APS1."));

// Verifikasi password yang benar
assert!(aps_unlock(&token, &AnyValue::str("password123")));

// Verifikasi password yang salah
assert!(!aps_unlock(&token, &AnyValue::str("password_salah")));

// Token tidak valid
assert!(!aps_unlock("BUKAN_TOKEN", &AnyValue::str("x")));
```

---

### 7. Simple Token (GenerateToken/OpenToken)

Token sederhana: `"<expiredUnix>|<unixID>"` dienkripsi dengan Stir.

```rust
use hash_g::{generate_token, open_token, ExpireType};
```

#### Fungsi

| Fungsi | Parameter | Return |
|--------|-----------|--------|
| `generate_token(unix_id, value, expire_type, private_key)` | `&str, i64, ExpireType, &str` | `Result<String, HashGError>` |
| `open_token(token, private_key)` | `&str, &str` | `(bool, String, Option<String>)` |

`open_token` return: `(ok, payload, error_message_opsional)`

#### ExpireType

| Varian | Keterangan | Contoh value |
|--------|------------|--------------|
| `ExpireType::Second` | Detik | `30` → 30 detik dari sekarang |
| `ExpireType::Minute` | Menit | `5` → 5 menit dari sekarang |
| `ExpireType::Day` | Hari | `7` → 7 hari dari sekarang |
| `ExpireType::Week` | Minggu | `4` → 4 minggu dari sekarang |
| `ExpireType::Month` | Bulan (kalender-aware) | `1` → 1 bulan dari sekarang |

#### Contoh

```rust
use hash_g::{generate_token, open_token, ExpireType};

// Buat token — gunakan match untuk handle error
let token = match generate_token(
    "user-42",
    5,
    ExpireType::Minute,
    "private-key"
) {
    Ok(t) => t,
    Err(e) => panic!("generate_token gagal: {}", e),
};
println!("Token: {}", &token[..50]);
// Output: Token: (base64 encrypted string, ~200 karakter)

// Buka token
let (ok, payload, err) = open_token(&token, "private-key");
assert!(ok);
assert_eq!(payload, "user-42");
assert!(err.is_none());

// Key salah
let (ok, _, err) = open_token(&token, "key-salah");
assert!(!ok);
match err {
    Some(msg) => assert_eq!(msg, "TOKEN_INVALID"),
    None => panic!("expected TOKEN_INVALID error"),
}

// Token sudah expired
let expired = match generate_token("user-99", -10, ExpireType::Second, "key") {
    Ok(t) => t,
    Err(e) => panic!("generate_token gagal: {}", e),
};
let (ok, _, err) = open_token(&expired, "key");
assert!(!ok);
match err {
    Some(msg) => assert_eq!(msg, "TOKEN_ALREADY_EXPIRED"),
    None => panic!("expected TOKEN_ALREADY_EXPIRED error"),
}
```

---

### 8. CRAM

CRAM (Customizable Rapid Authentication MAC) — hash deterministik 4 langkah.

```rust
use hash_g::{cram, cram_fast, cram_auth, cram_heavy, AnyValue, CramOptions, CramAlgo, CramStretch};
```

#### Alur Pemrosesan

```
Input → ① Pepper Blend → ② Key Stretch → ③ MAC Fusion → ④ Output Slice
```

| Langkah | Fungsi | Keterangan |
|---------|--------|------------|
| ① Pepper Blend | HMAC-SHA512(combo, pepper) | Gabung combo dengan pepper |
| ② Key Stretch | PBKDF2/Scrypt/Raw | Domain separation: `{context}:{input}` |
| ③ MAC Fusion | Primary MAC XOR Secondary MAC → Final HMAC | Dual MAC untuk keamanan |
| ④ Output Slice | Ambil `length` hex chars | Dari 128 char hex |

#### Fungsi Utama

```rust
pub fn cram(input: &AnyValue, combo: &AnyValue, opts: Option<CramOptions>) -> String
```

#### CramOptions

| Field | Tipe | Default | Keterangan |
|-------|------|---------|------------|
| `algo` | `Option<CramAlgo>` | `Sha512` | Algoritma MAC utama |
| `blake2b_size` | `i64` | `32` | Ukuran BLAKE2b (32 atau 64 byte) |
| `stretch` | `Option<CramStretch>` | `Pbkdf2` | Mode key stretch |
| `iterations` | `i64` | `10_000` | Iterasi PBKDF2/scrypt N |
| `pepper` | `String` | `""` | Pepper server-side |
| `length` | `i64` | `64` | Panjang output (1-128) |
| `context` | `String` | `"CRAM-v1"` | Domain separation |

#### CramAlgo

`Sha256`, `Sha512`, `Sha3_256`, `Sha3_512`, `Blake2b`

#### CramStretch

| Varian | Keterangan |
|--------|------------|
| `Pbkdf2` | PBKDF2-SHA512, cocok untuk password manusia |
| `Scrypt` | Scrypt, lebih tahan GPU/ASIC |
| `Raw` | Tanpa stretch, hanya HMAC-SHA512, untuk high-entropy input |

#### Preset

| Preset | Stretch | Algo | Blake2b | Iterasi | Default Length | Context |
|--------|---------|------|---------|---------|----------------|---------|
| `cram_fast` | Raw | SHA3-256 | 32 | — | 64 | `CRAM-fast-v1` |
| `cram_auth` | PBKDF2 | SHA512 | 32 | 10.000 | 64 | `CRAM-auth-v1` |
| `cram_heavy` | Scrypt | SHA3-512 | 64 | 16.384 | 128 | `CRAM-heavy-v1` |

#### Contoh

```rust
use hash_g::{cram, cram_fast, cram_auth, cram_heavy, AnyValue};

let input = AnyValue::str("payload");
let combo = AnyValue::str("secret");

// Default (SHA512 + PBKDF2, 64 char)
let h = cram(&input, &combo, None);
assert_eq!(h.len(), 64);

// Deterministic: input + combo sama → output sama
let h2 = cram(&input, &combo, None);
assert_eq!(h, h2);

// Beda combo → beda output
let h3 = cram(&input, &AnyValue::str("lain"), None);
assert_ne!(h, h3);

// Custom length
let h4 = cram(&input, &combo, Some(CramOptions { length: 32, ..Default::default() }));
assert_eq!(h4.len(), 32);

// CRAM Fast (tanpa key stretch, untuk API key)
let fast = cram_fast(&input, &combo, None);
assert_eq!(fast.len(), 64);

// CRAM Auth (PBKDF2 + pepper, untuk password)
let auth = cram_auth(&input, &combo, "pepper-server", None);
assert_eq!(auth.len(), 64);

// CRAM Heavy (scrypt, untuk keamanan tinggi)
let heavy = cram_heavy(&input, &combo, "pepper-server", Some(32));
assert_eq!(heavy.len(), 32);
```

---

### 9. TioToken (JSON Token)

JSON token system — format `header64.signature.payload64` (bukan JWT standar).

```rust
use hash_g::{tio_token, tio_verification, tio_token_meta,
             tio_token_is_expired, tio_token_ttl, tio_token_remaining_string,
             TioTokenInput, TioVerifyInput, ExpireType};
use serde_json::json;
```

#### Struktur Token

```
header64.signature.payload64
 │           │          │
 │           │          └── Payload JSON → Base64URL (tanpa padding)
 │           └── CRAM-SHA512 signature (128 hex chars)
 └── Header JSON → Base64URL (tanpa padding)
```

#### Header Format

```json
{
  "typ": "JTK",
  "alg": "CRAM-SHA512",
  "iat": 1700000000,
  "exp": 1700086400,
  "jti": "a1b2c3d4e5f6"
}
```

#### Fungsi

| Fungsi | Parameter | Return | Keterangan |
|--------|-----------|--------|------------|
| `tio_token(input)` | `TioTokenInput` | `Result<String, HashGError>` | Buat token |
| `tio_verification(input)` | `TioVerifyInput` | `VerifyResult` | Verifikasi token |
| `tio_token_meta(token)` | `&str` | `Result<TioHeader, HashGError>` | Baca header (tanpa verifikasi) |
| `tio_token_is_expired(token)` | `&str` | `bool` | Cek expired (tanpa verifikasi) |
| `tio_token_ttl(token)` | `&str` | `i64` | Sisa detik (negatif = expired) |
| `tio_token_remaining_string(token)` | `&str` | `String` | Format human-readable |

#### Tipe Data

```rust
pub struct TioTokenInput {
    pub key: String,              // Kunci signing
    pub expire_type: ExpireType,  // Tipe expiry
    pub time: i64,                // Durasi
    pub json_payload: Value,      // Payload JSON
    pub pepper: String,           // Pepper opsional
}

pub struct TioVerifyInput {
    pub token: String,  // Token untuk diverifikasi
    pub key: String,    // Kunci signing
    pub pepper: String, // Pepper yang sama saat create
}

pub struct VerifyResult {
    pub payload: HashMap<String, Value>,  // Payload dari token
    pub valid: bool,                       // Status validasi
    pub message: String,                   // "SUCCEED" atau error
}

pub struct TioHeader {
    pub typ: String,   // "JTK"
    pub alg: String,   // "CRAM-SHA512"
    pub iat: i64,      // Issued at (unix)
    pub exp: i64,      // Expiration (unix)
    pub jti: String,   // Unique ID
}
```

#### Contoh Lengkap

```rust
use hash_g::{tio_token, tio_verification, tio_token_meta,
             tio_token_is_expired, tio_token_ttl, tio_token_remaining_string,
             TioTokenInput, TioVerifyInput, ExpireType};
use serde_json::json;

// === BUAT TOKEN — gunakan match untuk handle error ===
let token = match tio_token(TioTokenInput {
    key: "app-secret".to_string(),
    expire_type: ExpireType::Day,
    time: 1,
    json_payload: json!({
        "userID": "123",
        "role": "admin"
    }),
    pepper: "pepper-123".to_string(),
}) {
    Ok(t) => t,
    Err(e) => panic!("tio_token gagal: {}", e),
};

println!("Token: {}", &token[..80]);
// Output: Token: eyJ0eXAiOiJKVEsiLC... (format header64.signature.payload64)

// === VERIFIKASI ===
let result = tio_verification(TioVerifyInput {
    token: token.clone(),
    key: "app-secret".to_string(),
    pepper: "pepper-123".to_string(),
});

assert!(result.valid);
assert_eq!(result.message, "SUCCEED");
assert_eq!(result.payload["userID"], "123");
assert_eq!(result.payload["role"], "admin");

// === KEY SALAH ===
let result = tio_verification(TioVerifyInput {
    token: token.clone(),
    key: "kunci-salah".to_string(),
    pepper: "".to_string(),
});
assert!(!result.valid);
assert_eq!(result.message, "TOKEN_INVALID_SIGNATURE");

// === CEK META (tanpa verifikasi) ===
let meta = tio_token_meta(&token).expect("tio_token_meta harus berhasil");
assert_eq!(meta.typ, "JTK");
assert_eq!(meta.alg, "CRAM-SHA512");
assert!(!meta.jti.is_empty());

// === CEK EXPIRED ===
assert!(!tio_token_is_expired(&token));  // masih aktif

// === CEK TTL ===
let ttl = tio_token_ttl(&token);
assert!(ttl > 0);

// === SISA WAKTU (human-readable) ===
let remaining = tio_token_remaining_string(&token);
println!("Sisa waktu: {}", remaining);
// Output: Sisa waktu: 23h 59m 45s (contoh)

// === TOKEN SUDAH EXPIRED ===
let expired = match tio_token(TioTokenInput {
    key: "app-secret".to_string(),
    expire_type: ExpireType::Second,
    time: -10,
    json_payload: json!({"a": 1}),
    pepper: "".to_string(),
}) {
    Ok(t) => t,
    Err(e) => panic!("tio_token expired gagal: {}", e),
};

assert!(tio_token_is_expired(&expired));
assert_eq!(tio_token_remaining_string(&expired), "expired");
```

---

### 10. Utility

```rust
use hash_g::{now_unix, to_string_value, AnyValue};
```

#### Fungsi

| Fungsi | Parameter | Return | Keterangan |
|--------|-----------|--------|------------|
| `now_unix()` | — | `i64` | Unix timestamp sekarang (detik) |
| `to_string_value(v)` | `&AnyValue` | `String` | Konversi AnyValue ke String |

```rust
let now = now_unix();
println!("Sekarang: {}", now);
// Output: Sekarang: 1700000000

let s = to_string_value(&AnyValue::Int(42));
assert_eq!(s, "42");

let s = to_string_value(&AnyValue::Bool(true));
assert_eq!(s, "true");
```

---

## Tipe Data

### AnyValue

Tipe universal yang bisa menerima berbagai macam nilai (seperti `any` di Go).

```rust
pub enum AnyValue {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Lazy(Box<dyn Fn() -> AnyValue>),  // Closure deferred
}
```

#### Implementasi `From`

```rust
let v1: AnyValue = "hello".into();        // From<&str>
let v2: AnyValue = String::from("x").into(); // From<String>
let v3: AnyValue = 42i64.into();          // From<i64>
let v4: AnyValue = 3.14f64.into();        // From<f64>
let v5: AnyValue = true.into();           // From<bool>

// Factory method
let v6 = AnyValue::str("hello");

// Lazy evaluation
let v7 = AnyValue::Lazy(Box::new(|| AnyValue::Str("computed".to_string())));
```

### ExpireType

```rust
pub enum ExpireType {
    Second,
    Minute,
    Day,
    Week,
    Month,
}
```

### CramAlgo

```rust
pub enum CramAlgo {
    Sha256,
    Sha512,
    Sha3_256,
    Sha3_512,
    Blake2b,
}
```

### CramStretch

```rust
pub enum CramStretch {
    Pbkdf2,  // PBKDF2-SHA512 (default)
    Scrypt,  // Scrypt (GPU/ASIC resistant)
    Raw,     // Tanpa stretch
}
```

---

## Konstanta

```rust
// Multi-Layer Encryption
pub const SALT_SIZE: usize = 24;         // 192-bit salt
pub const NONCE_AES_SIZE: usize = 12;    // AES-GCM nonce
pub const NONCE_CHA_SIZE: usize = 24;    // XChaCha20-Poly1305 nonce
pub const HMAC_SIZE: usize = 32;         // 256-bit HMAC
pub const VERSION_BYTE: u8 = 3;          // Version 3: Optimized

// Argon2 Password (APS)
pub const APS_PEPPER: &[u8] = b"CHANGE_ME_SECRET_SERVER_SIDE";
pub const APS_MEMORY: u32 = 8192;        // 8 MB
pub const APS_ITERATIONS: u32 = 2;
pub const APS_PARALLELISM: u32 = 2;
pub const APS_KEY_LEN: usize = 32;

// Token Error Constants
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
```

---

## Error Handling

### HashGError

```rust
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
    Other(String),
}
```

| Varian | Tampilan | Fungsi Terkait |
|--------|----------|----------------|
| `InvalidFormat` | `INVALID_FORMAT` | `separate` |
| `InvalidSalt` | `INVALID_SALT` | `separate` |
| `InvalidNonce` | `INVALID_NONCE` | `separate` |
| `InvalidCiphertext` | `INVALID_CIPHERTEXT` | `separate` |
| `InvalidKey` | `INVALID_PRIVATE_KEY` | `stir`, `separate` |
| `EmptyInput` | `EMPTY_INPUT` | `base64_encode`, `base64_decode` |
| `InvalidBase64` | `INVALID_BASE64` | `base64_decode` |
| `InvalidMAC` | `INVALID_MAC` | `separate` |
| `Other(msg)` | `msg` | `aps_lock`, `tio_token` |

Implementasi `std::error::Error` — bisa digunakan dengan `?` operator.

---

## Perbandingan dengan Go

| Fungsi Rust | Fungsi Go | Package |
|-------------|-----------|---------|
| `stir()` | `Stir()` | hashG.go |
| `separate()` | `Separate()` | hashG.go |
| `aps_lock()` | `ApsLock()` | hashG.go |
| `aps_unlock()` | `ApsUnlock()` | hashG.go |
| `generate_token()` | `GenerateToken()` | hashG.go |
| `open_token()` | `OpenToken()` | hashG.go |
| `cram()` | `CRAM()` | hashG.go |
| `cram_fast()` | `CRAM_Fast()` | hashG.go |
| `cram_auth()` | `CRAM_Auth()` | hashG.go |
| `cram_heavy()` | `CRAM_Heavy()` | hashG.go |
| `tio_token()` | `TioToken()` | tio_token.go |
| `tio_verification()` | `TioVerification()` | tio_token.go |
| `tio_token_meta()` | — | Bonus |
| `tio_token_is_expired()` | — | Bonus |
| `tio_token_ttl()` | — | Bonus |
| `tio_token_remaining_string()` | — | Bonus |

---

## Dependensi

| Crate | Versi | Fungsi |
|-------|-------|--------|
| `aes-gcm` | 0.10 | AES-256-GCM enkripsi/dekripsi |
| `base64` | 0.22 | Base64 encode/decode |
| `blake2` | 0.10 | BLAKE2b-512, BLAKE2s-256, BLAKE2b keyed MAC |
| `chacha20poly1305` | 0.10 | XChaCha20-Poly1305 enkripsi |
| `digest` | 0.10 | Digest traits |
| `hmac` | 0.12 | HMAC-SHA256/512 |
| `md-5` | 0.10 | MD5 hashing |
| `pbkdf2` | 0.12 | PBKDF2 key derivation |
| `rand` | 0.8 | Random number generation |
| `rand_core` | 0.6 | RngCore trait |
| `ripemd` | 0.1 | RIPEMD-160 hashing |
| `scrypt` | 0.11 | Scrypt key derivation |
| `serde` | 1 | Serialize/Deserialize |
| `serde_json` | 1 | JSON parsing |
| `sha1` | 0.10 | SHA-1 hashing |
| `sha2` | 0.10 | SHA-224/256/384/512 |
| `sha3` | 0.10 | SHA3-224/256/384/512 |
| `subtle` | 2 | Constant-time comparison |
| `hex` | 0.4 | Hex encode/decode |
| `argon2` | 0.5 | Argon2id password hashing |

---

## License

Private — bagian dari proyek octopus.
