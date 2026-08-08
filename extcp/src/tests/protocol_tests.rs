use super::*;
use std::sync::Arc;

#[test]
fn test_request_builder() {
    let req = Request::builder("ping")
        .data(b"hello")
        .header("auth", "tok123")
        .build();

    assert_eq!(req.route.as_ref(), "ping");
    assert_eq!(req.data, b"hello");
    assert!(req.id > 0);
    assert_eq!(req.get_header("auth"), Some("tok123"));
    assert_eq!(req.get_header("missing"), None);
}

#[test]
fn test_response_builders() {
    let r1 = Response::ok(serde_json::json!("pong")).build();
    assert_eq!(r1.status, status::OK);
    assert!(r1.is_ok());
    assert!(!r1.is_error());

    let r2 = Response::bad_request("invalid").build();
    assert_eq!(r2.status, status::BAD_REQUEST);
    assert!(r2.is_error());

    let r3 = Response::send(serde_json::json!({"a":1})).header("content-type", "application/json").build();
    assert_eq!(r3.get_header("content-type"), Some("application/json"));

    let r4 = Response::not_found("x").id(42).build();
    assert_eq!(r4.id, 42);
    assert_eq!(r4.status, status::NOT_FOUND);
}

#[test]
fn test_request_roundtrip() {
    let req = Request::builder("ping")
        .data(b"hello")
        .header("k", "v")
        .build();
    let encoded = bincode::serde::encode_to_vec(&req, bincode::config::legacy()).unwrap();
    let (decoded, _): (Request, _) = bincode::serde::decode_from_slice(&encoded, bincode::config::legacy()).unwrap();
    assert_eq!(decoded.route.as_ref(), "ping");
    assert_eq!(decoded.data, b"hello");
    assert_eq!(decoded.headers, vec![(Arc::from("k"), Arc::from("v"))]);
}

#[test]
fn test_response_roundtrip() {
    let res = Response::ok(serde_json::json!("pong"))
        .id(99)
        .header("x", "y")
        .build();
    let encoded = bincode::serde::encode_to_vec(&res, bincode::config::legacy()).unwrap();
    let (decoded, _): (Response, _) = bincode::serde::decode_from_slice(&encoded, bincode::config::legacy()).unwrap();
    assert_eq!(decoded.status, 200);
    assert_eq!(decoded.id, 99);
    assert_eq!(decoded.data, serde_json::json!("pong"));
    let mut expected_headers = ahash::AHashMap::new();
    expected_headers.insert(Arc::from("x"), Arc::from("y"));
    assert_eq!(decoded.headers, expected_headers);
}

#[tokio::test]
async fn test_frame_roundtrip() {
    let data = b"test payload";
    let mut buf = Vec::new();
    write_frame(&mut buf, data).await.unwrap();
    let mut cursor = std::io::Cursor::new(buf);
    let result = read_frame(&mut cursor).await.unwrap();
    assert_eq!(result, data);
}

#[tokio::test]
async fn test_auto_compression_roundtrip() {
    let small = b"hi";
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, small, 1024).await.unwrap();
    let mut cursor = std::io::Cursor::new(buf.clone());
    let decoded = read_frame_auto(&mut cursor, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded, small);

    let big = vec![42u8; 2048];
    let mut buf2 = Vec::new();
    write_frame_auto(&mut buf2, &big, 1024).await.unwrap();
    assert!(buf2.len() < big.len() + 1 + 8);
    let mut cursor2 = std::io::Cursor::new(buf2);
    let decoded2 = read_frame_auto(&mut cursor2, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded2, big);
}

#[tokio::test]
async fn test_send_recv_request() {
    let req = Request::builder("user/create")
        .data(bincode::serde::encode_to_vec("test_data", bincode::config::legacy()).unwrap())
        .build();
    let mut buf = Vec::new();
    send_request(&mut buf, &req).await.unwrap();
    let mut cursor = std::io::Cursor::new(buf);
    let decoded = recv_request(&mut cursor).await.unwrap();
    assert_eq!(decoded.route.as_ref(), "user/create");
}

#[tokio::test]
async fn test_send_recv_response() {
    let mut res = Response::ok(serde_json::json!([1, 2, 3])).build();
    let mut buf = Vec::new();
    send_response(&mut buf, &mut res, 42).await.unwrap();
    let mut cursor = std::io::Cursor::new(buf);
    let decoded = recv_response(&mut cursor).await.unwrap();
    assert_eq!(decoded.status, 200);
    assert_eq!(decoded.data, serde_json::json!([1, 2, 3]));
    assert_eq!(decoded.id, 42);
}

#[tokio::test]
async fn test_max_frame_size_reject() {
    let mut buf = Vec::new();
    let huge_len = (DEFAULT_MAX_FRAME_SIZE as u32 + 1).to_le_bytes();
    buf.extend_from_slice(&huge_len);
    buf.extend_from_slice(&[0u8; 64]);
    let mut cursor = std::io::Cursor::new(buf);
    let result = read_frame(&mut cursor).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ExtcpError::MaxFrameSizeExceeded { .. }));
}

#[tokio::test]
async fn test_chunked_compression_roundtrip() {
    // Payload > 2 * CHUNK_SIZE → triggers chunked path
    let payload = vec![0xABu8; CHUNK_SIZE * 3 + 100];
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, &payload, 1024).await.unwrap();

    let mut cursor = std::io::Cursor::new(buf.clone());
    let decoded = read_frame_auto(&mut cursor, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded, payload);

    // Verify FLAG_CHUNKED was used (not FLAG_ZSTD single-frame)
    // Wire: [4B frame_len=5][1B FLAG_CHUNKED][4B chunk_count]
    let frame_len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    assert_eq!(frame_len, 5); // flag + chunk_count
    assert_eq!(buf[4], FLAG_CHUNKED);
}

#[tokio::test]
async fn test_chunked_compression_multiple_chunks() {
    // Exactly 3 chunks
    let payload = vec![0xCDu8; CHUNK_SIZE * 3];
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, &payload, 1024).await.unwrap();

    let mut cursor = std::io::Cursor::new(buf);
    let decoded = read_frame_auto(&mut cursor, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded, payload);
}

#[tokio::test]
async fn test_chunked_compression_boundary() {
    // Payload = CHUNK_SIZE * 2 (exactly threshold → triggers chunked)
    let payload = vec![0x77u8; CHUNK_SIZE * 2];
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, &payload, 1024).await.unwrap();

    let mut cursor = std::io::Cursor::new(buf);
    let decoded = read_frame_auto(&mut cursor, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded, payload);
}

#[tokio::test]
async fn test_chunked_compression_empty() {
    let payload = vec![0x11u8; 0];
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, &payload, 1024).await.unwrap();
    let mut cursor = std::io::Cursor::new(buf);
    let decoded = read_frame_auto(&mut cursor, 64 * 1024 * 1024).await.unwrap();
    assert_eq!(decoded, payload);
}

#[tokio::test]
async fn test_chunked_compression_with_frame_reader() {
    let payload = vec![0x55u8; CHUNK_SIZE * 2 + 500];
    let mut buf = Vec::new();
    write_frame_auto(&mut buf, &payload, 1024).await.unwrap();

    let mut cursor = std::io::Cursor::new(buf);
    let mut frame_reader = FrameReader::new(64 * 1024 * 1024);
    let decoded = frame_reader.read_frame_auto(&mut cursor).await.unwrap();
    assert_eq!(decoded.as_ref(), payload.as_slice());
}
