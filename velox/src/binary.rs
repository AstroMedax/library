//! Utilitas binary & teks untuk `&[u8]`.
//!
//! Deteksi teks/binary (heuristik NUL + printable), encoding hex/base64, dan
//! helper baca/tulis primitive little/big-endian. Zero-dependency (hanya `std`).
//!
//! # Contoh
//! ```ignore
//! use velox::prelude::*;
//!
//! assert!(is_text(b"hello world"));
//! assert!(is_binary(&[0x00, 0xFF]));
//! assert_eq!(encode_hex(b"\xde\xad"), "dead");
//! let data = decode_base64("aGVsbG8=")?;
//! ```

use crate::error::{VeloxError, VeloxResult};

// =======================================================================
// DETEKSI TEKS / BINARY
// =======================================================================

/// Apakah `data` berupa teks (heuristik: NUL jarang, valid UTF-8, printable > 90%).
///
/// Data kosong dianggap bukan teks.
pub fn is_text(data: &[u8]) -> bool {
    if data.is_empty() {
        return false;
    }

    let null_count = data.iter().filter(|&&b| b == 0).count();
    if null_count as f64 / data.len() as f64 > 0.01 {
        return false;
    }

    if std::str::from_utf8(data).is_err() {
        return false;
    }

    let printable: usize = data
        .iter()
        .filter(|&&b| matches!(b, b'\n' | b'\r' | b'\t' | 32..=126 | 128..))
        .count();
    printable as f64 / data.len() as f64 > 0.9
}

/// Kebalikan dari `is_text` — data dianggap binary bila bukan teks.
pub fn is_binary(data: &[u8]) -> bool {
    !is_text(data)
}

// =======================================================================
// HEX
// =======================================================================

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";
const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";

/// Encode byte ke string hex huruf kecil (`b"\xde\xad"` → `"dead"`).
pub fn encode_hex(data: &[u8]) -> String {
    encode_hex_with(data, HEX_LOWER)
}

/// Encode byte ke string hex huruf besar (`b"\xde\xad"` → `"DEAD"`).
pub fn encode_hex_upper(data: &[u8]) -> String {
    encode_hex_with(data, HEX_UPPER)
}

/// Decode string hex (lower/upper, case-insensitive) ke byte.
///
/// Error bila panjang ganjil atau ada karakter non-hex.
pub fn decode_hex(hex: &str) -> VeloxResult<Vec<u8>> {
    let hex = hex.trim();
    if !hex.len().is_multiple_of(2) {
        return Err(VeloxError::Other(format!(
            "invalid hex: odd length ({})",
            hex.len()
        )));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for chunk in hex.as_bytes().chunks_exact(2) {
        let hi = hex_val(chunk[0]).ok_or_else(|| {
            VeloxError::Other(format!("invalid hex character '{}'", chunk[0] as char))
        })?;
        let lo = hex_val(chunk[1]).ok_or_else(|| {
            VeloxError::Other(format!("invalid hex character '{}'", chunk[1] as char))
        })?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn encode_hex_with(data: &[u8], table: &[u8; 16]) -> String {
    let mut s = String::with_capacity(data.len() * 2);
    for &b in data {
        s.push(table[(b >> 4) as usize] as char);
        s.push(table[(b & 0x0F) as usize] as char);
    }
    s
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// =======================================================================
// BASE64
// =======================================================================

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode byte ke string base64 standar (alphabet `A-Za-z0-9+/`, padding `=`).
pub fn encode_base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(B64[(n >> 6) as usize & 63] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64[n as usize & 63] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Decode string base64 (padding wajib, whitespace spasi/tab/CR/LF diabaikan).
///
/// Error bila panjang tidak kelipatan 4, ada karakter non-base64, atau padding
/// di posisi salah.
pub fn decode_base64(s: &str) -> VeloxResult<Vec<u8>> {
    let compact: Vec<u8> = s
        .bytes()
        .filter(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        .collect();
    let len = compact.len();
    if len == 0 {
        return Ok(Vec::new());
    }
    if !len.is_multiple_of(4) {
        return Err(VeloxError::Other(format!(
            "invalid base64: length {len} not multiple of 4"
        )));
    }

    let mut out = Vec::with_capacity((len / 4) * 3);
    let mut i = 0;
    while i < len {
        let c0 = compact[i];
        let c1 = compact[i + 1];
        let c2 = compact[i + 2];
        let c3 = compact[i + 3];

        if c0 == b'=' || c1 == b'=' {
            return Err(VeloxError::Other(
                "invalid base64: padding in wrong position".into(),
            ));
        }

        let v0 = b64_val(c0).ok_or_else(|| {
            VeloxError::Other(format!("invalid base64 character '{}'", c0 as char))
        })?;
        let v1 = b64_val(c1).ok_or_else(|| {
            VeloxError::Other(format!("invalid base64 character '{}'", c1 as char))
        })?;
        let (v2, pad2) = match c2 {
            b'=' => (0u8, true),
            _ => (
                b64_val(c2).ok_or_else(|| {
                    VeloxError::Other(format!("invalid base64 character '{}'", c2 as char))
                })?,
                false,
            ),
        };
        let (v3, pad3) = match c3 {
            b'=' => (0u8, true),
            _ => (
                b64_val(c3).ok_or_else(|| {
                    VeloxError::Other(format!("invalid base64 character '{}'", c3 as char))
                })?,
                false,
            ),
        };
        if pad2 && !pad3 {
            return Err(VeloxError::Other(
                "invalid base64: padding in wrong position".into(),
            ));
        }

        let n = ((v0 as u32) << 18) | ((v1 as u32) << 12) | ((v2 as u32) << 6) | v3 as u32;
        out.push((n >> 16) as u8);
        if !pad2 {
            out.push((n >> 8) as u8);
        }
        if !pad3 {
            out.push(n as u8);
        }
        i += 4;
    }
    Ok(out)
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

// =======================================================================
// ENDIAN — baca primitive dari slice
// =======================================================================

macro_rules! read_prim {
    ($name:ident, $ty:ty, $n:expr) => {
        /// Baca `$ty` little-endian dari awal slice (bila cukup 2/4/8 byte).
        #[doc = concat!("Membutuhkan minimal ", $n, " byte; `None` bila slice terlalu pendek.")]
        pub fn $name(bytes: &[u8]) -> Option<$ty> {
            Some(<$ty>::from_le_bytes(bytes.get(..$n)?.try_into().ok()?))
        }
    };
}

macro_rules! read_prim_be {
    ($name:ident, $ty:ty, $n:expr) => {
        /// Baca `$ty` big-endian dari awal slice (bila cukup 2/4/8 byte).
        #[doc = concat!("Membutuhkan minimal ", $n, " byte; `None` bila slice terlalu pendek.")]
        pub fn $name(bytes: &[u8]) -> Option<$ty> {
            Some(<$ty>::from_be_bytes(bytes.get(..$n)?.try_into().ok()?))
        }
    };
}

read_prim!(read_u16_le, u16, 2);
read_prim!(read_u32_le, u32, 4);
read_prim!(read_u64_le, u64, 8);
read_prim!(read_i16_le, i16, 2);
read_prim!(read_i32_le, i32, 4);
read_prim!(read_i64_le, i64, 8);
read_prim!(read_f32_le, f32, 4);
read_prim!(read_f64_le, f64, 8);

read_prim_be!(read_u16_be, u16, 2);
read_prim_be!(read_u32_be, u32, 4);
read_prim_be!(read_u64_be, u64, 8);
read_prim_be!(read_i16_be, i16, 2);
read_prim_be!(read_i32_be, i32, 4);
read_prim_be!(read_i64_be, i64, 8);
read_prim_be!(read_f32_be, f32, 4);
read_prim_be!(read_f64_be, f64, 8);

// =======================================================================
// ENDIAN — tulis primitive ke slice
// =======================================================================

macro_rules! write_prim {
    ($name:ident, $ty:ty, $n:expr) => {
        /// Tulis `$ty` little-endian ke awal slice.
        #[doc = concat!("Membutuhkan minimal ", $n, " byte; `None` bila buffer terlalu pendek.")]
        pub fn $name(buf: &mut [u8], value: $ty) -> Option<usize> {
            buf.get_mut(..$n)?.copy_from_slice(&value.to_le_bytes());
            Some($n)
        }
    };
}

macro_rules! write_prim_be {
    ($name:ident, $ty:ty, $n:expr) => {
        /// Tulis `$ty` big-endian ke awal slice.
        #[doc = concat!("Membutuhkan minimal ", $n, " byte; `None` bila buffer terlalu pendek.")]
        pub fn $name(buf: &mut [u8], value: $ty) -> Option<usize> {
            buf.get_mut(..$n)?.copy_from_slice(&value.to_be_bytes());
            Some($n)
        }
    };
}

write_prim!(write_u16_le, u16, 2);
write_prim!(write_u32_le, u32, 4);
write_prim!(write_u64_le, u64, 8);
write_prim!(write_i16_le, i16, 2);
write_prim!(write_i32_le, i32, 4);
write_prim!(write_i64_le, i64, 8);
write_prim!(write_f32_le, f32, 4);
write_prim!(write_f64_le, f64, 8);

write_prim_be!(write_u16_be, u16, 2);
write_prim_be!(write_u32_be, u32, 4);
write_prim_be!(write_u64_be, u64, 8);
write_prim_be!(write_i16_be, i16, 2);
write_prim_be!(write_i32_be, i32, 4);
write_prim_be!(write_i64_be, i64, 8);
write_prim_be!(write_f32_be, f32, 4);
write_prim_be!(write_f64_be, f64, 8);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_text_detects_ascii() {
        assert!(is_text(b"hello world\nsecond line"));
        assert!(!is_text(b""));
        assert!(!is_text(b"\x00\x01\x02"));
    }

    #[test]
    fn is_text_accepts_utf8() {
        assert!(is_text("héllo wörld — 你好".as_bytes()));
    }

    #[test]
    fn is_text_rejects_nul_heavy() {
        let mut data = vec![b'a'; 200];
        data.extend_from_slice(&[0u8; 50]);
        assert!(!is_text(&data));
    }

    #[test]
    fn is_binary_inverse() {
        assert!(is_binary(&[0x00, 0xFF, 0x10]));
        assert!(!is_binary(b"plain text"));
        assert!(is_binary(b""));
    }

    #[test]
    fn hex_roundtrip() {
        assert_eq!(encode_hex(b"\xde\xad\xbe\xef"), "deadbeef");
        assert_eq!(encode_hex_upper(b"\xde\xad\xbe\xef"), "DEADBEEF");
        assert_eq!(decode_hex("deadbeef").unwrap(), b"\xde\xad\xbe\xef");
        assert_eq!(decode_hex("DEADBEEF").unwrap(), b"\xde\xad\xbe\xef");
        assert_eq!(encode_hex(b""), "");
        assert_eq!(decode_hex("").unwrap(), b"");
    }

    #[test]
    fn hex_rejects_invalid() {
        assert!(decode_hex("abc").is_err());
        assert!(decode_hex("xyz").is_err());
        assert!(decode_hex("0g").is_err());
    }

    #[test]
    fn base64_roundtrip() {
        let samples: &[&[u8]] = &[b"", b"a", b"ab", b"abc", b"abcd", b"hello world", &[0xFF, 0x00, 0xFE]];
        for s in samples {
            let enc = encode_base64(s);
            assert_eq!(decode_base64(&enc).unwrap(), *s, "roundtrip failed for {enc}");
        }
    }

    #[test]
    fn base64_known_values() {
        assert_eq!(encode_base64(b"a"), "YQ==");
        assert_eq!(encode_base64(b"ab"), "YWI=");
        assert_eq!(encode_base64(b"abc"), "YWJj");
        assert_eq!(encode_base64(b"hello"), "aGVsbG8=");
    }

    #[test]
    fn base64_tolerates_whitespace() {
        assert_eq!(decode_base64("YQ==\n").unwrap(), b"a");
        assert_eq!(decode_base64("Y W I=").unwrap(), b"ab");
    }

    #[test]
    fn base64_rejects_invalid() {
        assert!(decode_base64("abc").is_err());
        assert!(decode_base64("ab!=").is_err());
        assert!(decode_base64("=abc").is_err());
        assert!(decode_base64("ab=c").is_err());
    }

    #[test]
    fn endian_read_roundtrip() {
        let mut buf = [0u8; 8];
        assert_eq!(write_u32_le(&mut buf, 0x01020304), Some(4));
        assert_eq!(read_u32_le(&buf), Some(0x01020304));
        assert_eq!(read_u32_be(&buf), Some(0x04030201));
    }

    #[test]
    fn endian_read_too_short() {
        assert_eq!(read_u16_le(&[1]), None);
        assert_eq!(read_u32_le(&[1, 2, 3]), None);
        assert_eq!(read_u64_le(&[0u8; 7]), None);
    }

    #[test]
    fn endian_write_too_short() {
        let mut buf = [0u8; 2];
        assert_eq!(write_u32_le(&mut buf, 1), None);
        assert_eq!(write_u16_le(&mut buf, 0xABCD), Some(2));
        assert_eq!(read_u16_le(&buf), Some(0xABCD));
    }

    #[test]
    fn endian_signed_float() {
        let mut buf = [0u8; 8];
        write_i32_le(&mut buf, -42).unwrap();
        assert_eq!(read_i32_le(&buf), Some(-42));
        write_f64_le(&mut buf, 3.25).unwrap();
        assert_eq!(read_f64_le(&buf), Some(3.25));
    }

    #[test]
    fn endian_be_roundtrip() {
        let mut buf = [0u8; 4];
        write_u32_be(&mut buf, 0x01020304).unwrap();
        assert_eq!(read_u32_be(&buf), Some(0x01020304));
        assert_eq!(read_u32_le(&buf), Some(0x04030201));
        write_u16_be(&mut buf, 0x0102).unwrap();
        assert_eq!(read_u16_be(&buf), Some(0x0102));
        assert_eq!(read_u16_le(&buf), Some(0x0201));
    }
}
