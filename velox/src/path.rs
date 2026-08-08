//! Operasi path yang aman — sanitasi nama & proteksi path traversal.

use std::path::{Component, Path, PathBuf};

use crate::error::{VeloxError, VeloxResult};

/// Bersihkan nama file dari separator, karakter berbahaya, dan traversal.
///
/// Mengganti `/` dan `\` dengan `_`, menolak nama kosong, mengandung `..`,
/// NUL, atau karakter absolut. Nama valid (mis. `photo.jpg`) dikembalikan apa
/// adanya — tanpa alokasi tambahan bila tidak perlu.
pub fn sanitize_name(name: &str) -> VeloxResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(VeloxError::InvalidPath("file name is empty".into()));
    }
    if trimmed.contains('\0') {
        return Err(VeloxError::InvalidPath("file name contains NUL byte".into()));
    }
    let clean = trimmed.replace(['/', '\\'], "_").replace(':', "_");
    if clean == "." || clean == ".." || clean.contains("..") {
        return Err(VeloxError::Traversal(format!(
            "file name '{clean}' escapes the directory"
        )));
    }
    Ok(clean)
}

/// Apakah sebuah path melakukan traversal (memuat `..`), absolut, root-relative,
/// atau memuat prefix drive (`C:foo`)? Semua bentuk ini bisa "kabur" dari base.
pub fn is_traversal(path: &Path) -> bool {
    path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}

/// Pastikan `target` benar-benar berada di dalam `base` (setelah canonicalize).
pub fn ensure_within(base: impl AsRef<Path>, target: impl AsRef<Path>) -> VeloxResult<()> {
    let base = base
        .as_ref()
        .canonicalize()
        .map_err(|_| VeloxError::InvalidPath(format!("base '{}' not found", base.as_ref().display())))?;
    let target = target
        .as_ref()
        .canonicalize()
        .map_err(|_| {
            VeloxError::Traversal(format!(
                "target '{}' cannot be resolved",
                target.as_ref().display()
            ))
        })?;
    if !target.starts_with(&base) {
        return Err(VeloxError::Traversal(format!(
            "'{}' is outside '{}'",
            target.display(),
            base.display()
        )));
    }
    Ok(())
}

/// Gabung `base` dengan nama file yang sudah di-sanitasi (anti-traversal).
///
/// Nama absolut (`/etc/passwd`, `C:\\x`) ditolak karena sanitize_name
/// mengganti separator; `..` ditolak secara eksplisit.
pub fn safe_join(base: impl AsRef<Path>, name: &str) -> VeloxResult<PathBuf> {
    let clean = sanitize_name(name)?;
    Ok(base.as_ref().join(clean))
}

/// Gaya separator untuk [`pretty_path`] — pilihan developer, bukan tergantung OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathStyle {
    /// Forward slash tunggal — `folder/1/2/3` (Unix/Linux/macOS/web).
    Unix,
    /// Backslash tunggal — `folder\1\2\3` (Windows).
    Windows,
    /// Forward slash ganda — `folder//1//2//3`.
    UnixDouble,
    /// Backslash ganda — `folder\\1\\2\\3`.
    WindowsDouble,
    /// Forward slash ter-escape — `folder\/1\/2\/3` (aman di string JSON).
    JsonEscaped,
    /// Backslash + slash ter-escape — `folder\\\/1\\\/2\\\/3` (Windows di dalam JSON).
    JsonWindows,
}

impl PathStyle {
    fn separator(self) -> &'static str {
        match self {
            PathStyle::Unix => "/",
            PathStyle::Windows => "\\",
            PathStyle::UnixDouble => "//",
            PathStyle::WindowsDouble => "\\\\",
            PathStyle::JsonEscaped => "\\/",
            PathStyle::JsonWindows => "\\\\\\/",
        }
    }
}

/// Normalisasi path ke satu gaya separator yang **seragam**.
///
/// Input dipisah oleh `/` dan `\` (bebas campuran), lalu komponen digabung
/// ulang dengan separator sesuai `style`. Komponen kosong (hasil separator
/// ganda) dan `.` dibuang; `..` dipertahankan apa adanya — fungsi ini murni
/// formatting, bukan validasi traversal (pakai [`sanitize_name`]/[`safe_join`]
/// untuk itu). Leading separator (path root, mis. `/` atau `C:\`) dipertahankan.
///
/// ```
/// use velox::path::{pretty_path, PathStyle};
///
/// assert_eq!(pretty_path("folder\\1/2\\3", PathStyle::Unix), "folder/1/2/3");
/// assert_eq!(pretty_path("folder//1//2", PathStyle::Unix), "folder/1/2");
/// assert_eq!(pretty_path("folder/1/2", PathStyle::Windows), "folder\\1\\2");
/// assert_eq!(pretty_path("folder/1/2", PathStyle::JsonEscaped), "folder\\/1\\/2");
/// ```
pub fn pretty_path(path: &str, style: PathStyle) -> String {
    let leading = path.starts_with('/') || path.starts_with('\\');
    let sep = style.separator();

    let parts: Vec<&str> = path
        .split(['/', '\\'])
        .filter(|c| !c.is_empty() && *c != ".")
        .collect();

    if parts.is_empty() {
        return if leading { sep.to_string() } else { String::new() };
    }

    let mut out = String::with_capacity(path.len());
    if leading {
        out.push_str(sep);
    }
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_normal_name() {
        assert_eq!(sanitize_name("photo.jpg").unwrap(), "photo.jpg");
        assert_eq!(sanitize_name("  report 2026.txt ").unwrap(), "report 2026.txt");
    }

    #[test]
    fn sanitize_rejects_empty() {
        assert!(matches!(
            sanitize_name("   "),
            Err(VeloxError::InvalidPath(_))
        ));
        assert!(matches!(
            sanitize_name(""),
            Err(VeloxError::InvalidPath(_))
        ));
    }

    #[test]
    fn sanitize_rejects_traversal() {
        assert!(matches!(sanitize_name("../evil"), Err(VeloxError::Traversal(_))));
        assert!(matches!(sanitize_name(".."), Err(VeloxError::Traversal(_))));
        assert!(matches!(sanitize_name("a/../../b"), Err(VeloxError::Traversal(_))));
    }

    #[test]
    fn sanitize_replaces_separators() {
        assert_eq!(sanitize_name("a/b\\c").unwrap(), "a_b_c");
    }

    #[test]
    fn sanitize_rejects_nul() {
        assert!(matches!(sanitize_name("bad\0name"), Err(VeloxError::InvalidPath(_))));
    }

    #[test]
    fn is_traversal_detects_bad_paths() {
        assert!(is_traversal(Path::new("../x")));
        assert!(is_traversal(Path::new("/etc/passwd")));
        assert!(!is_traversal(Path::new("folder/file.txt")));
    }

    #[test]
    fn safe_join_keeps_inside_base() {
        let joined = safe_join("base/dir", "photo.jpg").unwrap();
        assert_eq!(joined, PathBuf::from("base/dir/photo.jpg"));
    }

    #[test]
    fn safe_join_rejects_escape() {
        assert!(safe_join("base", "../../etc").is_err());
    }

    #[test]
    fn ensure_within_ok_and_reject() {
        let tmp = std::env::temp_dir().join(format!("velox_ensure_{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("in")).unwrap();
        std::fs::write(tmp.join("in/f.txt"), b"x").unwrap();
        std::fs::create_dir_all(tmp.join("out")).unwrap();
        std::fs::write(tmp.join("out/f.txt"), b"x").unwrap();

        assert!(ensure_within(&tmp, tmp.join("in/f.txt")).is_ok());
        assert!(ensure_within(tmp.join("in"), tmp.join("out/f.txt")).is_err());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn pretty_path_unix() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::Unix), "folder/1/2/3");
    }

    #[test]
    fn pretty_path_windows() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::Windows), "folder\\1\\2\\3");
    }

    #[test]
    fn pretty_path_unix_double() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::UnixDouble), "folder//1//2//3");
    }

    #[test]
    fn pretty_path_windows_double() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::WindowsDouble), "folder\\\\1\\\\2\\\\3");
    }

    #[test]
    fn pretty_path_json_escaped() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::JsonEscaped), "folder\\/1\\/2\\/3");
    }

    #[test]
    fn pretty_path_json_windows() {
        assert_eq!(pretty_path("folder/1/2/3", PathStyle::JsonWindows), "folder\\\\\\/1\\\\\\/2\\\\\\/3");
    }

    #[test]
    fn pretty_path_normalizes_mixed_separators() {
        assert_eq!(pretty_path("folder\\1/2\\3", PathStyle::Unix), "folder/1/2/3");
        assert_eq!(pretty_path("folder/1\\2", PathStyle::Windows), "folder\\1\\2");
        assert_eq!(pretty_path("folder\\1/2", PathStyle::UnixDouble), "folder//1//2");
    }

    #[test]
    fn pretty_path_removes_duplicates_and_dots() {
        assert_eq!(pretty_path("folder//1///2", PathStyle::Unix), "folder/1/2");
        assert_eq!(pretty_path("folder/1/./2", PathStyle::Unix), "folder/1/2");
    }

    #[test]
    fn pretty_path_preserves_leading_separator() {
        assert_eq!(pretty_path("/etc/passwd", PathStyle::Unix), "/etc/passwd");
        assert_eq!(pretty_path("/etc/passwd", PathStyle::Windows), "\\etc\\passwd");
        assert_eq!(pretty_path("C:\\folder\\file", PathStyle::Windows), "C:\\folder\\file");
    }

    #[test]
    fn pretty_path_preserves_parent_dir() {
        assert_eq!(pretty_path("../a", PathStyle::Unix), "../a");
        assert_eq!(pretty_path("a/../b", PathStyle::Unix), "a/../b");
    }

    #[test]
    fn pretty_path_empty_input() {
        assert_eq!(pretty_path("", PathStyle::Unix), "");
        assert_eq!(pretty_path("", PathStyle::Windows), "");
    }
}
