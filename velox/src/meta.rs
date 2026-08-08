//! Informasi file & folder — exists, size, remove.

use std::fs;
use std::path::Path;

use crate::error::{VeloxError, VeloxResult};

/// Apakah path ada (file atau folder)?
pub fn exists(path: impl AsRef<Path>) -> bool {
    path.as_ref().exists()
}

/// Apakah path berupa file?
pub fn is_file(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_file()
}

/// Apakah path berupa folder?
pub fn is_dir(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}

/// Ukuran file dalam byte.
pub fn size(path: impl AsRef<Path>) -> VeloxResult<u64> {
    let p = path.as_ref();
    let meta = fs::metadata(p).map_err(|_| VeloxError::NotFound(p.to_path_buf()))?;
    Ok(meta.len())
}

/// Buat folder beserta parent-nya secara rekursif (idempoten — tidak error
/// bila folder sudah ada).
pub fn create_dir_all(path: impl AsRef<Path>) -> VeloxResult<()> {
    Ok(fs::create_dir_all(path.as_ref())?)
}

/// Hapus file (atau folder beserta isinya bila path berupa folder).
pub fn remove(path: impl AsRef<Path>) -> VeloxResult<()> {
    let p = path.as_ref();
    if p.is_dir() {
        fs::remove_dir_all(p)?;
    } else {
        fs::remove_file(p)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("velox_meta_{}_{name}", std::process::id()))
    }

    #[test]
    fn exists_and_size() {
        let p = tmp("f.bin");
        let _ = fs::remove_file(&p);
        assert!(!exists(&p));
        fs::write(&p, b"12345").unwrap();
        assert!(exists(&p));
        assert!(is_file(&p));
        assert_eq!(size(&p).unwrap(), 5);
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn remove_file_and_dir() {
        let file = tmp("r.bin");
        fs::write(&file, b"x").unwrap();
        remove(&file).unwrap();
        assert!(!exists(&file));

        let dir = tmp("rd");
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub/f.txt"), b"y").unwrap();
        remove(&dir).unwrap();
        assert!(!exists(&dir));
    }

    #[test]
    fn create_dir_all_recursive() {
        let base = tmp("cd");
        let p = base.join("a/b/c");
        create_dir_all(&p).unwrap();
        assert!(exists(&p));
        assert!(is_dir(&p));
        // Idempoten — panggil lagi saat sudah ada tidak error
        create_dir_all(&p).unwrap();
        let _ = fs::remove_dir_all(&base);
    }
}
