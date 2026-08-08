#![allow(dead_code)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ahash::AHashMap;
use bytes::{BufMut, BytesMut};
use serde::{Deserialize, Serialize};

use super::error::{ExtcpError, ExtcpResult};
pub use super::status;

// ─── JsonData — optimized: serialize as raw bytes, skip intermediate String ──

#[derive(Debug, Clone, PartialEq)]
pub struct JsonData(pub serde_json::Value);

impl Serialize for JsonData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let json_bytes = serde_json::to_vec(&self.0).map_err(serde::ser::Error::custom)?;
        serializer.serialize_bytes(&json_bytes)
    }
}

impl<'de> Deserialize<'de> for JsonData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = Vec::<u8>::deserialize(deserializer)?;
        let v = serde_json::from_slice(&bytes).map_err(serde::de::Error::custom)?;
        Ok(JsonData(v))
    }
}

impl std::ops::Deref for JsonData {
    type Target = serde_json::Value;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl std::ops::DerefMut for JsonData {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl From<serde_json::Value> for JsonData {
    fn from(v: serde_json::Value) -> Self { JsonData(v) }
}

impl From<JsonData> for serde_json::Value {
    fn from(j: JsonData) -> Self { j.0 }
}

impl PartialEq<serde_json::Value> for JsonData {
    fn eq(&self, other: &serde_json::Value) -> bool { self.0 == *other }
}

// ─── Request — Arc<str> for zero-clone route + headers ──────────────────────

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub route: Arc<str>,
    pub data: Vec<u8>,
    pub headers: Vec<(Arc<str>, Arc<str>)>,
    #[serde(default)]
    pub files: Vec<Vec<u8>>,
}

impl Request {
    pub fn builder(route: &str) -> RequestBuilder {
        RequestBuilder {
            id: next_id(),
            route: Arc::from(route),
            data: Vec::new(),
            headers: Vec::new(),
            files: Vec::new(),
        }
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((Arc::from(key), Arc::from(value)));
        self
    }

    pub fn get_header(&self, key: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.as_ref() == key)
            .map(|(_, v)| v.as_ref())
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            id: next_id(),
            route: Arc::from(""),
            data: Vec::new(),
            headers: Vec::new(),
            files: Vec::new(),
        }
    }
}

pub struct RequestBuilder {
    id: u64,
    route: Arc<str>,
    data: Vec<u8>,
    headers: Vec<(Arc<str>, Arc<str>)>,
    files: Vec<Vec<u8>>,
}

impl RequestBuilder {
    pub fn data(mut self, data: impl Into<Vec<u8>>) -> Self {
        self.data = data.into();
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((Arc::from(key), Arc::from(value)));
        self
    }

    pub fn file(mut self, data: impl Into<Vec<u8>>) -> Self {
        self.files.push(data.into());
        self
    }

    pub fn build(self) -> Request {
        Request {
            id: self.id,
            route: self.route,
            data: self.data,
            headers: self.headers,
            files: self.files,
        }
    }
}

// ─── Response — AHashMap for O(1) header lookup ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub status: u16,
    pub id: u64,
    pub data: JsonData,
    pub headers: AHashMap<Arc<str>, Arc<str>>,
}

impl Response {
    pub fn ok(data: impl Serialize) -> ResponseBuilder {
        ResponseBuilder { status: status::OK, id: 0, data: JsonData(serde_json::to_value(data).unwrap()), headers: AHashMap::new() }
    }

    pub fn created(data: impl Serialize) -> ResponseBuilder {
        ResponseBuilder { status: status::CREATED, id: 0, data: JsonData(serde_json::to_value(data).unwrap()), headers: AHashMap::new() }
    }

    pub fn bad_request(msg: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::BAD_REQUEST, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn unauthorized(msg: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::UNAUTHORIZED, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn forbidden(msg: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::FORBIDDEN, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn not_found(route: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::NOT_FOUND, id: 0, data: JsonData(serde_json::Value::String(format!("route '{}' not found", route))), headers: AHashMap::new() }
    }

    pub fn internal_error(msg: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::INTERNAL_SERVER_ERROR, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn service_unavailable(msg: &str) -> ResponseBuilder {
        ResponseBuilder { status: status::SERVICE_UNAVAILABLE, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn send(data: impl Serialize) -> ResponseBuilder {
        ResponseBuilder { status: status::OK, id: 0, data: JsonData(serde_json::to_value(data).unwrap()), headers: AHashMap::new() }
    }

    pub fn error(status: u16, msg: &str) -> ResponseBuilder {
        ResponseBuilder { status, id: 0, data: JsonData(serde_json::Value::String(msg.to_string())), headers: AHashMap::new() }
    }

    pub fn get_header(&self, key: &str) -> Option<&str> {
        self.headers.get(key).map(|v| v.as_ref())
    }

    pub fn is_ok(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    pub fn is_error(&self) -> bool {
        self.status >= 400
    }
}

pub struct ResponseBuilder {
    status: u16,
    id: u64,
    data: JsonData,
    headers: AHashMap<Arc<str>, Arc<str>>,
}

impl ResponseBuilder {
    pub fn status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }

    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.insert(Arc::from(key), Arc::from(value));
        self
    }

    pub fn build(self) -> Response {
        Response {
            status: self.status,
            id: self.id,
            data: self.data,
            headers: self.headers,
        }
    }
}

// ─── Frame protocol — optimized write + FrameReader with BytesMut pool ──────

const FLAG_RAW: u8 = 0x00;
const FLAG_ZSTD: u8 = 0x01;
const FLAG_CHUNKED: u8 = 0x02;
const DEFAULT_MAX_FRAME_SIZE: usize = 64 * 1024 * 1024;
const CHUNK_SIZE: usize = 64 * 1024; // 64KB per chunk for streaming compression

// Thread-local BytesMut pool for FrameReader buffer reuse
thread_local! {
    static FRAME_BUF_POOL: std::cell::RefCell<Vec<BytesMut>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub struct FrameReader {
    header: [u8; 4],
    buf: BytesMut,
    max_size: usize,
}

impl FrameReader {
    pub fn new(max_size: usize) -> Self {
        let buf = FRAME_BUF_POOL.with(|pool| {
            pool.borrow_mut().pop().unwrap_or_else(|| {
                BytesMut::with_capacity(8 * 1024)
            })
        });
        Self {
            header: [0u8; 4],
            buf,
            max_size,
        }
    }

    pub async fn read_frame(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<bytes::Bytes> {
        reader.read_exact(&mut self.header).await?;
        let len = u32::from_le_bytes(self.header) as usize;

        if len == 0 {
            return Ok(bytes::Bytes::new());
        }
        if len > self.max_size {
            return Err(ExtcpError::MaxFrameSizeExceeded {
                size: len,
                max: self.max_size,
            });
        }

        self.buf.reserve(len.saturating_sub(self.buf.capacity()));
        self.buf.resize(len, 0);
        reader.read_exact(&mut self.buf[..]).await?;
        Ok(self.buf.split_to(len).freeze())
    }

    pub async fn read_frame_auto(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<bytes::Bytes> {
        let frame = self.read_frame(reader).await?;

        if frame.is_empty() {
            return Err(ExtcpError::Compression("empty frame".into()));
        }

        let flag = frame[0];
        match flag {
            FLAG_RAW => Ok(frame.slice(1..)),
            FLAG_ZSTD => {
                let decompressed = zstd::decode_all(&frame[1..])
                    .map_err(|e| ExtcpError::Compression(e.to_string()))?;
                Ok(bytes::Bytes::from(decompressed))
            }
            FLAG_CHUNKED => {
                let data = &frame[1..];
                if data.len() < 4 {
                    return Err(ExtcpError::Compression("chunked header too short".into()));
                }
                let chunk_count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
                let mut result = Vec::new();
                for _ in 0..chunk_count {
                    let sub_frame = self.read_frame(reader).await?;
                    if sub_frame.is_empty() {
                        return Err(ExtcpError::Compression("empty chunk frame".into()));
                    }
                    let sub_flag = sub_frame[0];
                    match sub_flag {
                        FLAG_ZSTD => {
                            let decompressed = zstd::decode_all(&sub_frame[1..])
                                .map_err(|e| ExtcpError::Compression(e.to_string()))?;
                            result.extend_from_slice(&decompressed);
                        }
                        _ => {
                            return Err(ExtcpError::Compression(format!(
                                "chunk sub-frame flag must be ZSTD, got: {:#04x}",
                                sub_flag
                            )));
                        }
                    }
                }
                Ok(bytes::Bytes::from(result))
            }
            _ => Err(ExtcpError::Compression(format!(
                "unknown compression flag: {:#04x}",
                flag
            ))),
        }
    }

    pub async fn recv_request(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<Request> {
        let payload = self.read_frame(reader).await?;
        bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
            .map(|(v, _)| v)
            .map_err(|e| ExtcpError::Deserialize(e.to_string()))
    }

    pub async fn recv_request_auto(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<Request> {
        let payload = self.read_frame_auto(reader).await?;
        bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
            .map(|(v, _)| v)
            .map_err(|e| ExtcpError::Deserialize(e.to_string()))
    }

    pub async fn recv_response(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<Response> {
        let payload = self.read_frame(reader).await?;
        bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
            .map(|(v, _)| v)
            .map_err(|e| ExtcpError::Deserialize(e.to_string()))
    }

    pub async fn recv_response_auto(
        &mut self,
        reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    ) -> ExtcpResult<Response> {
        let payload = self.read_frame_auto(reader).await?;
        bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
            .map(|(v, _)| v)
            .map_err(|e| ExtcpError::Deserialize(e.to_string()))
    }
}

impl Drop for FrameReader {
    fn drop(&mut self) {
        if self.buf.capacity() <= 256 * 1024 {
            self.buf.clear();
            FRAME_BUF_POOL.with(|pool| {
                pool.borrow_mut().push(std::mem::replace(
                    &mut self.buf,
                    BytesMut::with_capacity(0),
                ));
            });
        }
    }
}

// ─── Write helpers — with write_vectored correctness (no partial write) ─────

async fn write_all_vectored(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    mut bufs: &[std::io::IoSlice<'_>],
) -> ExtcpResult<()> {
    let total: usize = bufs.iter().map(|b| b.len()).sum();
    let mut written = 0;
    while written < total {
        let n = writer.write_vectored(bufs).await?;
        if n == 0 {
            return Err(ExtcpError::Io(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "write returned 0 bytes",
            )));
        }
        written += n;
        // Advance bufs past written bytes
        while !bufs.is_empty() && bufs[0].is_empty() {
            bufs = &bufs[1..];
        }
        if !bufs.is_empty() && n > 0 {
            let mut remaining = n;
            let mut idx = 0;
            while remaining > 0 && idx < bufs.len() {
                let avail = bufs[idx].len();
                if remaining >= avail {
                    remaining -= avail;
                    idx += 1;
                } else {
                    break;
                }
            }
            if idx > 0 {
                bufs = &bufs[idx..];
            }
        }
    }
    Ok(())
}

pub async fn write_frame(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    payload: &[u8],
) -> ExtcpResult<()> {
    let len = (payload.len() as u32).to_le_bytes();
    let bufs = [
        std::io::IoSlice::new(&len),
        std::io::IoSlice::new(payload),
    ];
    write_all_vectored(writer, &bufs).await?;
    Ok(())
}

pub async fn read_frame(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
) -> ExtcpResult<Vec<u8>> {
    read_frame_with_limit(reader, DEFAULT_MAX_FRAME_SIZE).await
}

async fn read_frame_with_limit(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > max_size {
        return Err(ExtcpError::MaxFrameSizeExceeded {
            size: len,
            max: max_size,
        });
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload).await?;
    Ok(payload)
}

pub async fn write_frame_auto(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    payload: &[u8],
    compress_threshold: usize,
) -> ExtcpResult<()> {
    if payload.len() > compress_threshold {
        if payload.len() > CHUNK_SIZE * 2 {
            // Large payload → chunked streaming compression (constant memory)
            write_frame_chunked(writer, payload).await?;
        } else {
            // Medium payload → single zstd frame
            let compressed = zstd::encode_all(payload, 0)
                .map_err(|e| ExtcpError::Compression(e.to_string()))?;
            let total = 1 + compressed.len();
            let len = (total as u32).to_le_bytes();
            let bufs = [
                std::io::IoSlice::new(&len),
                std::io::IoSlice::new(&[FLAG_ZSTD]),
                std::io::IoSlice::new(&compressed),
            ];
            write_all_vectored(writer, &bufs).await?;
        }
    } else {
        let total = 1 + payload.len();
        let total_u32 = total as u32;
        let len = total_u32.to_le_bytes();
        let bufs = [
            std::io::IoSlice::new(&len),
            std::io::IoSlice::new(&[FLAG_RAW]),
            std::io::IoSlice::new(payload),
        ];
        write_all_vectored(writer, &bufs).await?;
    }
    Ok(())
}

/// Write a large payload as chunked zstd-compressed sub-frames.
///
/// Wire format:
///   [4B total_size][1B FLAG_CHUNKED][4B chunk_count]
///   [4B chunk0_outer_len][1B FLAG_ZSTD][compressed_chunk0]
///   [4B chunk1_outer_len][1B FLAG_ZSTD][compressed_chunk1]
///   ...
async fn write_frame_chunked(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    payload: &[u8],
) -> ExtcpResult<()> {
    let total_chunks = payload.len().div_ceil(CHUNK_SIZE);

    // Write outer frame: [4B len][1B FLAG_CHUNKED][4B chunk_count]
    let frame_payload_len = 1u32 + 4; // flag + chunk_count
    let mut header = Vec::with_capacity(4 + 5);
    header.extend_from_slice(&frame_payload_len.to_le_bytes());
    header.push(FLAG_CHUNKED);
    header.extend_from_slice(&(total_chunks as u32).to_le_bytes());
    write_all_vectored(writer, &[std::io::IoSlice::new(&header)]).await?;

    // Write each chunk as a sub-frame: [4B outer_len][1B FLAG_ZSTD][compressed_data]
    for chunk_idx in 0..total_chunks {
        let start = chunk_idx * CHUNK_SIZE;
        let end = std::cmp::min(start + CHUNK_SIZE, payload.len());
        let chunk = &payload[start..end];

        let compressed = zstd::encode_all(chunk, 0)
            .map_err(|e| ExtcpError::Compression(e.to_string()))?;

        let outer_len = (1 + compressed.len()) as u32; // flag + compressed
        let outer_len_bytes = outer_len.to_le_bytes();

        let bufs = [
            std::io::IoSlice::new(&outer_len_bytes),
            std::io::IoSlice::new(&[FLAG_ZSTD]),
            std::io::IoSlice::new(&compressed),
        ];
        write_all_vectored(writer, &bufs).await?;
    }
    Ok(())
}

async fn read_frame_auto(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Vec<u8>> {
    let inner = read_frame_with_limit(reader, max_size).await?;
    if inner.is_empty() {
        return Err(ExtcpError::Compression("empty frame".into()));
    }
    let flag = inner[0];
    let data = &inner[1..];
    match flag {
        FLAG_RAW => Ok(data.to_vec()),
        FLAG_ZSTD => zstd::decode_all(data)
            .map_err(|e| ExtcpError::Compression(e.to_string())),
        FLAG_CHUNKED => read_chunked_payload(reader, data).await,
        _ => Err(ExtcpError::Compression(format!(
            "unknown compression flag: {:#04x}",
            flag
        ))),
    }
}

/// Read chunked payload from the stream.
/// `data` contains: [4B chunk_count] (the rest of the header after FLAG_CHUNKED).
async fn read_chunked_payload(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    data: &[u8],
) -> ExtcpResult<Vec<u8>> {
    if data.len() < 4 {
        return Err(ExtcpError::Compression("chunked header too short".into()));
    }
    let chunk_count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;

    let mut result = Vec::new();
    for _ in 0..chunk_count {
        let sub_frame = read_frame_with_limit(reader, DEFAULT_MAX_FRAME_SIZE).await?;
        if sub_frame.is_empty() {
            return Err(ExtcpError::Compression("empty chunk frame".into()));
        }
        let sub_flag = sub_frame[0];
        let sub_data = &sub_frame[1..];
        match sub_flag {
            FLAG_ZSTD => {
                let decompressed = zstd::decode_all(sub_data)
                    .map_err(|e| ExtcpError::Compression(e.to_string()))?;
                result.extend_from_slice(&decompressed);
            }
            _ => {
                return Err(ExtcpError::Compression(format!(
                    "chunk sub-frame flag must be ZSTD, got: {:#04x}",
                    sub_flag
                )));
            }
        }
    }
    Ok(result)
}

pub async fn send_request(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    req: &Request,
) -> ExtcpResult<()> {
    let encoded = bincode::serde::encode_to_vec(req, bincode::config::legacy())?;
    write_frame(writer, &encoded).await
}

pub async fn send_request_auto(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    req: &Request,
    compress_threshold: usize,
) -> ExtcpResult<()> {
    let encoded = bincode::serde::encode_to_vec(req, bincode::config::legacy())?;
    write_frame_auto(writer, &encoded, compress_threshold).await
}

pub async fn recv_request(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
) -> ExtcpResult<Request> {
    recv_request_with_limit(reader, DEFAULT_MAX_FRAME_SIZE).await
}

pub async fn recv_request_with_limit(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Request> {
    let payload = read_frame_with_limit(reader, max_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}

pub async fn recv_request_auto(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Request> {
    let payload = read_frame_auto(reader, max_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}

pub async fn send_response(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    res: &mut Response,
    request_id: u64,
) -> ExtcpResult<()> {
    res.id = request_id;
    let encoded = bincode::serde::encode_to_vec(res, bincode::config::legacy())?;
    write_frame(writer, &encoded).await
}

pub async fn send_response_auto(
    writer: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    res: &mut Response,
    compress_threshold: usize,
    request_id: u64,
) -> ExtcpResult<()> {
    res.id = request_id;
    let encoded = bincode::serde::encode_to_vec(res, bincode::config::legacy())?;
    write_frame_auto(writer, &encoded, compress_threshold).await
}

pub async fn recv_response(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
) -> ExtcpResult<Response> {
    recv_response_with_limit(reader, DEFAULT_MAX_FRAME_SIZE).await
}

pub async fn recv_response_with_limit(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Response> {
    let payload = read_frame_with_limit(reader, max_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}

pub async fn recv_response_auto(
    reader: &mut (impl tokio::io::AsyncReadExt + Unpin),
    max_size: usize,
) -> ExtcpResult<Response> {
    let payload = read_frame_auto(reader, max_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}

#[cfg(test)]
#[path = "tests/protocol_tests.rs"]
mod tests;
