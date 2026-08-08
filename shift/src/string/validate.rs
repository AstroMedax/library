use crate::ShiftString;

impl<'a> ShiftString<'a> {
    pub fn is_alpha(&self) -> bool {
        !self.0.is_empty() && self.0.chars().all(|c| c.is_alphabetic())
    }

    pub fn is_numeric(&self) -> bool {
        !self.0.is_empty() && self.0.chars().all(|c| c.is_ascii_digit())
    }

    pub fn is_alphanumeric(&self) -> bool {
        !self.0.is_empty() && self.0.chars().all(|c| c.is_alphanumeric())
    }

    pub fn is_uppercase(&self) -> bool {
        !self.0.is_empty() && self.0.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase())
    }

    pub fn is_lowercase(&self) -> bool {
        !self.0.is_empty() && self.0.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_lowercase())
    }

    pub fn is_whitespace(&self) -> bool {
        !self.0.is_empty() && self.0.chars().all(|c| c.is_whitespace())
    }

    pub fn is_palindrome(&self) -> bool {
        let chars: Vec<char> = self.0.chars().collect();
        let len = chars.len();
        if len <= 1 { return true; }
        let mut i = 0;
        let mut j = len - 1;
        while i < j {
            if chars[i] != chars[j] {
                return false;
            }
            i += 1;
            j -= 1;
        }
        true
    }

    pub fn has_upper(&self) -> bool {
        self.0.chars().any(|c| c.is_uppercase())
    }

    pub fn has_lower(&self) -> bool {
        self.0.chars().any(|c| c.is_lowercase())
    }

    pub fn has_digit(&self) -> bool {
        self.0.chars().any(|c| c.is_ascii_digit())
    }

    pub fn has_whitespace(&self) -> bool {
        self.0.chars().any(|c| c.is_whitespace())
    }

    pub fn has_special(&self) -> bool {
        self.0.chars().any(|c| !c.is_alphanumeric() && !c.is_whitespace())
    }

    pub fn is_ascii(&self) -> bool {
        self.0.is_ascii()
    }

    pub fn is_title_case(&self) -> bool {
        self.0.split_whitespace().all(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) if c.is_uppercase() => chars.all(|c| !c.is_uppercase()),
                _ => false,
            }
        })
    }

    pub fn is_sentence(&self) -> bool {
        let s = self.0.trim();
        if s.is_empty() { return false; }
        let first = s.chars().next().unwrap();
        first.is_uppercase() && s.ends_with('.')
    }

    pub fn is_hex(&self) -> bool {
        if self.0.is_empty() { return false; }
        self.0.chars().all(|c| c.is_ascii_hexdigit())
    }

    pub fn is_email(&self) -> bool {
        let s = &self.0[..];
        if s.is_empty() || !s.contains('@') { return false; }
        let parts: Vec<&str> = s.split('@').collect();
        if parts.len() != 2 { return false; }
        let (local, domain) = (parts[0], parts[1]);
        if local.is_empty() || domain.is_empty() { return false; }
        domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
    }

    pub fn is_url(&self) -> bool {
        let s = &self.0[..];
        (s.starts_with("http://") || s.starts_with("https://"))
            && s.len() > 10
            && s.contains('.')
    }

    pub fn is_json(&self) -> bool {
        let s = self.0.trim();
        (s.starts_with('{') && s.ends_with('}'))
            || (s.starts_with('[') && s.ends_with(']'))
    }

    pub fn is_base64(&self) -> bool {
        if self.0.is_empty() { return false; }
        let s = self.0.trim_end_matches('=');
        if s.len() % 4 == 1 { return false; }
        s.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')
    }

    pub fn has_tabs(&self) -> bool {
        self.0.contains('\t')
    }

    pub fn has_newlines(&self) -> bool {
        self.0.contains('\n')
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_is_alpha() {
        assert!(Shift::string("hello").is_alpha());
        assert!(!Shift::string("hello1").is_alpha());
        assert!(!Shift::string("").is_alpha());
    }

    #[test]
    fn test_is_numeric() {
        assert!(Shift::string("123").is_numeric());
        assert!(!Shift::string("12a").is_numeric());
        assert!(!Shift::string("").is_numeric());
    }

    #[test]
    fn test_is_alphanumeric() {
        assert!(Shift::string("abc123").is_alphanumeric());
        assert!(!Shift::string("abc 123").is_alphanumeric());
    }

    #[test]
    fn test_is_uppercase() {
        assert!(Shift::string("HELLO").is_uppercase());
    }

    #[test]
    fn test_is_lowercase() {
        assert!(Shift::string("hello").is_lowercase());
    }

    #[test]
    fn test_is_whitespace() {
        assert!(Shift::string("   ").is_whitespace());
        assert!(!Shift::string("  a ").is_whitespace());
    }

    #[test]
    fn test_is_palindrome() {
        assert!(Shift::string("radar").is_palindrome());
        assert!(Shift::string("a").is_palindrome());
        assert!(Shift::string("").is_palindrome());
        assert!(!Shift::string("hello").is_palindrome());
    }

    #[test]
    fn test_has_upper() {
        assert!(Shift::string("Hello").has_upper());
        assert!(!Shift::string("hello").has_upper());
    }

    #[test]
    fn test_has_lower() {
        assert!(Shift::string("Hello").has_lower());
        assert!(!Shift::string("HELLO").has_lower());
    }

    #[test]
    fn test_has_digit() {
        assert!(Shift::string("abc123").has_digit());
        assert!(!Shift::string("abc").has_digit());
    }

    #[test]
    fn test_has_whitespace() {
        assert!(Shift::string("a b").has_whitespace());
        assert!(!Shift::string("ab").has_whitespace());
    }

    #[test]
    fn test_has_special() {
        assert!(Shift::string("hello!").has_special());
        assert!(!Shift::string("hello").has_special());
    }

    #[test]
    fn test_is_ascii() {
        assert!(Shift::string("hello").is_ascii());
        assert!(!Shift::string("héllo").is_ascii());
    }

    #[test]
    fn test_is_title_case() {
        assert!(Shift::string("Hello World").is_title_case());
        assert!(!Shift::string("hello World").is_title_case());
    }

    #[test]
    fn test_is_sentence() {
        assert!(Shift::string("Hello world.").is_sentence());
        assert!(!Shift::string("hello world.").is_sentence());
        assert!(!Shift::string("Hello world").is_sentence());
    }

    #[test]
    fn test_is_hex() {
        assert!(Shift::string("A1B2").is_hex());
        assert!(!Shift::string("GHIJ").is_hex());
        assert!(!Shift::string("").is_hex());
    }

    #[test]
    fn test_is_email() {
        assert!(Shift::string("user@example.com").is_email());
        assert!(!Shift::string("not-an-email").is_email());
        assert!(!Shift::string("@domain.com").is_email());
    }

    #[test]
    fn test_is_url() {
        assert!(Shift::string("https://example.com").is_url());
        assert!(!Shift::string("ftp://example.com").is_url());
        assert!(!Shift::string("example").is_url());
    }

    #[test]
    fn test_is_json() {
        assert!(Shift::string("{\"key\": \"value\"}").is_json());
        assert!(Shift::string("[1, 2, 3]").is_json());
        assert!(!Shift::string("hello").is_json());
    }

    #[test]
    fn test_is_base64() {
        assert!(Shift::string("SGVsbG8=").is_base64());
        assert!(!Shift::string("!!!").is_base64());
    }

    #[test]
    fn test_has_tabs() {
        assert!(Shift::string("a\tb").has_tabs());
        assert!(!Shift::string("ab").has_tabs());
    }

    #[test]
    fn test_has_newlines() {
        assert!(Shift::string("a\nb").has_newlines());
        assert!(!Shift::string("ab").has_newlines());
    }
}
