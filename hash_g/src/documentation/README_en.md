# hash_g Documentation (English)

> **Version:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 29 pass

All-in-one cryptography library: hashing, Base64, HMAC, multi-layer encryption, password hashing (Argon2id), CRAM authentication, and JSON token system. Ported from the Go package `hashG` (hashG.go + tio_token.go).

---

## Table of Contents

- [Installation](#installation)
- [Modules](#modules)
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
- [Data Types](#data-types)
- [Constants](#constants)
- [Error Handling](#error-handling)
- [Go Comparison](#go-comparison)
- [Dependencies](#dependencies)
- [License](#license)

---

## Installation

```toml
# Cargo.toml
[dependencies]
hash_g = { path = "library/hash_g" }
```

```rust
use hash_g::*;
```

---

## Modules

### 1. Hash

13 hash functions — all `input: &str` → `String` (lowercase hex).

```rust
use hash_g::{md5, sha1, sha224, sha256, sha384, sha512,
             sha3_224, sha3_256, sha3_384, sha3_512,
             ripemd160, blake2b512, blake2s256};
```

#### Functions

| Function | Algorithm | Output Length (hex) | Example Output |
|----------|-----------|---------------------|----------------|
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
| `blake2b512("test")` | BLAKE2b-512 | 128 | _(128 hex characters)_ |
| `blake2s256("test")` | BLAKE2s-256 | 64 | _(64 hex characters)_ |

#### Usage

```rust
use hash_g::{sha256, blake2b512};

let hash = sha256("password123");
println!("SHA-256: {}", hash);
// Output: SHA-256: ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f

let blake = blake2b512("hello world");
println!("BLAKE2b-512 length: {} characters", blake.len());
// Output: BLAKE2b-512 length: 128 characters
```

---

### 2. Base64

Standard Base64 encode/decode (with `=` padding).

```rust
use hash_g::{base64_encode, base64_decode};
```

#### Functions

| Function | Parameter | Return | Error |
|----------|-----------|--------|-------|
| `base64_encode(value)` | `&str` | `Result<String, HashGError>` | `EmptyInput` |
| `base64_decode(value)` | `&str` | `Result<String, HashGError>` | `EmptyInput`, `InvalidBase64` |

#### Examples

```rust
// Option 1: match
let encoded = match base64_encode("Hello, world!") {
    Ok(v) => v,
    Err(e) => panic!("base64_encode failed: {}", e),
};
println!("{}", encoded);
// Output: SGVsbG8sIHdvcmxkIQ==

// Option 2: expect (crash with clear message)
let decoded = base64_decode(&encoded).expect("base64_decode should succeed");
println!("{}", decoded);
// Output: Hello, world!

// Unicode support
let emoji = base64_encode("Hello 🌏").expect("encode emoji should succeed");
let back = base64_decode(&emoji).expect("decode emoji should succeed");
assert_eq!(back, "Hello 🌏");

// Error: empty input
assert!(base64_encode("").is_err());
```

---

### 3. HMAC (HSM)

HMAC-SHA512 → SHA-512 rehash → take `length` hex characters.

```rust
use hash_g::hsm;
```

#### Signature

```rust
pub fn hsm(input: &str, length: i64, combination: &str) -> String
```

| Parameter | Type | Description |
|-----------|------|-------------|
| `input` | `&str` | Data to hash |
| `length` | `i64` | Output hex length (1-128). 0 or negative → default 64 |
| `combination` | `&str` | HMAC key |

#### Examples

```rust
// Default length (64)
let h1 = hsm("data", 0, "combo");
assert_eq!(h1.len(), 64);

// Custom length
let h2 = hsm("data", 32, "combo");
assert_eq!(h2.len(), 32);

// Clamped to 128
let h3 = hsm("data", 999, "combo");
assert_eq!(h3.len(), 128);

// Different combination → different output
assert_ne!(hsm("data", 32, "key1"), hsm("data", 32, "key2"));
```

---

### 4. Multi-Layer Encryption (Stir/Separate)

Multi-layer encrypt/decrypt with 4 security layers. Output is Base64URL without padding.

```rust
use hash_g::{stir, separate, AnyValue};
```

#### Security Architecture

```
Input → ① XOR Obfuscation → ② AES-256-GCM → ③ XChaCha20-Poly1305 → ④ BLAKE2b-HMAC → Base64URL
```

| Layer | Function | Description |
|-------|----------|-------------|
| 1 | XOR Obfuscation | Byte-level XOR with HMAC-derived key |
| 2 | AES-256-GCM | Authenticated symmetric encryption |
| 3 | XChaCha20-Poly1305 | Authenticated symmetric encryption (192-bit nonce) |
| 4 | BLAKE2b-256 HMAC | Integrity verification |

**Key Derivation:** BLAKE2b-512 keyed (pre-hash) → PBKDF2-SHA3-256 (50,000 iterations) → 3 separate keys (AES, ChaCha, HMAC)

#### Functions

| Function | Parameter | Return | Description |
|----------|-----------|--------|-------------|
| `stir(text, private_key)` | `&AnyValue, &AnyValue` | `Result<String, HashGError>` | Encrypt |
| `separate(text, private_key)` | `&AnyValue, &AnyValue` | `Result<String, HashGError>` | Decrypt |

#### Binary Format (before Base64URL)

```
version(1B) | salt(24B) | nonce1(12B) | nonce2(24B) | ciphertext | mac(32B)
```

#### Examples

```rust
use hash_g::{stir, separate, AnyValue};

// Encrypt
let plaintext = AnyValue::str("Top secret: 12345!!");
let key = AnyValue::str("super-secret-key");

let encrypted = match stir(&plaintext, &key) {
    Ok(v) => v,
    Err(e) => panic!("stir failed: {}", e),
};
println!("Encrypted: {}", encrypted);
// Output: encrypted (Base64URL, different each run due to random salt+nonce)

// Decrypt
let decrypted = separate(
    &AnyValue::str(encrypted.clone()),
    &key
).expect("separate should succeed");
println!("Decrypted: {}", decrypted);
// Output: Decrypted: Top secret: 12345!!

// Non-deterministic: each encryption produces different output
let encrypted2 = stir(&plaintext, &key).expect("second stir should succeed");
assert_ne!(encrypted, encrypted2);
// But both decrypt to the same plaintext
assert_eq!(
    separate(&AnyValue::str(encrypted2), &key).expect("second separate should succeed"),
    "Top secret: 12345!!"
);

// Error: empty key
let err = stir(&plaintext, &AnyValue::str(""));
assert_eq!(err, Err(HashGError::InvalidKey));

// Error: wrong key
let wrong = separate(&AnyValue::str(encrypted), &AnyValue::str("wrong-key"));
assert!(wrong.is_err());
```

---

### 5. Random

Generate random string from specified character set.

```rust
use hash_g::random;
```

#### Signature

```rust
pub fn random(length: i64, chars: &str) -> String
```

| Parameter | Type | Default |
|-----------|------|---------|
| `length` | `i64` | 0 or negative → 20 |
| `chars` | `&str` | `""` → `a-z A-Z 0-9` |

#### Examples

```rust
// Default (alphanumeric, length 20)
let r1 = random(0, "");
assert_eq!(r1.len(), 20);

// Custom length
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

Password hashing using Argon2id with server-side pepper.

```rust
use hash_g::{aps_lock, aps_unlock, AnyValue};
```

#### Functions

| Function | Parameter | Return |
|----------|-----------|--------|
| `aps_lock(value)` | `&AnyValue` | `Result<String, HashGError>` |
| `aps_unlock(token, value)` | `&str, &AnyValue` | `bool` |

#### Token Format

```
APS1.<base64url>
```

Binary inside base64url:
```
version(1B) | memory(4B,BE) | iterations(4B,BE) | parallelism(1B) | salt(16B) | hash(32B)
```

#### Default Parameters

| Parameter | Value |
|-----------|-------|
| Memory | 8192 KB (8 MB) |
| Iterations | 2 |
| Parallelism | 2 |
| Key Length | 32 bytes |
| Pepper | `CHANGE_ME_SECRET_SERVER_SIDE` |

#### Examples

```rust
use hash_g::{aps_lock, aps_unlock, AnyValue};

// Hash password — use match to handle errors
let token = match aps_lock(&AnyValue::str("password123")) {
    Ok(t) => t,
    Err(e) => panic!("aps_lock failed: {}", e),
};
println!("{}", token);
// Output: APS1.AQAAAAIAAAABAAAA... (~90 characters long)

assert!(token.starts_with("APS1."));

// Verify correct password
assert!(aps_unlock(&token, &AnyValue::str("password123")));

// Verify wrong password
assert!(!aps_unlock(&token, &AnyValue::str("wrong_password")));

// Invalid token
assert!(!aps_unlock("NOT_VALID", &AnyValue::str("x")));
```

---

### 7. Simple Token (GenerateToken/OpenToken)

Simple token: `"<expiredUnix>|<unixID>"` encrypted with Stir.

```rust
use hash_g::{generate_token, open_token, ExpireType};
```

#### Functions

| Function | Parameter | Return |
|----------|-----------|--------|
| `generate_token(unix_id, value, expire_type, private_key)` | `&str, i64, ExpireType, &str` | `Result<String, HashGError>` |
| `open_token(token, private_key)` | `&str, &str` | `(bool, String, Option<String>)` |

`open_token` returns: `(ok, payload, optional_error_message)`

#### ExpireType

| Variant | Description | Example value |
|---------|-------------|---------------|
| `ExpireType::Second` | Seconds | `30` → 30 seconds from now |
| `ExpireType::Minute` | Minutes | `5` → 5 minutes from now |
| `ExpireType::Day` | Days | `7` → 7 days from now |
| `ExpireType::Week` | Weeks | `4` → 4 weeks from now |
| `ExpireType::Month` | Months (calendar-aware) | `1` → 1 month from now |

#### Examples

```rust
use hash_g::{generate_token, open_token, ExpireType};

// Create token — use match to handle errors
let token = match generate_token(
    "user-42",
    5,
    ExpireType::Minute,
    "private-key"
) {
    Ok(t) => t,
    Err(e) => panic!("generate_token failed: {}", e),
};
println!("Token: {}", &token[..50]);
// Output: Token: (base64 encrypted string, ~200 characters)

// Open token
let (ok, payload, err) = open_token(&token, "private-key");
assert!(ok);
assert_eq!(payload, "user-42");
assert!(err.is_none());

// Wrong key
let (ok, _, err) = open_token(&token, "wrong-key");
assert!(!ok);
match err {
    Some(msg) => assert_eq!(msg, "TOKEN_INVALID"),
    None => panic!("expected TOKEN_INVALID error"),
}

// Already expired token
let expired = match generate_token("user-99", -10, ExpireType::Second, "key") {
    Ok(t) => t,
    Err(e) => panic!("generate_token failed: {}", e),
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

CRAM (Customizable Rapid Authentication MAC) — deterministic 4-step hash.

```rust
use hash_g::{cram, cram_fast, cram_auth, cram_heavy, AnyValue, CramOptions, CramAlgo, CramStretch};
```

#### Processing Pipeline

```
Input → ① Pepper Blend → ② Key Stretch → ③ MAC Fusion → ④ Output Slice
```

| Step | Function | Description |
|------|----------|-------------|
| ① Pepper Blend | HMAC-SHA512(combo, pepper) | Blend combo with pepper |
| ② Key Stretch | PBKDF2/Scrypt/Raw | Domain separation: `{context}:{input}` |
| ③ MAC Fusion | Primary MAC XOR Secondary MAC → Final HMAC | Dual MAC for security |
| ④ Output Slice | Take `length` hex chars | From 128-char hex |

#### Main Function

```rust
pub fn cram(input: &AnyValue, combo: &AnyValue, opts: Option<CramOptions>) -> String
```

#### CramOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `algo` | `Option<CramAlgo>` | `Sha512` | Primary MAC algorithm |
| `blake2b_size` | `i64` | `32` | BLAKE2b size (32 or 64 bytes) |
| `stretch` | `Option<CramStretch>` | `Pbkdf2` | Key stretch mode |
| `iterations` | `i64` | `10,000` | PBKDF2 iterations / scrypt N |
| `pepper` | `String` | `""` | Server-side pepper |
| `length` | `i64` | `64` | Output length (1-128) |
| `context` | `String` | `"CRAM-v1"` | Domain separation |

#### CramAlgo

`Sha256`, `Sha512`, `Sha3_256`, `Sha3_512`, `Blake2b`

#### CramStretch

| Variant | Description |
|---------|-------------|
| `Pbkdf2` | PBKDF2-SHA512, suitable for human passwords |
| `Scrypt` | Scrypt, GPU/ASIC resistant |
| `Raw` | No stretch, HMAC-SHA512 only, for high-entropy input |

#### Presets

| Preset | Stretch | Algo | Blake2b | Iterations | Default Length | Context |
|--------|---------|------|---------|------------|----------------|---------|
| `cram_fast` | Raw | SHA3-256 | 32 | — | 64 | `CRAM-fast-v1` |
| `cram_auth` | PBKDF2 | SHA512 | 32 | 10,000 | 64 | `CRAM-auth-v1` |
| `cram_heavy` | Scrypt | SHA3-512 | 64 | 16,384 | 128 | `CRAM-heavy-v1` |

#### Examples

```rust
use hash_g::{cram, cram_fast, cram_auth, cram_heavy, AnyValue};

let input = AnyValue::str("payload");
let combo = AnyValue::str("secret");

// Default (SHA512 + PBKDF2, 64 char)
let h = cram(&input, &combo, None);
assert_eq!(h.len(), 64);

// Deterministic: same input + combo → same output
let h2 = cram(&input, &combo, None);
assert_eq!(h, h2);

// Different combo → different output
let h3 = cram(&input, &AnyValue::str("other"), None);
assert_ne!(h, h3);

// Custom length
let h4 = cram(&input, &combo, Some(CramOptions { length: 32, ..Default::default() }));
assert_eq!(h4.len(), 32);

// CRAM Fast (no key stretch, for API keys)
let fast = cram_fast(&input, &combo, None);
assert_eq!(fast.len(), 64);

// CRAM Auth (PBKDF2 + pepper, for passwords)
let auth = cram_auth(&input, &combo, "server-pepper", None);
assert_eq!(auth.len(), 64);

// CRAM Heavy (scrypt, for high security)
let heavy = cram_heavy(&input, &combo, "server-pepper", Some(32));
assert_eq!(heavy.len(), 32);
```

---

### 9. TioToken (JSON Token)

JSON token system — format `header64.signature.payload64` (not standard JWT).

```rust
use hash_g::{tio_token, tio_verification, tio_token_meta,
             tio_token_is_expired, tio_token_ttl, tio_token_remaining_string,
             TioTokenInput, TioVerifyInput, ExpireType};
use serde_json::json;
```

#### Token Structure

```
header64.signature.payload64
 │           │          │
 │           │          └── Payload JSON → Base64URL (no padding)
 │           └── CRAM-SHA512 signature (128 hex chars)
 └── Header JSON → Base64URL (no padding)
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

#### Functions

| Function | Parameter | Return | Description |
|----------|-----------|--------|-------------|
| `tio_token(input)` | `TioTokenInput` | `Result<String, HashGError>` | Create token |
| `tio_verification(input)` | `TioVerifyInput` | `VerifyResult` | Verify token |
| `tio_token_meta(token)` | `&str` | `Result<TioHeader, HashGError>` | Read header (no verification) |
| `tio_token_is_expired(token)` | `&str` | `bool` | Check expired (no verification) |
| `tio_token_ttl(token)` | `&str` | `i64` | Remaining seconds (negative = expired) |
| `tio_token_remaining_string(token)` | `&str` | `String` | Human-readable format |

#### Data Types

```rust
pub struct TioTokenInput {
    pub key: String,              // Signing key
    pub expire_type: ExpireType,  // Expiry type
    pub time: i64,                // Duration
    pub json_payload: Value,      // JSON payload
    pub pepper: String,           // Optional pepper
}

pub struct TioVerifyInput {
    pub token: String,  // Token to verify
    pub key: String,    // Signing key
    pub pepper: String, // Same pepper used during creation
}

pub struct VerifyResult {
    pub payload: HashMap<String, Value>,  // Token payload
    pub valid: bool,                       // Validation status
    pub message: String,                   // "SUCCEED" or error
}

pub struct TioHeader {
    pub typ: String,   // "JTK"
    pub alg: String,   // "CRAM-SHA512"
    pub iat: i64,      // Issued at (unix)
    pub exp: i64,      // Expiration (unix)
    pub jti: String,   // Unique ID
}
```

#### Complete Examples

```rust
use hash_g::{tio_token, tio_verification, tio_token_meta,
             tio_token_is_expired, tio_token_ttl, tio_token_remaining_string,
             TioTokenInput, TioVerifyInput, ExpireType};
use serde_json::json;

// === CREATE TOKEN — use match to handle errors ===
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
    Err(e) => panic!("tio_token failed: {}", e),
};

println!("Token: {}", &token[..80]);
// Output: Token: eyJ0eXAiOiJKVEsiLC... (format header64.signature.payload64)

// === VERIFY ===
let result = tio_verification(TioVerifyInput {
    token: token.clone(),
    key: "app-secret".to_string(),
    pepper: "pepper-123".to_string(),
});

assert!(result.valid);
assert_eq!(result.message, "SUCCEED");
assert_eq!(result.payload["userID"], "123");
assert_eq!(result.payload["role"], "admin");

// === WRONG KEY ===
let result = tio_verification(TioVerifyInput {
    token: token.clone(),
    key: "wrong-key".to_string(),
    pepper: "".to_string(),
});
assert!(!result.valid);
assert_eq!(result.message, "TOKEN_INVALID_SIGNATURE");

// === READ META (no verification) ===
let meta = tio_token_meta(&token).expect("tio_token_meta should succeed");
assert_eq!(meta.typ, "JTK");
assert_eq!(meta.alg, "CRAM-SHA512");
assert!(!meta.jti.is_empty());

// === CHECK EXPIRED ===
assert!(!tio_token_is_expired(&token));  // still active

// === CHECK TTL ===
let ttl = tio_token_ttl(&token);
assert!(ttl > 0);

// === REMAINING TIME (human-readable) ===
let remaining = tio_token_remaining_string(&token);
println!("Remaining: {}", remaining);
// Output: Remaining: 23h 59m 45s (example)

// === EXPIRED TOKEN ===
let expired = match tio_token(TioTokenInput {
    key: "app-secret".to_string(),
    expire_type: ExpireType::Second,
    time: -10,
    json_payload: json!({"a": 1}),
    pepper: "".to_string(),
}) {
    Ok(t) => t,
    Err(e) => panic!("tio_token expired failed: {}", e),
};

assert!(tio_token_is_expired(&expired));
assert_eq!(tio_token_remaining_string(&expired), "expired");
```

---

### 10. Utility

```rust
use hash_g::{now_unix, to_string_value, AnyValue};
```

#### Functions

| Function | Parameter | Return | Description |
|----------|-----------|--------|-------------|
| `now_unix()` | — | `i64` | Current unix timestamp (seconds) |
| `to_string_value(v)` | `&AnyValue` | `String` | Convert AnyValue to String |

```rust
let now = now_unix();
println!("Now: {}", now);
// Output: Now: 1700000000

let s = to_string_value(&AnyValue::Int(42));
assert_eq!(s, "42");

let s = to_string_value(&AnyValue::Bool(true));
assert_eq!(s, "true");
```

---

## Data Types

### AnyValue

Universal type that accepts various value types (like `any` in Go).

```rust
pub enum AnyValue {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Lazy(Box<dyn Fn() -> AnyValue>),  // Deferred closure
}
```

#### `From` Implementations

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
    Raw,     // No stretch
}
```

---

## Constants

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

| Variant | Display | Related Functions |
|---------|---------|-------------------|
| `InvalidFormat` | `INVALID_FORMAT` | `separate` |
| `InvalidSalt` | `INVALID_SALT` | `separate` |
| `InvalidNonce` | `INVALID_NONCE` | `separate` |
| `InvalidCiphertext` | `INVALID_CIPHERTEXT` | `separate` |
| `InvalidKey` | `INVALID_PRIVATE_KEY` | `stir`, `separate` |
| `EmptyInput` | `EMPTY_INPUT` | `base64_encode`, `base64_decode` |
| `InvalidBase64` | `INVALID_BASE64` | `base64_decode` |
| `InvalidMAC` | `INVALID_MAC` | `separate` |
| `Other(msg)` | `msg` | `aps_lock`, `tio_token` |

Implements `std::error::Error` — can be used with `?` operator.

---

## Go Comparison

| Rust Function | Go Function | Package |
|---------------|-------------|---------|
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

## Dependencies

| Crate | Version | Function |
|-------|---------|----------|
| `aes-gcm` | 0.10 | AES-256-GCM encryption/decryption |
| `base64` | 0.22 | Base64 encode/decode |
| `blake2` | 0.10 | BLAKE2b-512, BLAKE2s-256, BLAKE2b keyed MAC |
| `chacha20poly1305` | 0.10 | XChaCha20-Poly1305 encryption |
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

Private — part of the octopus project.
