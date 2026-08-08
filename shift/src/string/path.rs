use crate::ShiftString;
use std::borrow::Cow;
use std::path::Path;

impl<'a> ShiftString<'a> {
    pub fn extension(&self) -> ShiftString<'static> {
        let s = self.0.as_ref();
        if let Some(ext) = Path::new(s).extension() {
            ShiftString(Cow::Owned(ext.to_string_lossy().into_owned()))
        } else {
            ShiftString(Cow::Owned(String::new()))
        }
    }

    pub fn basename(&self) -> ShiftString<'static> {
        let s = self.0.as_ref();
        if let Some(name) = Path::new(s).file_name() {
            ShiftString(Cow::Owned(name.to_string_lossy().into_owned()))
        } else {
            ShiftString(Cow::Owned(s.to_string()))
        }
    }

    pub fn dirname(&self) -> ShiftString<'static> {
        let s = self.0.as_ref();
        if let Some(parent) = Path::new(s).parent() {
            ShiftString(Cow::Owned(parent.to_string_lossy().into_owned()))
        } else {
            ShiftString(Cow::Owned(String::new()))
        }
    }

    pub fn normalize_path(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let normalized = s.replace('\\', "/");
        ShiftString(Cow::Owned(normalized))
    }

    pub fn to_unix_path(self) -> ShiftString<'static> {
        self.normalize_path()
    }

    pub fn to_windows_path(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(s.replace('/', "\\")))
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_extension() {
        assert_eq!(Shift::string("file.rs").extension().build(), "rs");
    }

    #[test]
    fn test_extension_no_ext() {
        assert_eq!(Shift::string("Makefile").extension().build(), "");
    }

    #[test]
    fn test_basename() {
        assert_eq!(Shift::string("/home/user/file.rs").basename().build(), "file.rs");
    }

    #[test]
    fn test_dirname() {
        assert_eq!(Shift::string("/home/user/file.rs").dirname().build(), "/home/user");
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(Shift::string("a\\b\\c").normalize_path().build(), "a/b/c");
    }

    #[test]
    fn test_to_unix_path() {
        assert_eq!(Shift::string("a\\b\\c").to_unix_path().build(), "a/b/c");
    }

    #[test]
    fn test_to_windows_path() {
        assert_eq!(Shift::string("a/b/c").to_windows_path().build(), "a\\b\\c");
    }
}
