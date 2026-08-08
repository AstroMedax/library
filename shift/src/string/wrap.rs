use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn word_wrap(self, width: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if width == 0 || s.is_empty() {
            return ShiftString(Cow::Owned(s));
        }
        let mut result = String::with_capacity(s.len() + s.len() / width);
        let mut line_len = 0;
        let mut word = String::new();

        for ch in s.chars() {
            if ch.is_whitespace() && ch != '\n' {
                if !word.is_empty() {
                    if line_len + word.len() + (if line_len > 0 { 1 } else { 0 }) > width {
                        result.push('\n');
                        line_len = 0;
                    } else if line_len > 0 {
                        result.push(' ');
                        line_len += 1;
                    }
                    result.push_str(&word);
                    line_len += word.len();
                    word.clear();
                }
            } else if ch == '\n' {
                if !word.is_empty() {
                    if line_len + word.len() + (if line_len > 0 { 1 } else { 0 }) > width {
                        result.push('\n');
                    } else if line_len > 0 {
                        result.push(' ');
                    }
                    result.push_str(&word);
                    word.clear();
                }
                result.push('\n');
                line_len = 0;
            } else {
                // Single character that could be part of a word — but we need
                // to handle overlong "words" by breaking them
                word.push(ch);
                // Check if this single "word" (character) exceeds width
                if word.len() == 1 && line_len + 1 > width {
                    result.push('\n');
                    line_len = 0;
                }
            }
        }
        if !word.is_empty() {
            if line_len + word.len() + (if line_len > 0 { 1 } else { 0 }) > width {
                result.push('\n');
            } else if line_len > 0 {
                result.push(' ');
            }
            result.push_str(&word);
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn indent(self, n: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if n == 0 || s.is_empty() {
            return ShiftString(Cow::Owned(s));
        }
        let prefix = " ".repeat(n);
        let result = s.lines()
            .map(|line| format!("{}{}", prefix, line))
            .collect::<Vec<_>>()
            .join("\n");
        ShiftString(Cow::Owned(result))
    }

    pub fn dedent(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let indent = s.lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        if indent == 0 {
            return ShiftString(Cow::Owned(s));
        }
        let result = s.lines()
            .map(|line| {
                if line.len() >= indent {
                    line[indent..].to_string()
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        ShiftString(Cow::Owned(result))
    }

    pub fn align_left(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.len() >= width { return ShiftString(Cow::Owned(s)); }
        let mut result = s;
        while result.len() + pad.len() <= width {
            result.push_str(pad);
        }
        if result.len() < width {
            result.push_str(&pad[..width - result.len()]);
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn align_right(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.len() >= width { return ShiftString(Cow::Owned(s)); }
        let mut result = String::new();
        let pad_len = width - s.len();
        while result.len() + pad.len() <= pad_len {
            result.push_str(pad);
        }
        if result.len() < pad_len {
            result.push_str(&pad[..pad_len - result.len()]);
        }
        result.push_str(&s);
        ShiftString(Cow::Owned(result))
    }

    pub fn align_center(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.len() >= width { return ShiftString(Cow::Owned(s)); }
        let pad_len = width - s.len();
        let left = pad_len / 2;
        let _right = pad_len - left;
        let mut result = String::new();
        while result.len() + pad.len() <= left {
            result.push_str(pad);
        }
        if result.len() < left {
            result.push_str(&pad[..left - result.len()]);
        }
        result.push_str(&s);
        while result.len() + pad.len() <= width {
            result.push_str(pad);
        }
        if result.len() < width {
            result.push_str(&pad[..width - result.len()]);
        }
        ShiftString(Cow::Owned(result))
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_word_wrap() {
        let result = Shift::string("hello world foo bar").word_wrap(10).build();
        assert!(result.contains('\n'));
    }

    #[test]
    fn test_word_wrap_short() {
        assert_eq!(Shift::string("hello").word_wrap(10).build(), "hello");
    }

    #[test]
    fn test_indent() {
        assert_eq!(Shift::string("hello\nworld").indent(2).build(), "  hello\n  world");
    }

    #[test]
    fn test_dedent() {
        assert_eq!(Shift::string("  hello\n  world").dedent().build(), "hello\nworld");
    }

    #[test]
    fn test_align_left() {
        assert_eq!(Shift::string("hi").align_left(5, ".").build(), "hi...");
    }

    #[test]
    fn test_align_right() {
        assert_eq!(Shift::string("hi").align_right(5, ".").build(), "...hi");
    }

    #[test]
    fn test_align_center() {
        let r = Shift::string("hi").align_center(5, ".").build();
        assert_eq!(r.len(), 5);
        assert!(r == ".hi.." || r == "..hi.");
    }
}
