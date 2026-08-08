use crate::ShiftString;

fn match_glob(s: &str, pattern: &str) -> bool {
    let s: Vec<char> = s.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    match_glob_recursive(&s, &p, 0, 0)
}

fn match_glob_recursive(s: &[char], p: &[char], si: usize, pi: usize) -> bool {
    if pi == p.len() {
        return si == s.len();
    }
    if p[pi] == '*' {
        for i in si..=s.len() {
            if match_glob_recursive(s, p, i, pi + 1) {
                return true;
            }
        }
        false
    } else if p[pi] == '?' {
        si < s.len() && match_glob_recursive(s, p, si + 1, pi + 1)
    } else {
        si < s.len() && s[si] == p[pi] && match_glob_recursive(s, p, si + 1, pi + 1)
    }
}

impl<'a> ShiftString<'a> {
    pub fn matches_any(&self, patterns: &[&str]) -> bool {
        patterns.iter().any(|p| self.0.contains(p))
    }

    pub fn matches_all(&self, patterns: &[&str]) -> bool {
        patterns.iter().all(|p| self.0.contains(p))
    }

    pub fn match_word(&self, word: &str) -> bool {
        self.0.split_whitespace().any(|w| w == word)
    }

    pub fn match_any_word(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.match_word(w))
    }

    pub fn matches_glob(&self, pattern: &str) -> bool {
        match_glob(&self.0, pattern)
    }

    pub fn matches_wildcard(&self, pattern: &str) -> bool {
        self.matches_glob(pattern)
    }

    pub fn matches_none(&self, patterns: &[&str]) -> bool {
        !patterns.iter().any(|p| self.0.contains(p))
    }

    pub fn matches_exact(&self, pattern: &str) -> bool {
        self.0 == pattern
    }

    pub fn matches_all_words(&self, words: &[&str]) -> bool {
        let s_words: Vec<&str> = self.0.split_whitespace().collect();
        words.iter().all(|w| s_words.contains(w))
    }

    pub fn matches_any_prefix(&self, prefixes: &[&str]) -> bool {
        prefixes.iter().any(|p| self.0.starts_with(p))
    }

    #[cfg(feature = "regex")]
    pub fn matches_pattern(&self, pattern: &str) -> bool {
        if let Ok(re) = regex::Regex::new(pattern) {
            re.is_match(&self.0)
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_matches_any() {
        assert!(Shift::string("hello world").matches_any(&["hello", "x"]));
        assert!(!Shift::string("hello").matches_any(&["x", "y"]));
    }

    #[test]
    fn test_matches_all() {
        assert!(Shift::string("hello world").matches_all(&["hello", "world"]));
        assert!(!Shift::string("hello world").matches_all(&["hello", "x"]));
    }

    #[test]
    fn test_match_word() {
        assert!(Shift::string("hello world").match_word("hello"));
        assert!(!Shift::string("hello world").match_word("hell"));
    }

    #[test]
    fn test_match_any_word() {
        assert!(Shift::string("hello world").match_any_word(&["world", "x"]));
        assert!(!Shift::string("hello").match_any_word(&["x", "y"]));
    }

    #[test]
    fn test_matches_glob() {
        assert!(Shift::string("hello.rs").matches_glob("*.rs"));
        assert!(!Shift::string("hello.txt").matches_glob("*.rs"));
        assert!(Shift::string("abc").matches_glob("a?c"));
        assert!(!Shift::string("abdc").matches_glob("a?c"));
        assert!(Shift::string("anything").matches_glob("*"));
    }

    #[test]
    fn test_matches_wildcard() {
        assert!(Shift::string("test.rs").matches_wildcard("*.rs"));
        assert!(!Shift::string("test.txt").matches_wildcard("*.rs"));
    }

    #[test]
    fn test_matches_glob_multiple_wildcards() {
        assert!(Shift::string("aXbYc").matches_glob("a*c"));
        assert!(Shift::string("abc").matches_glob("a*b*c"));
        assert!(!Shift::string("ab").matches_glob("a*b*c"));
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_matches_pattern() {
        assert!(Shift::string("hello123").matches_pattern(r"^[a-z]+\d+$"));
        assert!(!Shift::string("Hello123").matches_pattern(r"^[a-z]+\d+$"));
    }

    #[test]
    fn test_matches_none() {
        assert!(Shift::string("hello world").matches_none(&["x", "y"]));
        assert!(!Shift::string("hello world").matches_none(&["hello"]));
    }

    #[test]
    fn test_matches_exact() {
        assert!(Shift::string("hello").matches_exact("hello"));
        assert!(!Shift::string("hello world").matches_exact("hello"));
    }

    #[test]
    fn test_matches_all_words() {
        assert!(Shift::string("hello world foo").matches_all_words(&["hello", "world"]));
        assert!(!Shift::string("hello world").matches_all_words(&["hello", "x"]));
    }

    #[test]
    fn test_matches_any_prefix() {
        assert!(Shift::string("hello world").matches_any_prefix(&["he", "x"]));
        assert!(!Shift::string("hello").matches_any_prefix(&["x", "y"]));
    }
}
