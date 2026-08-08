use std::ops::Range;

use crate::ShiftString;

impl<'a> ShiftString<'a> {
    pub fn index_of(&self, pattern: &str) -> Option<usize> {
        self.0.find(pattern)
    }

    pub fn last_index_of(&self, pattern: &str) -> Option<usize> {
        self.0.rfind(pattern)
    }

    pub fn nth_index_of(&self, pattern: &str, n: usize) -> Option<usize> {
        self.0.match_indices(pattern).nth(n - 1).map(|(i, _)| i)
    }

    pub fn word_index(&self, word: &str) -> Option<usize> {
        self.0.split_whitespace().position(|w| w == word)
    }

    pub fn contains(&self, pattern: &str) -> bool {
        self.0.contains(pattern)
    }

    pub fn starts_with(&self, pattern: &str) -> bool {
        self.0.starts_with(pattern)
    }

    pub fn ends_with(&self, pattern: &str) -> bool {
        self.0.ends_with(pattern)
    }

    pub fn positions_of(&self, pattern: &str) -> Vec<usize> {
        self.0.match_indices(pattern).map(|(i, _)| i).collect()
    }

    pub fn ranges_of(&self, pattern: &str) -> Vec<Range<usize>> {
        self.0.match_indices(pattern).map(|(i, m)| i..i + m.len()).collect()
    }

    pub fn match_indices(&self, pattern: &str) -> Vec<(usize, &str)> {
        self.0.match_indices(pattern).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_index_of() {
        assert_eq!(Shift::string("hello world").index_of("world"), Some(6));
    }

    #[test]
    fn test_index_of_not_found() {
        assert_eq!(Shift::string("hello").index_of("x"), None);
    }

    #[test]
    fn test_last_index_of() {
        assert_eq!(Shift::string("hello hello").last_index_of("hello"), Some(6));
    }

    #[test]
    fn test_nth_index_of() {
        assert_eq!(Shift::string("a a a").nth_index_of("a", 2), Some(2));
    }

    #[test]
    fn test_nth_index_of_first() {
        assert_eq!(Shift::string("a a a").nth_index_of("a", 1), Some(0));
    }

    #[test]
    fn test_word_index() {
        assert_eq!(Shift::string("hello nama hello").word_index("nama"), Some(1));
    }

    #[test]
    fn test_word_index_first() {
        assert_eq!(Shift::string("hello hello").word_index("hello"), Some(0));
    }

    #[test]
    fn test_contains() {
        assert!(Shift::string("hello world").contains("world"));
        assert!(!Shift::string("hello").contains("x"));
    }

    #[test]
    fn test_starts_with() {
        assert!(Shift::string("hello world").starts_with("hello"));
        assert!(!Shift::string("hello").starts_with("world"));
    }

    #[test]
    fn test_ends_with() {
        assert!(Shift::string("hello world").ends_with("world"));
    }

    #[test]
    fn test_positions_of() {
        assert_eq!(Shift::string("a a a").positions_of("a"), vec![0, 2, 4]);
    }

    #[test]
    fn test_ranges_of() {
        let ranges = Shift::string("a a a").ranges_of("a");
        assert_eq!(ranges, vec![0..1, 2..3, 4..5]);
    }

    #[test]
    fn test_match_indices() {
        let s = Shift::string("aba");
        let result = s.match_indices("a");
        assert_eq!(result, vec![(0, "a"), (2, "a")]);
    }
}
