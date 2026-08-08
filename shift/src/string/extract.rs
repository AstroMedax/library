use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn before(self, pattern: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.find(pattern) {
            ShiftString(Cow::Owned(s[..pos].to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn after(self, pattern: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.find(pattern) {
            ShiftString(Cow::Owned(s[pos + pattern.len()..].to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn before_last(self, pattern: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.rfind(pattern) {
            ShiftString(Cow::Owned(s[..pos].to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn after_last(self, pattern: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.rfind(pattern) {
            ShiftString(Cow::Owned(s[pos + pattern.len()..].to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn between(self, left: &str, right: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(start) = s.find(left) {
            let start = start + left.len();
            if let Some(end) = s[start..].find(right) {
                return ShiftString(Cow::Owned(s[start..start + end].to_string()));
            }
        }
        ShiftString(Cow::Owned(s))
    }

    pub fn nth_between(self, left: &str, right: &str, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut pos = 0;
        let mut count = 0;
        loop {
            let start = s[pos..].find(left);
            if let Some(l) = start {
                let content_start = pos + l + left.len();
                let end = s[content_start..].find(right);
                if let Some(r) = end {
                    count += 1;
                    if count == n {
                        return ShiftString(Cow::Owned(s[content_start..content_start + r].to_string()));
                    }
                    pos = content_start + r + right.len();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        ShiftString(Cow::Owned(s))
    }

    pub fn partition(self, pattern: &str) -> (String, String, String) {
        let s = self.0.into_owned();
        if let Some(pos) = s.find(pattern) {
            let left = s[..pos].to_string();
            let mid = pattern.to_string();
            let right = s[pos + pattern.len()..].to_string();
            (left, mid, right)
        } else {
            (s, String::new(), String::new())
        }
    }

    pub fn rpartition(self, pattern: &str) -> (String, String, String) {
        let s = self.0.into_owned();
        if let Some(pos) = s.rfind(pattern) {
            let left = s[..pos].to_string();
            let mid = pattern.to_string();
            let right = s[pos + pattern.len()..].to_string();
            (left, mid, right)
        } else {
            (String::new(), String::new(), s)
        }
    }

    pub fn extract_numbers(&self) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        for ch in self.0.chars() {
            if ch.is_ascii_digit() || ch == '.' {
                current.push(ch);
            } else if !current.is_empty() {
                result.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            result.push(current);
        }
        result
    }

    pub fn extract_unique(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        self.0.split_whitespace()
            .filter(|w| seen.insert(w.to_string()))
            .map(|w| w.to_string())
            .collect()
    }

    pub fn extract_emails(&self) -> Vec<String> {
        let mut result = Vec::new();
        for word in self.0.split_whitespace() {
            if word.contains('@') && word.contains('.') {
                let cleaned: String = word.chars()
                    .filter(|&c| c.is_alphanumeric() || c == '@' || c == '.' || c == '-' || c == '_')
                    .collect();
                if !result.contains(&cleaned) { result.push(cleaned); }
            }
        }
        result
    }

    pub fn extract_urls(&self) -> Vec<String> {
        let mut result = Vec::new();
        for word in self.0.split_whitespace() {
            let cleaned: String = word.chars()
                .filter(|&c| c.is_alphanumeric() || ":/?#[]@!$&'()*+,;=-._~%".contains(c))
                .collect();
            if (cleaned.starts_with("http://") || cleaned.starts_with("https://")) && !result.contains(&cleaned) {
                result.push(cleaned);
            }
        }
        result
    }

    pub fn extract_hashtags(&self) -> Vec<String> {
        let mut result = Vec::new();
        for word in self.0.split_whitespace() {
            if word.starts_with('#') && word.len() > 1 {
                let tag: String = word.chars().skip(1).filter(|c| c.is_alphanumeric() || *c == '_').collect();
                if !tag.is_empty() && !result.contains(&tag) { result.push(tag); }
            }
        }
        result
    }

    pub fn extract_mentions(&self) -> Vec<String> {
        let mut result = Vec::new();
        for word in self.0.split_whitespace() {
            if word.starts_with('@') && word.len() > 1 {
                let mention: String = word.chars().skip(1).filter(|c| c.is_alphanumeric() || *c == '_').collect();
                if !mention.is_empty() && !result.contains(&mention) { result.push(mention); }
            }
        }
        result
    }

    pub fn extract_quoted(&self) -> Vec<String> {
        let mut result = Vec::new();
        let chars: Vec<char> = self.0.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '"' || chars[i] == '\'' {
                let quote = chars[i];
                let mut content = String::new();
                i += 1;
                while i < chars.len() && chars[i] != quote {
                    content.push(chars[i]);
                    i += 1;
                }
                if !content.is_empty() { result.push(content); }
            }
            i += 1;
        }
        result
    }

    pub fn grab(&self, index: usize) -> Option<char> {
        self.0.chars().nth(index)
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_before() {
        assert_eq!(Shift::string("hello world").before(" ").build(), "hello");
    }

    #[test]
    fn test_before_not_found() {
        assert_eq!(Shift::string("hello").before("x").build(), "hello");
    }

    #[test]
    fn test_after() {
        assert_eq!(Shift::string("hello world").after(" ").build(), "world");
    }

    #[test]
    fn test_before_last() {
        assert_eq!(Shift::string("a/b/c").before_last("/").build(), "a/b");
    }

    #[test]
    fn test_after_last() {
        assert_eq!(Shift::string("a/b/c").after_last("/").build(), "c");
    }

    #[test]
    fn test_between() {
        assert_eq!(Shift::string("x(hello)y").between("(", ")").build(), "hello");
    }

    #[test]
    fn test_between_not_found() {
        assert_eq!(Shift::string("hello").between("(", ")").build(), "hello");
    }

    #[test]
    fn test_nth_between() {
        assert_eq!(Shift::string("(a)(b)(c)").nth_between("(", ")", 2).build(), "b");
    }

    #[test]
    fn test_partition() {
        let (l, m, r) = Shift::string("hello=world").partition("=");
        assert_eq!(l, "hello");
        assert_eq!(m, "=");
        assert_eq!(r, "world");
    }

    #[test]
    fn test_rpartition() {
        let (l, m, r) = Shift::string("a=b=c").rpartition("=");
        assert_eq!(l, "a=b");
        assert_eq!(m, "=");
        assert_eq!(r, "c");
    }

    #[test]
    fn test_extract_numbers() {
        let result = Shift::string("abc 123 def 45.6 ghi").extract_numbers();
        assert_eq!(result, vec!["123", "45.6"]);
    }

    #[test]
    fn test_extract_numbers_none() {
        let result = Shift::string("hello").extract_numbers();
        assert!(result.is_empty());
    }

    #[test]
    fn test_extract_unique() {
        let result = Shift::string("a b a c b").extract_unique();
        assert_eq!(result, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_extract_emails() {
        let result = Shift::string("contact user@example.com and admin@test.co.id").extract_emails();
        assert_eq!(result, vec!["user@example.com", "admin@test.co.id"]);
    }

    #[test]
    fn test_extract_urls() {
        let result = Shift::string("visit https://example.com and http://test.org").extract_urls();
        assert_eq!(result, vec!["https://example.com", "http://test.org"]);
    }

    #[test]
    fn test_extract_hashtags() {
        let result = Shift::string("#rust #programming lang").extract_hashtags();
        assert_eq!(result, vec!["rust", "programming"]);
    }

    #[test]
    fn test_extract_mentions() {
        let result = Shift::string("hello @user and @admin").extract_mentions();
        assert_eq!(result, vec!["user", "admin"]);
    }

    #[test]
    fn test_extract_quoted() {
        let result = Shift::string("say \"hello\" and 'world'").extract_quoted();
        assert_eq!(result, vec!["hello", "world"]);
    }

    #[test]
    fn test_grab() {
        assert_eq!(Shift::string("hello").grab(1), Some('e'));
        assert_eq!(Shift::string("hello").grab(10), None);
    }
}
