use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn replace(self, from: &str, to: &str) -> ShiftString<'static> {
        self.rebuild(self.0.replace(from, to))
    }

    pub fn replace_nth(self, from: &str, to: &str, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut count = 0;
        let mut result = String::new();
        let mut last_end = 0;

        for (start, part) in s.match_indices(from) {
            count += 1;
            result.push_str(&s[last_end..start]);
            if count == n {
                result.push_str(to);
            } else {
                result.push_str(part);
            }
            last_end = start + part.len();
        }
        result.push_str(&s[last_end..]);
        ShiftString(Cow::Owned(result))
    }

    pub fn replace_from_end(self, from: &str, to: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.rfind(from) {
            let mut result = s[..pos].to_string();
            result.push_str(to);
            result.push_str(&s[pos + from.len()..]);
            ShiftString(Cow::Owned(result))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn replace_from_start(self, from: &str, to: &str) -> ShiftString<'static> {
        self.rebuild(self.0.replacen(from, to, 1))
    }

    pub fn replace_group(self, index: usize, replacement: &str) -> ShiftString<'static> {
        let words: Vec<&str> = self.0.split_whitespace().collect();
        if index < words.len() {
            let mut result = String::new();
            for (i, w) in words.iter().enumerate() {
                if i > 0 { result.push(' '); }
                if i == index {
                    result.push_str(replacement);
                } else {
                    result.push_str(w);
                }
            }
            ShiftString(Cow::Owned(result))
        } else {
            ShiftString(Cow::Owned(self.0.into_owned()))
        }
    }

    pub fn replace_group_range(self, start: usize, end: usize, replacement: &str) -> ShiftString<'static> {
        let words: Vec<&str> = self.0.split_whitespace().collect();
        let end = end.min(words.len());
        if start < end && start < words.len() {
            let mut result = String::new();
            for (i, w) in words.iter().enumerate() {
                if i >= start && i < end {
                    if i == start {
                        if !result.is_empty() { result.push(' '); }
                        result.push_str(replacement);
                    }
                } else {
                    if !result.is_empty() { result.push(' '); }
                    result.push_str(w);
                }
            }
            ShiftString(Cow::Owned(result))
        } else {
            ShiftString(Cow::Owned(self.0.into_owned()))
        }
    }

    pub fn replace_between(self, left: &str, right: &str, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(start) = s.find(left) {
            let content_start = start + left.len();
            if let Some(end) = s[content_start..].find(right) {
                let mut result = s[..content_start].to_string();
                result.push_str(replacement);
                result.push_str(&s[content_start + end..]);
                return ShiftString(Cow::Owned(result));
            }
        }
        ShiftString(Cow::Owned(s))
    }

    pub fn replace_between_all(self, left: &str, right: &str, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::new();
        let mut pos = 0;
        let mut in_match = false;

        while pos < s.len() {
            if !in_match {
                if let Some(start) = s[pos..].find(left) {
                    result.push_str(&s[pos..pos + start]);
                    result.push_str(&s[pos + start..pos + start + left.len()]);
                    result.push_str(replacement);
                    if let Some(end) = s[pos + start + left.len()..].find(right) {
                        pos = pos + start + left.len() + end + right.len();
                        in_match = false;
                        continue;
                    }
                    pos += start + left.len();
                } else {
                    result.push_str(&s[pos..]);
                    break;
                }
            } else {
                if let Some(end) = s[pos..].find(right) {
                    pos += end + right.len();
                    in_match = false;
                } else {
                    result.push_str(&s[pos..]);
                    break;
                }
            }
        }
        ShiftString(Cow::Owned(result))
    }

    #[cfg(feature = "regex")]
    pub fn replace_pattern(self, pattern: &str, replacement: &str) -> ShiftString<'static> {
        let re = regex::Regex::new(pattern).unwrap();
        self.rebuild(re.replace(&self.0, replacement).into_owned())
    }

    pub fn replace_all_before(self, pattern: &str, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.find(pattern) {
            ShiftString(Cow::Owned(format!("{}{}", replacement, &s[pos..])))
        } else {
            ShiftString(Cow::Owned(format!("{}{}", replacement, s)))
        }
    }

    pub fn replace_all_after(self, pattern: &str, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(pos) = s.find(pattern) {
            let end = pos + pattern.len();
            ShiftString(Cow::Owned(format!("{}{}", &s[..end], replacement)))
        } else {
            ShiftString(Cow::Owned(format!("{}{}", s, replacement)))
        }
    }

    pub fn replace_whitespace(self, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_whitespace() {
                result.push_str(replacement);
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn expand_tabs(self, n_spaces: usize) -> ShiftString<'static> {
        let spaces = " ".repeat(n_spaces);
        self.rebuild(self.0.replace('\t', &spaces))
    }

    pub fn replace_newlines(self, replacement: &str) -> ShiftString<'static> {
        self.rebuild(self.0.replace('\n', replacement))
    }

    pub fn remove_pattern(self, pattern: &str) -> ShiftString<'static> {
        self.rebuild(self.0.replace(pattern, ""))
    }

    pub fn replace_range(self, start: usize, end: usize, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        let len = chars.len();
        if start >= len { return ShiftString(Cow::Owned(s)); }
        let end = end.min(len);
        let mut result: String = chars[..start].iter().collect();
        result.push_str(replacement);
        result.extend(chars[end..].iter());
        ShiftString(Cow::Owned(result))
    }

    pub fn replace_char_at(self, index: usize, c: char) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if index >= chars.len() { return ShiftString(Cow::Owned(s)); }
        let mut result: String = chars[..index].iter().collect();
        result.push(c);
        result.extend(chars[index + 1..].iter());
        ShiftString(Cow::Owned(result))
    }

    pub fn replace_digits(self, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_ascii_digit() {
                result.push_str(replacement);
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn replace_letters(self, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_alphabetic() {
                result.push_str(replacement);
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    #[cfg(feature = "regex")]
    pub fn replace_all_pattern(self, pattern: &str, replacement: &str) -> ShiftString<'static> {
        let re = regex::Regex::new(pattern).unwrap();
        self.rebuild(re.replace_all(&self.0, replacement).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_replace() {
        assert_eq!(Shift::string("hello world hello").replace("hello", "hi").build(), "hi world hi");
    }

    #[test]
    fn test_replace_nth() {
        assert_eq!(Shift::string("a a a").replace_nth("a", "b", 2).build(), "a b a");
    }

    #[test]
    fn test_replace_nth_first() {
        assert_eq!(Shift::string("a a a").replace_nth("a", "b", 1).build(), "b a a");
    }

    #[test]
    fn test_replace_nth_out_of_range() {
        assert_eq!(Shift::string("a a").replace_nth("a", "b", 5).build(), "a a");
    }

    #[test]
    fn test_replace_from_end() {
        assert_eq!(Shift::string("hello nama hello").replace_from_end("hello", "anjay").build(), "hello nama anjay");
    }

    #[test]
    fn test_replace_from_start() {
        assert_eq!(Shift::string("hello nama hello").replace_from_start("hello", "hai").build(), "hai nama hello");
    }

    #[test]
    fn test_replace_group() {
        assert_eq!(Shift::string("hello nama hello").replace_group(0, "hai").build(), "hai nama hello");
    }

    #[test]
    fn test_replace_group_last() {
        assert_eq!(Shift::string("hello nama hello").replace_group(2, "hai").build(), "hello nama hai");
    }

    #[test]
    fn test_replace_group_out_of_range() {
        assert_eq!(Shift::string("hello nama").replace_group(5, "x").build(), "hello nama");
    }

    #[test]
    fn test_replace_group_range() {
        assert_eq!(Shift::string("a b c d").replace_group_range(1, 3, "X").build(), "a X d");
    }

    #[test]
    fn test_replace_between() {
        assert_eq!(Shift::string("hello [old] world").replace_between("[", "]", "new").build(), "hello [new] world");
    }

    #[test]
    fn test_replace_between_no_match() {
        assert_eq!(Shift::string("hello world").replace_between("[", "]", "new").build(), "hello world");
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_replace_pattern() {
        assert_eq!(Shift::string("hello 123 world").replace_pattern(r"\d+", "NUM").build(), "hello NUM world");
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_replace_all_pattern() {
        assert_eq!(Shift::string("a1 b2 c3").replace_all_pattern(r"\d", "X").build(), "aX bX cX");
    }

    #[test]
    fn test_replace_all_before() {
        assert_eq!(Shift::string("hello world").replace_all_before("world", "hi ").build(), "hi world");
    }

    #[test]
    fn test_replace_all_before_no_match() {
        assert_eq!(Shift::string("hello").replace_all_before("x", "prefix").build(), "prefixhello");
    }

    #[test]
    fn test_replace_all_after() {
        assert_eq!(Shift::string("hello world").replace_all_after("hello", "!!!").build(), "hello!!!");
    }

    #[test]
    fn test_replace_all_after_no_match() {
        assert_eq!(Shift::string("hello").replace_all_after("x", "suffix").build(), "hellosuffix");
    }

    #[test]
    fn test_replace_whitespace() {
        assert_eq!(Shift::string("a b c").replace_whitespace("_").build(), "a_b_c");
    }

    #[test]
    fn test_expand_tabs() {
        assert_eq!(Shift::string("a\tb").expand_tabs(4).build(), "a    b");
    }

    #[test]
    fn test_replace_newlines() {
        assert_eq!(Shift::string("a\nb\nc").replace_newlines(", ").build(), "a, b, c");
    }

    #[test]
    fn test_remove_pattern() {
        assert_eq!(Shift::string("hello world hello").remove_pattern("hello").build(), " world ");
    }

    #[test]
    fn test_replace_range() {
        assert_eq!(Shift::string("hello").replace_range(1, 4, "XY").build(), "hXYo");
    }

    #[test]
    fn test_replace_range_out_of_bounds() {
        assert_eq!(Shift::string("hi").replace_range(5, 10, "x").build(), "hi");
    }

    #[test]
    fn test_replace_char_at() {
        assert_eq!(Shift::string("hello").replace_char_at(1, 'a').build(), "hallo");
    }

    #[test]
    fn test_replace_char_at_out_of_bounds() {
        assert_eq!(Shift::string("hi").replace_char_at(5, 'x').build(), "hi");
    }

    #[test]
    fn test_replace_digits() {
        assert_eq!(Shift::string("abc123def").replace_digits("#").build(), "abc###def");
    }

    #[test]
    fn test_replace_letters() {
        assert_eq!(Shift::string("abc123").replace_letters("X").build(), "XXX123");
    }
}
