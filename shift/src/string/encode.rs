use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn to_hex(self) -> ShiftString<'static> {
        let bytes = self.0.as_bytes();
        let hex: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();
        ShiftString(Cow::Owned(hex))
    }

    pub fn from_hex(self) -> ShiftString<'static> {
        let s: String = self.0.chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect();
        let bytes: Vec<u8> = (0..s.len()).step_by(2)
            .filter_map(|i| {
                u8::from_str_radix(&s[i..(i + 2).min(s.len())], 16).ok()
            })
            .collect();
        ShiftString(Cow::Owned(String::from_utf8_lossy(&bytes).into_owned()))
    }

    pub fn rot13(self) -> ShiftString<'static> {
        self.rebuild(self.0.chars().map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
                let offset = (c as u8 - base + 13) % 26;
                (base + offset) as char
            } else {
                c
            }
        }).collect())
    }

    pub fn rot47(self) -> ShiftString<'static> {
        self.rebuild(self.0.chars().map(|c| {
            let code = c as u8;
            if (33..=126).contains(&code) {
                let rotated = 33 + (code - 33 + 47) % 94;
                rotated as char
            } else {
                c
            }
        }).collect())
    }

    pub fn to_binary(self) -> ShiftString<'static> {
        self.rebuild(self.0.as_bytes().iter()
            .map(|b| format!("{:08b}", b))
            .collect::<Vec<_>>()
            .join(" "))
    }

    pub fn from_binary(self) -> ShiftString<'static> {
        let bytes: Vec<u8> = self.0.split_whitespace()
            .filter_map(|s| u8::from_str_radix(s, 2).ok())
            .collect();
        ShiftString(Cow::Owned(String::from_utf8_lossy(&bytes).into_owned()))
    }

    pub fn to_morse(self) -> ShiftString<'static> {
        fn char_to_morse(c: char) -> &'static str {
            match c.to_ascii_lowercase() {
                'a' => ".-", 'b' => "-...", 'c' => "-.-.", 'd' => "-..",
                'e' => ".", 'f' => "..-.", 'g' => "--.", 'h' => "....",
                'i' => "..", 'j' => ".---", 'k' => "-.-", 'l' => ".-..",
                'm' => "--", 'n' => "-.", 'o' => "---", 'p' => ".--.",
                'q' => "--.-", 'r' => ".-.", 's' => "...", 't' => "-",
                'u' => "..-", 'v' => "...-", 'w' => ".--", 'x' => "-..-",
                'y' => "-.--", 'z' => "--..",
                '0' => "-----", '1' => ".----", '2' => "..---",
                '3' => "...--", '4' => "....-", '5' => ".....",
                '6' => "-....", '7' => "--...", '8' => "---..", '9' => "----.",
                _ => " ",
            }
        }
        self.rebuild(self.0.chars()
            .map(char_to_morse)
            .collect::<Vec<_>>()
            .join(" "))
    }

    pub fn from_morse(self) -> ShiftString<'static> {
        let mut result = String::new();
        for word in self.0.split("  ") {
            for code in word.split_whitespace() {
                result.push(match code {
                    ".-" => 'a', "-..." => 'b', "-.-." => 'c', "-.." => 'd',
                    "." => 'e', "..-." => 'f', "--." => 'g', "...." => 'h',
                    ".." => 'i', ".---" => 'j', "-.-" => 'k', ".-.." => 'l',
                    "--" => 'm', "-." => 'n', "---" => 'o', ".--." => 'p',
                    "--.-" => 'q', ".-." => 'r', "..." => 's', "-" => 't',
                    "..-" => 'u', "...-" => 'v', ".--" => 'w', "-..-" => 'x',
                    "-.--" => 'y', "--.." => 'z',
                    "-----" => '0', ".----" => '1', "..---" => '2',
                    "...--" => '3', "....-" => '4', "....." => '5',
                    "-...." => '6', "--..." => '7', "---.." => '8', "----." => '9',
                    _ => '?',
                });
            }
            result.push(' ');
        }
        self.rebuild(result.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_to_hex() {
        assert_eq!(Shift::string("hello").to_hex().build(), "68656c6c6f");
    }

    #[test]
    fn test_from_hex() {
        assert_eq!(Shift::string("68656c6c6f").from_hex().build(), "hello");
    }

    #[test]
    fn test_rot13() {
        assert_eq!(Shift::string("hello").rot13().build(), "uryyb");
        assert_eq!(Shift::string("uryyb").rot13().build(), "hello");
    }

    #[test]
    fn test_rot13_empty() {
        assert_eq!(Shift::string("").rot13().build(), "");
    }

    #[test]
    fn test_rot47() {
        let r = Shift::string("Hello!").rot47();
        assert_eq!(r.build().len(), 6);
    }

    #[test]
    fn test_to_binary() {
        assert_eq!(Shift::string("A").to_binary().build(), "01000001");
    }

    #[test]
    fn test_from_binary() {
        assert_eq!(Shift::string("01000001").from_binary().build(), "A");
    }

    #[test]
    fn test_to_morse() {
        assert_eq!(Shift::string("SOS").to_morse().build(), "... --- ...");
    }

    #[test]
    fn test_from_morse() {
        assert_eq!(Shift::string("... --- ...").from_morse().build(), "sos");
    }

    #[test]
    fn test_hex_roundtrip() {
        let original = "hello world";
        let encoded = Shift::string(original).to_hex().build();
        let decoded = Shift::string(encoded.into_owned()).from_hex().build();
        assert_eq!(decoded, original);
    }
}
