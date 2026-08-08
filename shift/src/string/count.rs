use crate::ShiftString;

impl<'a> ShiftString<'a> {
    pub fn count(&self, pattern: &str) -> usize {
        self.0.match_indices(pattern).count()
    }

    pub fn count_words(&self) -> usize {
        self.0.split_whitespace().count()
    }

    pub fn count_lines(&self) -> usize {
        if self.0.is_empty() { 0 } else { self.0.lines().count() }
    }

    pub fn count_chars(&self) -> usize {
        self.0.chars().count()
    }

    pub fn count_bytes(&self) -> usize {
        self.0.len()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn count_vowels(&self) -> usize {
        self.0.chars().filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')).count()
    }

    pub fn count_consonants(&self) -> usize {
        self.0.chars().filter(|c| c.is_alphabetic() && !matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')).count()
    }

    pub fn count_sentences(&self) -> usize {
        if self.0.is_empty() { return 0; }
        let count = self.0.chars().filter(|&c| c == '.' || c == '!' || c == '?').count();
        count.max(1)
    }

    pub fn count_paragraphs(&self) -> usize {
        if self.0.is_empty() { return 0; }
        self.0.split("\n\n").count()
    }

    pub fn count_tabs(&self) -> usize {
        self.0.chars().filter(|&c| c == '\t').count()
    }

    pub fn count_spaces(&self) -> usize {
        self.0.chars().filter(|&c| c == ' ').count()
    }

    pub fn count_newlines(&self) -> usize {
        self.0.chars().filter(|&c| c == '\n').count()
    }

    pub fn count_uppercase(&self) -> usize {
        self.0.chars().filter(|c| c.is_uppercase()).count()
    }

    pub fn count_lowercase(&self) -> usize {
        self.0.chars().filter(|c| c.is_lowercase()).count()
    }

    pub fn count_digits(&self) -> usize {
        self.0.chars().filter(|c| c.is_ascii_digit()).count()
    }

    pub fn count_letters(&self) -> usize {
        self.0.chars().filter(|c| c.is_alphabetic()).count()
    }

    pub fn count_special(&self) -> usize {
        self.0.chars().filter(|c| !c.is_alphanumeric() && !c.is_whitespace()).count()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_count() {
        assert_eq!(Shift::string("hello hello").count("hello"), 2);
        assert_eq!(Shift::string("hello").count("x"), 0);
    }

    #[test]
    fn test_count_words() {
        assert_eq!(Shift::string("hello world foo").count_words(), 3);
        assert_eq!(Shift::string("").count_words(), 0);
    }

    #[test]
    fn test_count_lines() {
        assert_eq!(Shift::string("a\nb\nc").count_lines(), 3);
        assert_eq!(Shift::string("").count_lines(), 0);
    }

    #[test]
    fn test_count_chars() {
        assert_eq!(Shift::string("hello").count_chars(), 5);
        assert_eq!(Shift::string("").count_chars(), 0);
    }

    #[test]
    fn test_count_bytes() {
        assert_eq!(Shift::string("hello").count_bytes(), 5);
    }

    #[test]
    fn test_len() {
        assert_eq!(Shift::string("hello").len(), 5);
        assert!(Shift::string("").is_empty());
        assert!(!Shift::string("x").is_empty());
    }

    #[test]
    fn test_count_vowels() {
        assert_eq!(Shift::string("hello").count_vowels(), 2);
        assert_eq!(Shift::string("xyz").count_vowels(), 0);
    }

    #[test]
    fn test_count_consonants() {
        assert_eq!(Shift::string("hello").count_consonants(), 3);
    }

    #[test]
    fn test_count_sentences() {
        assert_eq!(Shift::string("Hello. World!").count_sentences(), 2);
    }

    #[test]
    fn test_count_paragraphs() {
        assert_eq!(Shift::string("a\n\nb\n\nc").count_paragraphs(), 3);
    }

    #[test]
    fn test_count_tabs() {
        assert_eq!(Shift::string("a\tb\tc").count_tabs(), 2);
    }

    #[test]
    fn test_count_spaces() {
        assert_eq!(Shift::string("a b c").count_spaces(), 2);
    }

    #[test]
    fn test_count_newlines() {
        assert_eq!(Shift::string("a\nb\nc\n").count_newlines(), 3);
    }

    #[test]
    fn test_count_uppercase() {
        assert_eq!(Shift::string("Hello World").count_uppercase(), 2);
    }

    #[test]
    fn test_count_lowercase() {
        assert_eq!(Shift::string("Hello World").count_lowercase(), 8);
    }

    #[test]
    fn test_count_digits() {
        assert_eq!(Shift::string("abc123def456").count_digits(), 6);
    }

    #[test]
    fn test_count_letters() {
        assert_eq!(Shift::string("abc123").count_letters(), 3);
    }

    #[test]
    fn test_count_special() {
        assert_eq!(Shift::string("hello!@#").count_special(), 3);
    }
}
