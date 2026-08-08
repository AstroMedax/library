//! Contoh lengkap semua kategori API velox.
//!
//! Output deterministik: `cargo run -p velox --example api_demo > examples/api_output.txt`
//! Digunakan untuk memverifikasi `// Output:` di dokumentasi
//! (`src/documentation/README_id.md` & `README_en.md`).

#![allow(clippy::needless_borrows_for_generic_args)]

use std::path::Path;

use velox::prelude::*;
use velox::binary;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = std::env::temp_dir().join(format!("velox_api_demo_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)?;

    sync_section(&tmp)?;
    async_section(&tmp).await?;

    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}

fn sync_section(tmp: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // ---------------------------------------------------------------
    // 1. MEMBACA FILE
    // ---------------------------------------------------------------
    let p = tmp.join("hello.txt");
    velox::write(&p, b"hello velox\n")?;

    println!("read            : {:?}", velox::read(&p)?);
    println!("read_string     : {:?}", velox::read_string(&p)?);

    let mut n: usize = 0;
    for chunk in velox::chunks(&p, 4)? {
        n += chunk?.len();
    }
    println!("chunks_total    : {}", n);

    let range: Vec<Vec<u8>> = velox::chunks_range(&p, 0, 5, 2)?
        .map(|c| c.unwrap())
        .collect();
    println!("chunks_range    : {:?}", range);

    let mut cr = velox::chunks(&p, 2)?;
    cr.skip_bytes(6)?;
    let mut buf = Vec::new();
    cr.copy_to(&mut buf)?;
    println!("skip+copy_to    : {:?} (len {})", buf, buf.len());
    println!("skip_position   : {:?}", cr.position());

    // ---------------------------------------------------------------
    // 2. MENULIS FILE
    // ---------------------------------------------------------------
    let w = tmp.join("sub/deep/out.txt");
    velox::write(&w, b"alpha")?;
    println!("write           : {:?}", velox::read_string(&w)?);

    velox::write_buffered(&w, b"beta")?;
    println!("write_buffered  : {:?}", velox::read_string(&w)?);

    velox::write_fast(&w, b"gamma")?;
    println!("write_fast      : {:?}", velox::read_string(&w)?);

    velox::append(&w, b"+delta")?;
    println!("append          : {:?}", velox::read_string(&w)?);

    let cw = tmp.join("chunk.bin");
    let mut writer = ChunkWriter::new(&cw, 4)?;
    writer.write(b"012345")?;
    writer.write(b"6789")?;
    println!("writer_bytes    : {}", writer.bytes_written());
    println!("writer_capacity : {}", writer.buffer_capacity());
    writer.flush()?;
    writer.finish()?;
    println!("chunk_finish    : {:?}", velox::read_string(&cw)?);

    let aw = tmp.join("atomic.bin");
    let mut atomic = AtomicWriter::new(&aw)?;
    atomic.write(b"atomic")?;
    atomic.commit()?;
    println!("atomic_commit   : {:?}", velox::read_string(&aw)?);

    let nb = tmp.join("nobuff.bin");
    let mut nbw = AtomicWriter::new_buffered(&nb)?;
    nbw.write(b"fast")?;
    nbw.commit()?;
    println!("atomic_buffered : {:?}", velox::read_string(&nb)?);

    // ---------------------------------------------------------------
    // 3. PATH AMAN
    // ---------------------------------------------------------------
    println!("sanitize_normal : {:?}", velox::path::sanitize_name("photo.jpg")?);
    println!("sanitize_clean  : {:?}", velox::path::sanitize_name("a/b\\c")?);
    println!("sanitize_trim   : {:?}", velox::path::sanitize_name("  report 2026.txt ")?);
    println!(
        "sanitize_trav   : {:?}",
        velox::path::sanitize_name("../evil").map_err(|e| e.to_string())
    );
    println!("is_trav_yes     : {}", velox::path::is_traversal(Path::new("../x")));
    println!("is_trav_no      : {}", velox::path::is_traversal(Path::new("folder/f.txt")));
    println!("safe_join_port  : {:?}", velox::path::safe_join("data", "photo.jpg")?);
    println!("safe_join       : {:?}", velox::path::safe_join(&tmp, "photo.jpg")?);
    println!(
        "safe_join_err   : {:?}",
        velox::path::safe_join(&tmp, "../../etc").map_err(|e| e.to_string())
    );

    std::fs::create_dir_all(tmp.join("in"))?;
    std::fs::write(tmp.join("in/f.txt"), b"x")?;
    std::fs::create_dir_all(tmp.join("out"))?;
    std::fs::write(tmp.join("out/f.txt"), b"x")?;
    println!(
        "ensure_inside   : {:?}",
        velox::path::ensure_within(&tmp, tmp.join("in/f.txt")).is_ok()
    );
    println!(
        "ensure_outside  : {:?}",
        velox::path::ensure_within(tmp.join("in"), tmp.join("out/f.txt")).map_err(|e| e.to_string())
    );
    println!("pretty_unix     : {:?}", velox::path::pretty_path("a\\b/c", velox::path::PathStyle::Unix));
    println!("pretty_win      : {:?}", velox::path::pretty_path("a/b/c", velox::path::PathStyle::Windows));
    println!("pretty_uni_dbl  : {:?}", velox::path::pretty_path("a/b/c", velox::path::PathStyle::UnixDouble));
    println!("pretty_json     : {:?}", velox::path::pretty_path("a/b/c", velox::path::PathStyle::JsonEscaped));
    println!("pretty_dedup    : {:?}", velox::path::pretty_path("a//b///c", velox::path::PathStyle::Unix));

    // ---------------------------------------------------------------
    // 4. COPY & MOVE
    // ---------------------------------------------------------------
    let src = tmp.join("src.bin");
    velox::write(&src, &(0..100_000u32).map(|i| (i % 256) as u8).collect::<Vec<u8>>())?;

    let dst = tmp.join("dst.bin");
    println!("copy            : {} bytes", velox::copy(&src, &dst)?);
    println!("copy_parallel   : {} bytes", velox::copy_parallel(&src, tmp.join("dst2.bin"))?);

    let b1 = tmp.join("b1.txt");
    let b2 = tmp.join("b2.txt");
    velox::write(&b1, b"one")?;
    velox::write(&b2, b"two")?;
    let report = velox::copy_batch(&[
        (b1.clone(), tmp.join("b1_copy.txt")),
        (b2.clone(), tmp.join("b2_copy.txt")),
        (tmp.join("missing.bin"), tmp.join("nope.bin")),
    ])?;
    println!("copy_batch      : total={} ok={} failed={}", report.total, report.succeeded, report.failed.len());

    velox::move_file(&b1, tmp.join("b1_moved.txt"))?;
    println!("move_file       : src_exists={} dst_exists={}", velox::exists(&b1), velox::exists(tmp.join("b1_moved.txt")));

    // ---------------------------------------------------------------
    // 5. INFORMASI FILE
    // ---------------------------------------------------------------
    println!("exists          : {}", velox::exists(&p));
    println!("is_file         : {}", velox::is_file(&p));
    println!("is_dir          : {}", velox::is_dir(&p));
    println!("size            : {}", velox::size(&p)?);

    let rp = tmp.join("hapus.txt");
    velox::write(&rp, b"x")?;
    velox::remove(&rp)?;
    println!("remove_existed  : {}", velox::exists(&rp));

    // ---------------------------------------------------------------
    // 6. LOCK-FREE HANDLE (SharedFile)
    // ---------------------------------------------------------------
    let mut sf = SharedFile::open(&p, ShareMode::Read)?;
    let mut buf4 = [0u8; 4];
    let nr = sf.read_at(&mut buf4, 0)?;
    println!("shared_read_at  : {:?} (n={})", &buf4[..nr], nr);
    println!("shared_to_end   : {:?}", sf.read_to_end()?);
    println!("shared_len      : {}", sf.len()?);

    // ---------------------------------------------------------------
    // 7. MEMORY-MAPPED (MappedFile)
    // ---------------------------------------------------------------
    let mapped = velox::map(&p)?;
    println!("map_len         : {}", mapped.len());
    println!("map_is_empty    : {}", mapped.is_empty());
    println!("map_read_at     : {:?}", mapped.read_at(0, 5));
    let mut total: usize = 0;
    for c in mapped.chunks(3) {
        total += c.len();
    }
    println!("map_chunks_total: {}", total);

    // ---------------------------------------------------------------
    // 8. DETEKSI TIPE FILE
    // ---------------------------------------------------------------
    let png = detect(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");
    println!("detect_png      : ext={} mime={} image={}", png.ext, png.mime, png.is_image());

    let pdf = detect(b"%PDF-1.4\n...");
    println!("detect_pdf      : ext={} doc={}", pdf.ext, pdf.is_document());

    let jpg = detect(b"\xFF\xD8\xFF\xE0\x00\x10JFIF");
    println!("detect_jpg      : ext={} image={}", jpg.ext, jpg.is_image());

    let gif = detect(b"GIF89a\x01\x00\x01\x00");
    println!("detect_gif      : ext={} image={}", gif.ext, gif.is_image());

    let zip = detect(b"PK\x03\x04\x00\x00\x00\x00\x00");
    println!("detect_zip      : ext={} archive={}", zip.ext, zip.is_archive());

    let exe = detect(b"MZ\x90\x00\x03\x00\x00\x00");
    println!("detect_exe      : ext={} dangerous={}", exe.ext, exe.is_dangerous());

    let wav = detect(b"RIFF\x24\x00\x00\x00WAVEfmt ");
    println!("detect_wav      : ext={} audio={}", wav.ext, wav.is_audio());

    let docx = detect(b"PK\x03\x04\x14\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00word/document.xml");
    println!("detect_docx     : ext={} desc={}", docx.ext, docx.description);

    let empty = detect(b"");
    println!("detect_empty    : ext={:?} desc={}", empty.ext, empty.description);

    let png_path = tmp.join("photo.png");
    velox::write(&png_path, b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR")?;
    let dt = detect_file(&png_path)?;
    println!("detect_file     : ext={} mime={}", dt.ext, dt.mime);
    println!(
        "validate_ok     : {:?}",
        validate_extension("photo.png", &dt).map(|e| e.message)
    );
    println!(
        "validate_bad    : {:?}",
        validate_extension("photo.jpg", &dt).map(|e| e.message)
    );

    // ---------------------------------------------------------------
    // 9. BINARY & TEKS
    // ---------------------------------------------------------------
    println!("is_text         : {}", is_text(b"hello world"));
    println!("is_text_empty   : {}", is_text(b""));
    println!("is_binary       : {}", is_binary(&[0x00, 0xFF, 0x01]));
    println!("encode_hex      : {}", encode_hex(b"\xde\xad\xbe\xef"));
    println!("encode_hex_upper: {}", encode_hex_upper(b"\xde\xad\xbe\xef"));
    println!("decode_hex      : {:?}", decode_hex("DEADBEEF")?);
    println!("encode_base64   : {}", encode_base64(b"hello"));
    println!("decode_base64   : {:?}", decode_base64("aGVsbG8=")?);

    println!("read_u32_le     : {:?}", binary::read_u32_le(&[0x04, 0x03, 0x02, 0x01]));
    println!("read_u16_be     : {:?}", binary::read_u16_be(&[0x01, 0x02]));
    let mut ebuf = [0u8; 2];
    let written = binary::write_u16_be(&mut ebuf, 0x0102);
    println!("write_u16_be    : n={:?} buf={:?}", written, ebuf);

    // ---------------------------------------------------------------
    // 10. ERROR HANDLING
    // ---------------------------------------------------------------
    let err = velox::read(tmp.join("tidak-ada.txt")).unwrap_err();
    println!("err_display     : {}", err);
    println!("err_variant     : {}", matches!(err, VeloxError::NotFound(_)));

    Ok(())
}

async fn async_section(tmp: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // ---------------------------------------------------------------
    // 11. ASYNC I/O
    // ---------------------------------------------------------------
    let ap = tmp.join("async.txt");
    let mut af = AsyncFile::create(&ap).await?;
    af.write_all_at(b"0123456789", 0).await?;
    drop(af);

    let mut af = AsyncFile::open(&ap).await?;
    let mut abuf = [0u8; 4];
    let nr = af.read_at(&mut abuf, 5).await?;
    println!("async_read_at   : {:?} (n={})", &abuf[..nr], nr);
    println!("async_to_end    : {:?}", af.read_to_end().await?);
    println!("async_len       : {}", af.len().await?);

    let qp = tmp.join("queue.txt");
    let q = IoQueue::new(4);
    q.write(&qp, b"hello").await?;
    println!("queue_to_end    : {:?}", q.read_to_end(&qp).await?);
    println!("queue_len       : {}", q.len(&qp).await?);
    q.write_at(&qp, 2, b"XY").await?;
    println!("queue_write_at  : {:?}", q.read_at(&qp, 0, 5).await?);

    Ok(())
}
