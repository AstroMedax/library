use crate::ShiftString;
use std::borrow::Cow;
use std::fmt::Write;

impl<'a> ShiftString<'a> {
    pub fn url_encode(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len() * 3);
        for byte in s.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    result.push(byte as char);
                }
                b' ' => result.push_str("%20"),
                _ => write!(&mut result, "%{:02X}", byte).unwrap(),
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn url_decode(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut bytes = s.bytes();

        while let Some(b) = bytes.next() {
            if b == b'%' {
                let hi = bytes.next().and_then(hex_val);
                let lo = bytes.next().and_then(hex_val);
                match (hi, lo) {
                    (Some(h), Some(l)) => result.push((h << 4 | l) as char),
                    _ => result.push('%'),
                }
            } else if b == b'+' {
                result.push(' ');
            } else {
                result.push(b as char);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn html_escape(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '&' => result.push_str("&amp;"),
                '<' => result.push_str("&lt;"),
                '>' => result.push_str("&gt;"),
                '"' => result.push_str("&quot;"),
                '\'' => result.push_str("&#x27;"),
                _ => result.push(ch),
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn html_unescape(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut i = 0;
        let chars: Vec<char> = s.chars().collect();

        while i < chars.len() {
            if chars[i] == '&' {
                let remaining: String = chars[i..].iter().collect();
                if remaining.starts_with("&amp;") { result.push('&'); i += 5; continue; }
                if remaining.starts_with("&lt;") { result.push('<'); i += 4; continue; }
                if remaining.starts_with("&gt;") { result.push('>'); i += 4; continue; }
                if remaining.starts_with("&quot;") { result.push('"'); i += 6; continue; }
                if remaining.starts_with("&#x27;") { result.push('\''); i += 6; continue; }
                if remaining.starts_with("&apos;") { result.push('\''); i += 6; continue; }
                if remaining.starts_with("&#") {
                    let end = chars[i..].iter().position(|&c| c == ';');
                    if let Some(end) = end {
                        let num: String = chars[i + 2..i + end].iter().collect();
                        let base = if num.starts_with('x') || num.starts_with('X') { 16 } else { 10 };
                        let num_str = if base == 16 { num[1..].to_string() } else { num };
                        if let Ok(code) = u32::from_str_radix(&num_str, base)
                            && let Some(c) = char::from_u32(code) {
                            result.push(c);
                            i += end + 1;
                            continue;
                        }
                    }
                }
                result.push('&');
            } else {
                result.push(chars[i]);
            }
            i += 1;
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn escape_debug(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let escaped: String = s.chars().flat_map(|c| c.escape_debug()).collect();
        ShiftString(Cow::Owned(escaped))
    }

    pub fn escape_default(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let escaped: String = s.chars().flat_map(|c| c.escape_default()).collect();
        ShiftString(Cow::Owned(escaped))
    }

    pub fn escape_unicode(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::new();
        for ch in s.chars() {
            if ch.is_ascii() && !ch.is_control() {
                result.push(ch);
            } else {
                write!(&mut result, "\\u{{{:04X}}}", ch as u32).unwrap();
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn escape_json(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len() + 2);
        for ch in s.chars() {
            match ch {
                '"' => result.push_str("\\\""),
                '\\' => result.push_str("\\\\"),
                '\n' => result.push_str("\\n"),
                '\r' => result.push_str("\\r"),
                '\t' => result.push_str("\\t"),
                c if c < ' ' => write!(&mut result, "\\u{:04x}", c as u32).unwrap(),
                c => result.push(c),
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn escape_single_quotes(self) -> ShiftString<'static> {
        self.rebuild(self.0.replace('\'', "\\'"))
    }

    pub fn escape_double_quotes(self) -> ShiftString<'static> {
        self.rebuild(self.0.replace('"', "\\\""))
    }

    pub fn escape_control(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_control() && ch != '\n' && ch != '\r' && ch != '\t' {
                write!(&mut result, "\\x{:02x}", ch as u8).unwrap();
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn escape_all(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len() * 2);
        for ch in s.chars() {
            match ch {
                '\\' => result.push_str("\\\\"),
                '\'' => result.push_str("\\'"),
                '"' => result.push_str("\\\""),
                '\n' => result.push_str("\\n"),
                '\r' => result.push_str("\\r"),
                '\t' => result.push_str("\\t"),
                c if c.is_control() => write!(&mut result, "\\x{:02x}", c as u8).unwrap(),
                c => result.push(c),
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn unescape_all(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('\\') => result.push('\\'),
                    Some('\'') => result.push('\''),
                    Some('"') => result.push('"'),
                    Some('n') => result.push('\n'),
                    Some('r') => result.push('\r'),
                    Some('t') => result.push('\t'),
                    Some('x') => {
                        let hex: String = chars.by_ref().take(2).collect();
                        if let Ok(code) = u8::from_str_radix(&hex, 16) {
                            result.push(code as char);
                        }
                    }
                    Some('u') => {
                        if chars.next() == Some('{') {
                            let hex: String = chars.by_ref().take_while(|&c| c != '}').collect();
                            if let Ok(code) = u32::from_str_radix(&hex, 16)
                                && let Some(c) = char::from_u32(code)
                            { result.push(c); }
                        }
                    }
                    Some(c) => result.push(c),
                    None => result.push('\\'),
                }
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_url_encode() {
        assert_eq!(Shift::string("hello world").url_encode().build(), "hello%20world");
    }

    #[test]
    fn test_url_encode_special() {
        assert_eq!(Shift::string("a/b?c=d").url_encode().build(), "a%2Fb%3Fc%3Dd");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(Shift::string("hello%20world").url_decode().build(), "hello world");
    }

    #[test]
    fn test_url_decode_plus() {
        assert_eq!(Shift::string("hello+world").url_decode().build(), "hello world");
    }

    #[test]
    fn test_html_escape() {
        assert_eq!(Shift::string("<tag>\"it's\"</tag>").html_escape().build(), "&lt;tag&gt;&quot;it&#x27;s&quot;&lt;/tag&gt;");
    }

    #[test]
    fn test_html_unescape() {
        assert_eq!(Shift::string("&lt;tag&gt;").html_unescape().build(), "<tag>");
    }

    #[test]
    fn test_html_unescape_amp() {
        assert_eq!(Shift::string("a &amp; b").html_unescape().build(), "a & b");
    }

    #[test]
    fn test_html_unescape_numeric() {
        assert_eq!(Shift::string("&#65;&#x42;").html_unescape().build(), "AB");
    }

    #[test]
    fn test_escape_debug() {
        assert_eq!(Shift::string("hello\nworld").escape_debug().build(), "hello\\nworld");
    }

    #[test]
    fn test_escape_default() {
        assert_eq!(Shift::string("hello\tworld").escape_default().build(), "hello\\tworld");
    }

    #[test]
    fn test_escape_unicode() {
        assert_eq!(Shift::string("a♥b").escape_unicode().build(), "a\\u{2665}b");
    }

    #[test]
    fn test_url_encode_roundtrip() {
        let s = Shift::string("a b c d!@#$%^&*()").url_encode().url_decode().build();
        assert_eq!(s, "a b c d!@#$%^&*()");
    }

    #[test]
    fn test_escape_json() {
        assert_eq!(Shift::string("hello\n\"world\"").escape_json().build(), "hello\\n\\\"world\\\"");
    }

    #[test]
    fn test_escape_single_quotes() {
        assert_eq!(Shift::string("it's").escape_single_quotes().build(), "it\\'s");
    }

    #[test]
    fn test_escape_double_quotes() {
        assert_eq!(Shift::string("say \"hi\"").escape_double_quotes().build(), "say \\\"hi\\\"");
    }

    #[test]
    fn test_escape_control() {
        let s = Shift::string("a\x00b").escape_control().build();
        assert_eq!(s, "a\\x00b");
    }

    #[test]
    fn test_escape_all() {
        assert_eq!(Shift::string("a'b\"c\nd").escape_all().build(), "a\\'b\\\"c\\nd");
    }

    #[test]
    fn test_unescape_all() {
        assert_eq!(Shift::string("a\\'b\\\"c\\nd").unescape_all().build(), "a'b\"c\nd");
    }

    #[test]
    fn test_unescape_hex() {
        assert_eq!(Shift::string("\\x41").unescape_all().build(), "A");
    }

    #[test]
    fn test_unescape_unicode() {
        assert_eq!(Shift::string("\\u{2665}").unescape_all().build(), "♥");
    }
}
