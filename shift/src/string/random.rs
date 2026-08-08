use crate::rng::random_index;
use crate::ShiftString;

fn generate_random(len: usize, charset: &[u8]) -> String {
    if charset.is_empty() { return String::new(); }
    let mut result = String::with_capacity(len);
    for _ in 0..len {
        let idx = random_index(charset.len());
        result.push(charset[idx] as char);
    }
    result
}

impl ShiftString<'_> {
    pub fn random_alpha(len: usize) -> String {
        generate_random(len, b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")
    }

    pub fn random_alphanumeric(len: usize) -> String {
        generate_random(len, b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")
    }

    pub fn random_numeric(len: usize) -> String {
        generate_random(len, b"0123456789")
    }

    pub fn random_hex(len: usize) -> String {
        generate_random(len, b"0123456789abcdef")
    }

    pub fn random_upper(len: usize) -> String {
        generate_random(len, b"ABCDEFGHIJKLMNOPQRSTUVWXYZ")
    }

    pub fn random_lower(len: usize) -> String {
        generate_random(len, b"abcdefghijklmnopqrstuvwxyz")
    }

    pub fn random_special(len: usize) -> String {
        generate_random(len, b"!@#$%^&*()_+-=[]{}|;':\",./<>?~`")
    }

    pub fn random_chars(len: usize, charset: &str) -> String {
        generate_random(len, charset.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use crate::ShiftString;

    #[test]
    fn test_random_alpha_len() {
        let s = ShiftString::random_alpha(10);
        assert_eq!(s.len(), 10);
        assert!(s.chars().all(|c| c.is_ascii_alphabetic()));
    }

    #[test]
    fn test_random_alphanumeric() {
        let s = ShiftString::random_alphanumeric(15);
        assert_eq!(s.len(), 15);
        assert!(s.chars().all(|c| c.is_ascii_alphanumeric()));
    }

    #[test]
    fn test_random_numeric() {
        let s = ShiftString::random_numeric(8);
        assert_eq!(s.len(), 8);
        assert!(s.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_random_hex() {
        let s = ShiftString::random_hex(6);
        assert_eq!(s.len(), 6);
        assert!(s.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_random_upper() {
        let s = ShiftString::random_upper(5);
        assert_eq!(s.len(), 5);
        assert!(s.chars().all(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn test_random_lower() {
        let s = ShiftString::random_lower(5);
        assert_eq!(s.len(), 5);
        assert!(s.chars().all(|c| c.is_ascii_lowercase()));
    }

    #[test]
    fn test_random_special() {
        let s = ShiftString::random_special(5);
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn test_random_zero_len() {
        let s = ShiftString::random_alpha(0);
        assert_eq!(s, "");
    }

    #[test]
    fn test_random_different_calls() {
        let a = ShiftString::random_alpha(20);
        let b = ShiftString::random_alpha(20);
        assert_ne!(a, b);
    }
}
