#![cfg(target_os = "linux")]

//! Frame protocol for monoio (io_uring backend).
//! Uses ownership-transfer buffer model: buffers are moved in and returned out.

use monoio::io::{AsyncReadRent, AsyncReadRentExt, AsyncWriteRent, AsyncWriteRentExt};

use super::error::{ExtcpError, ExtcpResult};
use super::protocol::{Request, Response, FLAG_RAW, FLAG_ZSTD};

/// Read a length-prefixed frame from a monoio stream.
/// Returns the raw payload bytes (without the 4-byte length prefix).
pub(crate) async fn read_frame<S: AsyncReadRent>(
    reader: &mut S,
    max_size: usize,
) -> ExtcpResult<Vec<u8>> {
    let len_buf = vec![0u8; 4];
    let (res, len_buf) = reader.read_exact(len_buf).await;
    res.map_err(ExtcpError::Io)?;

    let len = u32::from_le_bytes(len_buf.try_into().map_err(|_| {
        ExtcpError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "invalid length prefix",
        ))
    })?) as usize;

    if len > max_size {
        return Err(ExtcpError::MaxFrameSizeExceeded { size: len, max: max_size });
    }

    let payload_buf = vec![0u8; len];
    let (res, payload_buf) = reader.read_exact(payload_buf).await;
    res.map_err(ExtcpError::Io)?;

    Ok(payload_buf)
}

/// Read a frame with auto-decompression (checks FLAG_RAW / FLAG_ZSTD).
pub(crate) async fn read_frame_auto<S: AsyncReadRent>(
    reader: &mut S,
    max_size: usize,
) -> ExtcpResult<Vec<u8>> {
    let inner = read_frame(reader, max_size).await?;
    if inner.is_empty() {
        return Err(ExtcpError::Compression("empty frame".into()));
    }

    let flag = inner[0];
    let data = &inner[1..];
    match flag {
        FLAG_RAW => Ok(data.to_vec()),
        FLAG_ZSTD => zstd::decode_all(data)
            .map_err(|e| ExtcpError::Compression(e.to_string())),
        _ => Err(ExtcpError::Compression(format!(
            "unknown compression flag: {:#04x}",
            flag
        ))),
    }
}

/// Write a raw length-prefixed frame (no compression).
pub(crate) async fn write_frame<S: AsyncWriteRent>(
    writer: &mut S,
    payload: &[u8],
) -> ExtcpResult<()> {
    let len = (payload.len() as u32).to_le_bytes();
    let mut buf = Vec::with_capacity(4 + payload.len());
    buf.extend_from_slice(&len);
    buf.extend_from_slice(payload);

    let (res, _buf) = writer.write_all(buf).await;
    res.map_err(ExtcpError::Io)?;
    writer.flush().await.map_err(ExtcpError::Io)?;
    Ok(())
}

/// Write a frame with auto-compression (based on threshold).
pub(crate) async fn write_frame_auto<S: AsyncWriteRent>(
    writer: &mut S,
    payload: &[u8],
    compress_threshold: usize,
) -> ExtcpResult<()> {
    let total_len;
    let flag;
    let data;

    if payload.len() > compress_threshold {
        let compressed = zstd::encode_all(payload, 0)
            .map_err(|e| ExtcpError::Compression(e.to_string()))?;
        total_len = 1 + compressed.len();
        flag = FLAG_ZSTD;
        data = compressed;
    } else {
        total_len = 1 + payload.len();
        flag = FLAG_RAW;
        data = payload.to_vec();
    }

    let len = (total_len as u32).to_le_bytes();
    let mut buf = Vec::with_capacity(4 + 1 + data.len());
    buf.extend_from_slice(&len);
    buf.push(flag);
    buf.extend_from_slice(&data);

    let (res, _buf) = writer.write_all(buf).await;
    res.map_err(ExtcpError::Io)?;
    writer.flush().await.map_err(ExtcpError::Io)?;
    Ok(())
}

/// Send a Request (bincode v2 encode + optional compression).
pub(crate) async fn send_request<S: AsyncWriteRent>(
    writer: &mut S,
    req: &Request,
    compress_threshold: usize,
) -> ExtcpResult<()> {
    let encoded = bincode::serde::encode_to_vec(req, bincode::config::legacy())?;
    write_frame_auto(writer, &encoded, compress_threshold).await
}

/// Receive a Request (read frame + optional decompression + bincode v2 decode).
pub(crate) async fn recv_request<S: AsyncReadRent>(
    reader: &mut S,
    max_frame_size: usize,
) -> ExtcpResult<Request> {
    let payload = read_frame_auto(reader, max_frame_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}

/// Send a Response (bincode v2 encode + optional compression).
pub(crate) async fn send_response<S: AsyncWriteRent>(
    writer: &mut S,
    res: &mut Response,
    compress_threshold: usize,
    request_id: u64,
) -> ExtcpResult<()> {
    res.id = request_id;
    let encoded = bincode::serde::encode_to_vec(res, bincode::config::legacy())?;
    write_frame_auto(writer, &encoded, compress_threshold).await
}

/// Receive a Response (read frame + optional decompression + bincode v2 decode).
pub(crate) async fn recv_response<S: AsyncReadRent>(
    reader: &mut S,
    max_frame_size: usize,
) -> ExtcpResult<Response> {
    let payload = read_frame_auto(reader, max_frame_size).await?;
    bincode::serde::decode_from_slice(&payload, bincode::config::legacy())
        .map(|(v, _)| v)
        .map_err(|e| ExtcpError::Deserialize(e.to_string()))
}
