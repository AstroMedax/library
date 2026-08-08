use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn comma_separated(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let (int_part, dec_part) = if let Some(dot) = s.find('.') {
            (s[..dot].to_string(), Some(s[dot..].to_string()))
        } else {
            (s, None)
        };
        let mut result = String::new();
        let chars: Vec<char> = int_part.chars().collect();
        let len = chars.len();
        for (i, c) in chars.iter().enumerate() {
            if i > 0 && (len - i).is_multiple_of(3) {
                result.push(',');
            }
            result.push(*c);
        }
        if let Some(dec) = dec_part {
            result.push_str(&dec);
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_currency(self, symbol: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        ShiftString(Cow::Owned(format!("{}{}", symbol, s)))
    }

    pub fn to_percentage(self, decimals: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Ok(num) = s.parse::<f64>() {
            let pct = num * 100.0;
            ShiftString(Cow::Owned(format!("{:.1$}%", pct, decimals)))
        } else {
            ShiftString(Cow::Owned(format!("{}%", s)))
        }
    }

    pub fn pluralize(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.is_empty() { return ShiftString(Cow::Owned(s)); }
        let result = if s.ends_with(|c: char| "sxhz".contains(c)) {
            format!("{}es", s)
        } else if s.ends_with('y') && s.len() > 1
            && !matches!(s.chars().nth(s.len() - 2), Some('a'|'e'|'i'|'o'|'u')) {
            format!("{}ies", &s[..s.len() - 1])
        } else if s.ends_with('f') {
            format!("{}ves", &s[..s.len() - 1])
        } else if s.ends_with("fe") {
            format!("{}ves", &s[..s.len() - 2])
        } else {
            format!("{}s", s)
        };
        ShiftString(Cow::Owned(result))
    }

    pub fn truncate_words(self, n: usize) -> ShiftString<'static> {
        let words: Vec<&str> = self.0.split_whitespace().collect();
        if words.len() <= n {
            return ShiftString(Cow::Owned(self.0.into_owned()));
        }
        let result = words[..n].join(" ");
        ShiftString(Cow::Owned(format!("{}...", result)))
    }

    pub fn wrap_each(self, left: &str, right: &str) -> ShiftString<'static> {
        self.rebuild(self.0.chars()
            .map(|c| format!("{}{}{}", left, c, right))
            .collect::<Vec<_>>()
            .join(""))
    }

    pub fn prepend_each_line(self, prefix: &str) -> ShiftString<'static> {
        self.rebuild(self.0.lines()
            .map(|line| format!("{}{}", prefix, line))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    pub fn append_each_line(self, suffix: &str) -> ShiftString<'static> {
        self.rebuild(self.0.lines()
            .map(|line| format!("{}{}", line, suffix))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    pub fn to_spaced(self) -> ShiftString<'static> {
        let chars: Vec<char> = self.0.chars().collect();
        self.rebuild(chars.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "))
    }

    pub fn to_delimited(self, delimiter: &str) -> ShiftString<'static> {
        let chars: Vec<char> = self.0.chars().collect();
        if chars.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        let mut result = String::new();
        for (i, c) in chars.iter().enumerate() {
            if i > 0 { result.push_str(delimiter); }
            result.push(*c);
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn indent_lines(self, n: usize) -> ShiftString<'static> {
        let prefix = " ".repeat(n);
        self.rebuild(self.0.lines()
            .map(|line| format!("{}{}", prefix, line))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    pub fn add_line_numbers(self, start: usize) -> ShiftString<'static> {
        self.rebuild(self.0.lines()
            .enumerate()
            .map(|(i, line)| format!("{:>4}. {}", start + i, line))
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_comma_separated() {
        assert_eq!(Shift::string("1000").comma_separated().build(), "1,000");
    }

    #[test]
    fn test_comma_separated_large() {
        assert_eq!(Shift::string("1000000").comma_separated().build(), "1,000,000");
    }

    #[test]
    fn test_comma_separated_with_decimals() {
        assert_eq!(Shift::string("1234.56").comma_separated().build(), "1,234.56");
    }

    #[test]
    fn test_to_currency() {
        assert_eq!(Shift::string("5000").to_currency("$").build(), "$5000");
    }

    #[test]
    fn test_to_percentage() {
        let result = Shift::string("0.5").to_percentage(1).build();
        assert_eq!(result, "50.0%");
    }

    #[test]
    fn test_pluralize() {
        assert_eq!(Shift::string("cat").pluralize().build(), "cats");
        assert_eq!(Shift::string("box").pluralize().build(), "boxes");
        assert_eq!(Shift::string("city").pluralize().build(), "cities");
        assert_eq!(Shift::string("wolf").pluralize().build(), "wolves");
    }

    #[test]
    fn test_pluralize_empty() {
        assert_eq!(Shift::string("").pluralize().build(), "");
    }

    #[test]
    fn test_truncate_words() {
        assert_eq!(Shift::string("a b c d e").truncate_words(3).build(), "a b c...");
    }

    #[test]
    fn test_truncate_words_short() {
        assert_eq!(Shift::string("a b").truncate_words(5).build(), "a b");
    }

    #[test]
    fn test_wrap_each() {
        assert_eq!(Shift::string("ab").wrap_each("(", ")").build(), "(a)(b)");
    }

    #[test]
    fn test_prepend_each_line() {
        assert_eq!(Shift::string("a\nb").prepend_each_line("-").build(), "-a\n-b");
    }

    #[test]
    fn test_append_each_line() {
        assert_eq!(Shift::string("a\nb").append_each_line("!").build(), "a!\nb!");
    }

    #[test]
    fn test_to_spaced() {
        assert_eq!(Shift::string("abc").to_spaced().build(), "a b c");
    }

    #[test]
    fn test_to_spaced_empty() {
        assert_eq!(Shift::string("").to_spaced().build(), "");
    }

    #[test]
    fn test_to_delimited() {
        assert_eq!(Shift::string("abc").to_delimited(",").build(), "a,b,c");
    }

    #[test]
    fn test_to_delimited_empty() {
        assert_eq!(Shift::string("").to_delimited(",").build(), "");
    }

    #[test]
    fn test_indent_lines() {
        assert_eq!(Shift::string("a\nb").indent_lines(2).build(), "  a\n  b");
    }

    #[test]
    fn test_add_line_numbers() {
        let result = Shift::string("a\nb\nc").add_line_numbers(1).build();
        assert!(result.contains("   1. a"));
        assert!(result.contains("   2. b"));
        assert!(result.contains("   3. c"));
    }
}
