use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn reverse(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(s.chars().rev().collect()))
    }

    pub fn repeat(self, n: usize) -> ShiftString<'static> {
        self.rebuild(self.0.repeat(n))
    }

    pub fn insert(mut self, index: usize, s: &str) -> ShiftString<'static> {
        let owned = self.0.to_mut().clone();
        let mut result = owned;
        if index <= result.len() {
            result.insert_str(index, s);
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn remove(self, start: usize, end: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if start < end && end <= s.len() {
            let mut result = s;
            result.drain(start..end);
            ShiftString(Cow::Owned(result))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn truncate(self, max_chars: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.chars().count() <= max_chars {
            return ShiftString(Cow::Owned(s));
        }
        let truncated: String = s.chars().take(max_chars).collect();
        ShiftString(Cow::Owned(truncated))
    }

    pub fn chop(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let char_count = s.chars().count();
        if n >= char_count {
            return ShiftString(Cow::Owned(String::new()));
        }
        let truncated: String = s.chars().take(char_count - n).collect();
        ShiftString(Cow::Owned(truncated))
    }

    pub fn extract(self, start: usize, end: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if start >= chars.len() || start >= end {
            return ShiftString(Cow::Owned(String::new()));
        }
        let end = end.min(chars.len());
        let extracted: String = chars[start..end].iter().collect();
        ShiftString(Cow::Owned(extracted))
    }

    pub fn collapse_spaces(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut prev_space = false;
        for ch in s.chars() {
            if ch.is_whitespace() {
                if !prev_space {
                    result.push(' ');
                    prev_space = true;
                }
            } else {
                result.push(ch);
                prev_space = false;
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn remove_whitespace(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(s.chars().filter(|c| !c.is_whitespace()).collect()))
    }

    pub fn sort_chars(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut chars: Vec<char> = s.chars().collect();
        chars.sort();
        ShiftString(Cow::Owned(chars.into_iter().collect()))
    }

    pub fn unique_chars(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut seen = std::collections::HashSet::new();
        let result: String = s.chars().filter(|c| seen.insert(*c)).collect();
        ShiftString(Cow::Owned(result))
    }

    pub fn ellipsis(self, max_len: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.chars().count() <= max_len || max_len < 3 {
            return ShiftString(Cow::Owned(s));
        }
        let truncated: String = s.chars().take(max_len - 3).collect();
        ShiftString(Cow::Owned(format!("{}...", truncated)))
    }

    pub fn remove_non_alphanumeric(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(s.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect()))
    }

    pub fn remove_non_numeric(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(s.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect()))
    }

    pub fn replace_non_alphanumeric(self, replacement: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_alphanumeric() || ch.is_whitespace() {
                result.push(ch);
            } else {
                result.push_str(replacement);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn shuffle(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut chars: Vec<char> = s.chars().collect();
        for i in (1..chars.len()).rev() {
            let j = (i as u64).wrapping_mul(0x2545F4914F6CDD1Du64) as usize % (i + 1);
            chars.swap(i, j);
        }
        ShiftString(Cow::Owned(chars.into_iter().collect()))
    }

    pub fn take(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let truncated: String = s.chars().take(n).collect();
        ShiftString(Cow::Owned(truncated))
    }

    pub fn take_last(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if n >= chars.len() { return ShiftString(Cow::Owned(s)); }
        let result: String = chars[chars.len() - n..].iter().collect();
        ShiftString(Cow::Owned(result))
    }

    pub fn drop(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let result: String = s.chars().skip(n).collect();
        ShiftString(Cow::Owned(result))
    }

    pub fn drop_last(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if n >= chars.len() { return ShiftString(Cow::Owned(String::new())); }
        let result: String = chars[..chars.len() - n].iter().collect();
        ShiftString(Cow::Owned(result))
    }

    pub fn fill(self, c: char) -> ShiftString<'static> {
        let len = self.0.chars().count();
        let filled: String = std::iter::repeat_n(c, len).collect();
        ShiftString(Cow::Owned(filled))
    }

    pub fn set_char_at(self, index: usize, c: char) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if index >= chars.len() { return ShiftString(Cow::Owned(s)); }
        let mut result: String = chars[..index].iter().collect();
        result.push(c);
        result.extend(chars[index + 1..].iter());
        ShiftString(Cow::Owned(result))
    }

    pub fn splice(self, start: usize, end: usize, replacement: &str) -> ShiftString<'static> {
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
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_reverse() {
        assert_eq!(Shift::string("hello").reverse().build(), "olleh");
    }

    #[test]
    fn test_repeat() {
        assert_eq!(Shift::string("ab").repeat(3).build(), "ababab");
    }

    #[test]
    fn test_insert() {
        assert_eq!(Shift::string("hello").insert(2, "XY").build(), "heXYllo");
    }

    #[test]
    fn test_insert_end() {
        assert_eq!(Shift::string("hi").insert(2, "!").build(), "hi!");
    }

    #[test]
    fn test_remove() {
        assert_eq!(Shift::string("hello").remove(1, 4).build(), "ho");
    }

    #[test]
    fn test_truncate() {
        assert_eq!(Shift::string("hello world").truncate(5).build(), "hello");
    }

    #[test]
    fn test_truncate_shorter() {
        assert_eq!(Shift::string("hi").truncate(5).build(), "hi");
    }

    #[test]
    fn test_chop() {
        assert_eq!(Shift::string("hello").chop(2).build(), "hel");
    }

    #[test]
    fn test_chop_all() {
        assert_eq!(Shift::string("hi").chop(5).build(), "");
    }

    #[test]
    fn test_extract() {
        assert_eq!(Shift::string("hello").extract(1, 4).build(), "ell");
    }

    #[test]
    fn test_extract_out_of_range() {
        assert_eq!(Shift::string("hi").extract(5, 10).build(), "");
    }

    #[test]
    fn test_collapse_spaces() {
        assert_eq!(Shift::string("hello   world  foo").collapse_spaces().build(), "hello world foo");
    }

    #[test]
    fn test_remove_whitespace() {
        assert_eq!(Shift::string("h e l l o").remove_whitespace().build(), "hello");
    }

    #[test]
    fn test_sort_chars() {
        assert_eq!(Shift::string("cba").sort_chars().build(), "abc");
    }

    #[test]
    fn test_unique_chars() {
        assert_eq!(Shift::string("hello").unique_chars().build(), "helo");
    }

    #[test]
    fn test_ellipsis() {
        assert_eq!(Shift::string("hello world").ellipsis(8).build(), "hello...");
    }

    #[test]
    fn test_ellipsis_short() {
        assert_eq!(Shift::string("hi").ellipsis(8).build(), "hi");
    }

    #[test]
    fn test_remove_non_alphanumeric() {
        assert_eq!(Shift::string("hello! world?").remove_non_alphanumeric().build(), "hello world");
    }

    #[test]
    fn test_remove_non_numeric() {
        assert_eq!(Shift::string("abc123def456").remove_non_numeric().build(), "123456");
    }

    #[test]
    fn test_replace_non_alphanumeric() {
        assert_eq!(Shift::string("a!b@c").replace_non_alphanumeric("_").build(), "a_b_c");
    }

    #[test]
    fn test_shuffle() {
        let result = Shift::string("abc").shuffle().build();
        assert_eq!(result.len(), 3);
        let mut chars: Vec<char> = result.chars().collect();
        chars.sort();
        assert_eq!(chars.into_iter().collect::<String>(), "abc");
    }

    #[test]
    fn test_take() {
        assert_eq!(Shift::string("hello world").take(5).build(), "hello");
    }

    #[test]
    fn test_take_last() {
        assert_eq!(Shift::string("hello world").take_last(5).build(), "world");
    }

    #[test]
    fn test_take_last_all() {
        assert_eq!(Shift::string("hi").take_last(5).build(), "hi");
    }

    #[test]
    fn test_drop() {
        assert_eq!(Shift::string("hello").drop(2).build(), "llo");
    }

    #[test]
    fn test_drop_last() {
        assert_eq!(Shift::string("hello").drop_last(2).build(), "hel");
    }

    #[test]
    fn test_drop_last_all() {
        assert_eq!(Shift::string("hi").drop_last(5).build(), "");
    }

    #[test]
    fn test_fill() {
        assert_eq!(Shift::string("hello").fill('*').build(), "*****");
    }

    #[test]
    fn test_set_char_at() {
        assert_eq!(Shift::string("hello").set_char_at(1, 'a').build(), "hallo");
    }

    #[test]
    fn test_set_char_at_out_of_bounds() {
        assert_eq!(Shift::string("hi").set_char_at(5, 'x').build(), "hi");
    }

    #[test]
    fn test_splice() {
        assert_eq!(Shift::string("hello").splice(1, 4, "XY").build(), "hXYo");
    }
}
