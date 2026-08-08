//! Baca file — cepat, binary-safe, dengan opsi streaming chunk & range.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Take, Write};
use std::path::Path;

use crate::error::{VeloxError, VeloxResult};

/// Ukuran chunk default untuk streaming (64 KB — konsisten dengan extcp).
pub const DEFAULT_CHUNK_SIZE: usize = 64 * 1024;

/// Baca seluruh file sebagai byte mentah (binary-safe, tidak ada asumsi UTF-8).
pub fn read(path: impl AsRef<Path>) -> VeloxResult<Vec<u8>> {
    let p = path.as_ref();
    let mut file = File::open(p).map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

/// Baca file sebagai `String`. Byte yang bukan UTF-8 valid diganti lossy (`�`)
/// — tidak pernah panic.
pub fn read_string(path: impl AsRef<Path>) -> VeloxResult<String> {
    Ok(String::from_utf8_lossy(&read(path)?).into_owned())
}

/// Iterator streaming: baca file per-chunk, memori tetap seukuran satu chunk.
///
/// `R` umumnya `BufReader<File>` (hasil `chunks`) atau `Take<BufReader<File>>`
/// (hasil `chunks_range`). Metode `skip`/`position` tersedia bila `R: Seek`.
pub struct ChunkReader<R: Read = BufReader<File>> {
    reader: R,
    chunk_size: usize,
    eof: bool,
}

impl ChunkReader<BufReader<File>> {
    /// Buka file untuk dibaca per-chunk.
    pub fn new(path: impl AsRef<Path>, chunk_size: usize) -> VeloxResult<Self> {
        let p = path.as_ref();
        let file = File::open(p).map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
        Ok(Self {
            reader: BufReader::with_capacity(chunk_size.max(1), file),
            chunk_size: chunk_size.max(1),
            eof: false,
        })
    }

    /// Baca hanya rentang byte `[offset, offset + len)` secara streaming.
    /// Bila `offset` melewati akhir file, iterator kosong.
    pub fn range(
        path: impl AsRef<Path>,
        offset: u64,
        len: u64,
        chunk_size: usize,
    ) -> VeloxResult<ChunkReader<Take<BufReader<File>>>> {
        let p = path.as_ref();
        let file = File::open(p).map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
        let mut reader = BufReader::with_capacity(chunk_size.max(1), file);
        reader.seek(SeekFrom::Start(offset))?;
        Ok(ChunkReader {
            reader: reader.take(len),
            chunk_size: chunk_size.max(1),
            eof: false,
        })
    }
}

impl<R: Read> ChunkReader<R> {
    /// Ukuran chunk aktif.
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Salin sisa file ke `out` dengan **satu buffer** (tanpa alokasi
    /// per-chunk) — streaming cepat untuk operasi pipe/copy.
    ///
    /// Mengembalikan jumlah byte yang disalin.
    pub fn copy_to<W: Write>(&mut self, out: &mut W) -> VeloxResult<u64> {
        let mut buf = vec![0u8; self.chunk_size];
        let mut total = 0u64;
        loop {
            match self.reader.read(&mut buf) {
                Ok(0) => {
                    self.eof = true;
                    return Ok(total);
                }
                Ok(n) => {
                    out.write_all(&buf[..n])?;
                    total += n as u64;
                }
                Err(e) => {
                    self.eof = true;
                    return Err(e.into());
                }
            }
        }
    }
}

impl<R: Read + Seek> ChunkReader<R> {
    /// Lompati `n` byte ke depan (byte yang dilewati tidak akan di-iterasi).
    pub fn skip_bytes(&mut self, n: u64) -> VeloxResult<()> {
        if n == 0 {
            return Ok(());
        }
        if n > i64::MAX as u64 {
            self.reader.seek(SeekFrom::End(0))?;
        } else {
            self.reader.seek(SeekFrom::Current(n as i64))?;
        }
        Ok(())
    }

    /// Posisi file saat ini — byte berikutnya yang akan dibaca.
    pub fn position(&mut self) -> VeloxResult<u64> {
        Ok(self.reader.stream_position()?)
    }
}

impl<R: Read> Iterator for ChunkReader<R> {
    type Item = VeloxResult<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.eof {
            return None;
        }
        let mut buf = vec![0u8; self.chunk_size];
        match self.reader.read(&mut buf) {
            Ok(0) => {
                self.eof = true;
                None
            }
            Ok(n) => {
                buf.truncate(n);
                Some(Ok(buf))
            }
            Err(e) => {
                self.eof = true;
                Some(Err(e.into()))
            }
        }
    }
}

/// Buka file untuk dibaca per-chunk (streaming, memori rendah).
pub fn chunks(
    path: impl AsRef<Path>,
    chunk_size: usize,
) -> VeloxResult<ChunkReader<BufReader<File>>> {
    ChunkReader::new(path, chunk_size)
}

/// Baca hanya rentang byte `[offset, offset + len)` per-chunk (streaming).
pub fn chunks_range(
    path: impl AsRef<Path>,
    offset: u64,
    len: u64,
    chunk_size: usize,
) -> VeloxResult<ChunkReader<Take<BufReader<File>>>> {
    ChunkReader::range(path, offset, len, chunk_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp_file(bytes: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("velox_read_{}_{}.bin", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut f = File::create(&path).unwrap();
        f.write_all(bytes).unwrap();
        path
    }

    fn seq_data(n: u32) -> Vec<u8> {
        (0..n).map(|i| (i % 256) as u8).collect()
    }

    #[test]
    fn read_roundtrip_binary() {
        let bytes = vec![0u8, 1, 2, 250, 251, 255];
        let p = tmp_file(&bytes);
        assert_eq!(read(&p).unwrap(), bytes);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn read_string_lossy() {
        let p = tmp_file(&[0x68, 0x69, 0xff, 0xFE]);
        let s = read_string(&p).unwrap();
        assert!(s.starts_with("hi"));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn read_missing_returns_not_found() {
        assert!(matches!(
            read("does-not-exist-xyz.txt"),
            Err(VeloxError::NotFound(_))
        ));
    }

    #[test]
    fn chunks_streams_whole_file() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut collected = Vec::new();
        for chunk in chunks(&p, 128).unwrap() {
            collected.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(collected, data);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunks_smaller_than_chunk_ok() {
        let p = tmp_file(&[1u8, 2, 3]);
        let collected: Vec<Vec<u8>> = chunks(&p, 1024).unwrap().map(|c| c.unwrap()).collect();
        assert_eq!(collected, vec![vec![1, 2, 3]]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunks_range_reads_subset() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut collected = Vec::new();
        for chunk in chunks_range(&p, 100, 300, 128).unwrap() {
            collected.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(collected, &data[100..400]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunks_range_full_file() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut collected = Vec::new();
        for chunk in chunks_range(&p, 0, data.len() as u64, 128).unwrap() {
            collected.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(collected, data);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunks_range_offset_past_eof_is_empty() {
        let p = tmp_file(&[1, 2, 3]);
        let n = chunks_range(&p, 100, 10, 16).unwrap().count();
        assert_eq!(n, 0);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn chunks_range_stops_at_range_end() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut collected = Vec::new();
        // rentang lebih panjang dari file → berhenti di akhir file
        for chunk in chunks_range(&p, 900, 500, 64).unwrap() {
            collected.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(collected, &data[900..]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn skip_skips_bytes_and_tracks_position() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut reader = chunks(&p, 128).unwrap();
        reader.skip_bytes(100).unwrap();
        assert_eq!(reader.position().unwrap(), 100);
        let first = reader.next().unwrap().unwrap();
        assert_eq!(first, &data[100..228]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn skip_zero_is_noop() {
        let data = seq_data(100);
        let p = tmp_file(&data);
        let mut reader = chunks(&p, 16).unwrap();
        reader.skip_bytes(0).unwrap();
        assert_eq!(reader.position().unwrap(), 0);
        let first = reader.next().unwrap().unwrap();
        assert_eq!(first, &data[..16]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn copy_to_streams_into_writer() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut reader = chunks(&p, 128).unwrap();
        let mut out = Vec::new();
        let n = reader.copy_to(&mut out).unwrap();
        assert_eq!(n as usize, data.len());
        assert_eq!(out, data);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn copy_to_after_skip_copies_rest() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut reader = chunks(&p, 128).unwrap();
        reader.skip_bytes(200).unwrap();
        let mut out = Vec::new();
        let n = reader.copy_to(&mut out).unwrap();
        assert_eq!(out, &data[200..]);
        assert_eq!(n as usize, data.len() - 200);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn copy_to_on_range() {
        let data = seq_data(1000);
        let p = tmp_file(&data);
        let mut reader = chunks_range(&p, 50, 150, 64).unwrap();
        let mut out = Vec::new();
        let n = reader.copy_to(&mut out).unwrap();
        assert_eq!(out, &data[50..200]);
        assert_eq!(n as usize, 150);
        let _ = std::fs::remove_file(&p);
    }
}
