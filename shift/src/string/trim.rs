use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn trim(self) -> ShiftString<'static> {
        self.rebuild(self.0.trim().to_string())
    }

    pub fn trim_start(self) -> ShiftString<'static> {
        self.rebuild(self.0.trim_start().to_string())
    }

    pub fn trim_end(self) -> ShiftString<'static> {
        self.rebuild(self.0.trim_end().to_string())
    }

    pub fn trim_chars(self, chars: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let trimmed: String = s.trim_matches(|c: char| chars.contains(c)).to_string();
        ShiftString(Cow::Owned(trimmed))
    }

    pub fn trim_start_chars(self, chars: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let trimmed: String = s.trim_start_matches(|c: char| chars.contains(c)).to_string();
        ShiftString(Cow::Owned(trimmed))
    }

    pub fn trim_end_chars(self, chars: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let trimmed: String = s.trim_end_matches(|c: char| chars.contains(c)).to_string();
        ShiftString(Cow::Owned(trimmed))
    }

    pub fn trim_matches<F>(self, f: F) -> ShiftString<'static>
    where
        F: FnMut(char) -> bool,
    {
        self.rebuild(self.0.trim_matches(f).to_string())
    }

    pub fn strip_prefix(self, prefix: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(stripped) = s.strip_prefix(prefix) {
            ShiftString(Cow::Owned(stripped.to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn strip_suffix(self, suffix: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(stripped) = s.strip_suffix(suffix) {
            ShiftString(Cow::Owned(stripped.to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn ensure_prefix(self, prefix: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.starts_with(prefix) {
            ShiftString(Cow::Owned(s))
        } else {
            ShiftString(Cow::Owned(format!("{}{}", prefix, s)))
        }
    }

    pub fn ensure_suffix(self, suffix: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.ends_with(suffix) {
            ShiftString(Cow::Owned(s))
        } else {
            ShiftString(Cow::Owned(format!("{}{}", s, suffix)))
        }
    }

    pub fn replace_prefix(self, old: &str, new: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(stripped) = s.strip_prefix(old) {
            ShiftString(Cow::Owned(format!("{}{}", new, stripped)))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn replace_suffix(self, old: &str, new: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(stripped) = s.strip_suffix(old) {
            ShiftString(Cow::Owned(format!("{}{}", stripped, new)))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_trim() {
        assert_eq!(Shift::string("  hello  ").trim().build(), "hello");
    }

    #[test]
    fn test_trim_start() {
        assert_eq!(Shift::string("  hello").trim_start().build(), "hello");
    }

    #[test]
    fn test_trim_end() {
        assert_eq!(Shift::string("hello  ").trim_end().build(), "hello");
    }

    #[test]
    fn test_trim_chars() {
        assert_eq!(Shift::string("...hello...").trim_chars(".").build(), "hello");
    }

    #[test]
    fn test_trim_start_chars() {
        assert_eq!(Shift::string("...hello").trim_start_chars(".").build(), "hello");
    }

    #[test]
    fn test_trim_end_chars() {
        assert_eq!(Shift::string("hello...").trim_end_chars(".").build(), "hello");
    }

    #[test]
    fn test_trim_matches() {
        assert_eq!(Shift::string("__hello__").trim_matches(|c| c == '_').build(), "hello");
    }

    #[test]
    fn test_trim_no_change() {
        assert_eq!(Shift::string("hello").trim().build(), "hello");
    }

    #[test]
    fn test_strip_prefix() {
        assert_eq!(Shift::string("hello world").strip_prefix("hello ").build(), "world");
    }

    #[test]
    fn test_strip_prefix_no_match() {
        assert_eq!(Shift::string("hello").strip_prefix("x").build(), "hello");
    }

    #[test]
    fn test_strip_suffix() {
        assert_eq!(Shift::string("hello.txt").strip_suffix(".txt").build(), "hello");
    }

    #[test]
    fn test_ensure_prefix() {
        assert_eq!(Shift::string("world").ensure_prefix("hello ").build(), "hello world");
        assert_eq!(Shift::string("hello world").ensure_prefix("hello ").build(), "hello world");
    }

    #[test]
    fn test_ensure_suffix() {
        assert_eq!(Shift::string("hello").ensure_suffix(".txt").build(), "hello.txt");
        assert_eq!(Shift::string("hello.txt").ensure_suffix(".txt").build(), "hello.txt");
    }

    #[test]
    fn test_replace_prefix() {
        assert_eq!(Shift::string("Mr. Smith").replace_prefix("Mr.", "Ms.").build(), "Ms. Smith");
    }

    #[test]
    fn test_replace_suffix() {
        assert_eq!(Shift::string("hello.txt").replace_suffix(".txt", ".rs").build(), "hello.rs");
    }
}
