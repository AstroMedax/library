use crate::ShiftString;

impl<'a> ShiftString<'a> {
    pub fn split(&self, separator: &str) -> Vec<String> {
        self.0.split(separator).map(|s| s.to_string()).collect()
    }

    pub fn split_n(&self, separator: &str, n: usize) -> Vec<String> {
        self.0.splitn(n, separator).map(|s| s.to_string()).collect()
    }

    pub fn split_groups(&self) -> Vec<String> {
        self.0.split_whitespace().map(|s| s.to_string()).collect()
    }

    pub fn lines(&self) -> Vec<String> {
        self.0.lines().map(|s| s.to_string()).collect()
    }

    pub fn chars(&self) -> Vec<char> {
        self.0.chars().collect()
    }

    pub fn split_sentences(&self) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        for ch in self.0.chars() {
            current.push(ch);
            if matches!(ch, '.' | '!' | '?') {
                result.push(current.trim().to_string());
                current.clear();
            }
        }
        if !current.trim().is_empty() {
            result.push(current.trim().to_string());
        }
        result
    }

    pub fn split_paragraphs(&self) -> Vec<String> {
        self.0.split("\n\n").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
    }

    pub fn split_camelcase(&self) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = self.0.chars().collect();
        for &ch in &chars {
            if ch.is_uppercase() && !current.is_empty() {
                result.push(current.clone());
                current.clear();
            }
            current.push(ch);
        }
        if !current.is_empty() { result.push(current); }
        result
    }

    pub fn split_inclusive(&self, separator: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        let s = &self.0[..];
        let mut pos = 0;
        while let Some(n) = s[pos..].find(separator) {
            current.push_str(&s[pos..pos + n]);
            current.push_str(separator);
            result.push(current.clone());
            current.clear();
            pos += n + separator.len();
        }
        if pos < s.len() {
            result.push(s[pos..].to_string());
        }
        result
    }

    pub fn rsplit(&self, separator: &str) -> Vec<String> {
        self.0.rsplit(separator).map(|s| s.to_string()).collect()
    }

    pub fn rsplit_n(&self, separator: &str, n: usize) -> Vec<String> {
        self.0.rsplitn(n, separator).map(|s| s.to_string()).collect()
    }

    pub fn split_once(&self, separator: &str) -> Option<(String, String)> {
        let s = &self.0[..];
        let pos = s.find(separator)?;
        Some((s[..pos].to_string(), s[pos + separator.len()..].to_string()))
    }

    pub fn rsplit_once(&self, separator: &str) -> Option<(String, String)> {
        let s = &self.0[..];
        let pos = s.rfind(separator)?;
        Some((s[..pos].to_string(), s[pos + separator.len()..].to_string()))
    }

    pub fn split_words(&self) -> Vec<String> {
        self.0.split_whitespace().map(|s| s.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_split() {
        assert_eq!(Shift::string("a,b,c").split(","), vec!["a", "b", "c"]);
    }

    #[test]
    fn test_split_n() {
        assert_eq!(Shift::string("a,b,c").split_n(",", 2), vec!["a", "b,c"]);
    }

    #[test]
    fn test_split_groups() {
        assert_eq!(Shift::string("hello nama hello").split_groups(), vec!["hello", "nama", "hello"]);
    }

    #[test]
    fn test_lines() {
        assert_eq!(Shift::string("a\nb\nc").lines(), vec!["a", "b", "c"]);
    }

    #[test]
    fn test_chars() {
        assert_eq!(Shift::string("abc").chars(), vec!['a', 'b', 'c']);
    }

    #[test]
    fn test_split_sentences() {
        let result = Shift::string("Hello. World! Test?").split_sentences();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_split_paragraphs() {
        let result = Shift::string("a\n\nb\n\nc").split_paragraphs();
        assert_eq!(result, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_split_camelcase() {
        assert_eq!(Shift::string("camelCase").split_camelcase(), vec!["camel", "Case"]);
    }

    #[test]
    fn test_split_inclusive() {
        assert_eq!(Shift::string("a,b,c").split_inclusive(","), vec!["a,", "b,", "c"]);
    }

    #[test]
    fn test_rsplit() {
        assert_eq!(Shift::string("a,b,c").rsplit(","), vec!["c", "b", "a"]);
    }

    #[test]
    fn test_rsplit_n() {
        assert_eq!(Shift::string("a,b,c").rsplit_n(",", 2), vec!["c", "a,b"]);
    }

    #[test]
    fn test_split_once() {
        let (l, r) = Shift::string("a=b=c").split_once("=").unwrap();
        assert_eq!(l, "a");
        assert_eq!(r, "b=c");
    }

    #[test]
    fn test_split_once_no_match() {
        assert!(Shift::string("abc").split_once("=").is_none());
    }

    #[test]
    fn test_rsplit_once() {
        let (l, r) = Shift::string("a=b=c").rsplit_once("=").unwrap();
        assert_eq!(l, "a=b");
        assert_eq!(r, "c");
    }

    #[test]
    fn test_split_words() {
        assert_eq!(Shift::string("hello world foo").split_words(), vec!["hello", "world", "foo"]);
    }
}
