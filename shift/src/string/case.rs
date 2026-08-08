use std::borrow::Cow;

use crate::ShiftString;

impl ShiftString<'_> {
    pub fn to_uppercase(self) -> ShiftString<'static> {
        self.rebuild(self.0.to_uppercase())
    }

    pub fn to_lowercase(self) -> ShiftString<'static> {
        self.rebuild(self.0.to_lowercase())
    }

    pub fn capitalize(self) -> ShiftString<'static> {
        let mut s = self.0.into_owned();
        if let Some(c) = s.get_mut(0..) {
            let first = c.chars().next().map(|c| c.to_uppercase().to_string());
            if let Some(first) = first {
                let mut rest = String::new();
                for (i, ch) in c.char_indices() {
                    if i == 0 { continue; }
                    rest.push(ch);
                }
                s = first + &rest;
            }
        }
        ShiftString(Cow::Owned(s))
    }

    pub fn decapitalize(self) -> ShiftString<'static> {
        let mut s = self.0.into_owned();
        if let Some(c) = s.get_mut(0..) {
            let first = c.chars().next().map(|c| c.to_lowercase().to_string());
            if let Some(first) = first {
                let mut rest = String::new();
                for (i, ch) in c.char_indices() {
                    if i == 0 { continue; }
                    rest.push(ch);
                }
                s = first + &rest;
            }
        }
        ShiftString(Cow::Owned(s))
    }

    pub fn to_title_case(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut new_word = true;
        for ch in s.chars() {
            if ch.is_whitespace() {
                result.push(ch);
                new_word = true;
            } else if new_word {
                result.extend(ch.to_uppercase());
                new_word = false;
            } else {
                result.extend(ch.to_lowercase());
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_sentence_case(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut at_start = true;
        for ch in s.chars() {
            if at_start && ch.is_alphabetic() {
                result.extend(ch.to_uppercase());
                at_start = false;
            } else {
                if ch == '.' || ch == '!' || ch == '?' {
                    at_start = true;
                }
                result.extend(ch.to_lowercase());
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_alternating_case(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        let mut upper = true;
        for ch in s.chars() {
            if ch.is_alphabetic() {
                if upper {
                    result.extend(ch.to_uppercase());
                } else {
                    result.extend(ch.to_lowercase());
                }
                upper = !upper;
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_inverse_case(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let mut result = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_uppercase() {
                result.extend(ch.to_lowercase());
            } else if ch.is_lowercase() {
                result.extend(ch.to_uppercase());
            } else {
                result.push(ch);
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_camel_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() {
            return ShiftString(Cow::Owned(String::new()));
        }
        let mut result = String::new();
        for (i, word) in words.iter().enumerate() {
            if i == 0 {
                result.push_str(&word.to_lowercase());
            } else {
                let mut chars = word.chars();
                if let Some(c) = chars.next() {
                    result.extend(c.to_uppercase());
                    result.push_str(&chars.as_str().to_lowercase());
                }
            }
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_snake_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() {
            return ShiftString(Cow::Owned(String::new()));
        }
        let mut result = String::new();
        for (i, word) in words.iter().enumerate() {
            if i > 0 {
                result.push('_');
            }
            result.push_str(&word.to_lowercase());
        }
        ShiftString(Cow::Owned(result))
    }

    pub fn to_kebab_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        ShiftString(Cow::Owned(words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("-")))
    }

    pub fn to_train_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        let capitalized: Vec<String> = words.iter().map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str().to_lowercase().as_str(),
                None => String::new(),
            }
        }).collect();
        ShiftString(Cow::Owned(capitalized.join("-")))
    }

    pub fn to_constant_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        ShiftString(Cow::Owned(words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join("_")))
    }

    pub fn to_pascal_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        let capitalized: Vec<String> = words.iter().map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str().to_lowercase().as_str(),
                None => String::new(),
            }
        }).collect();
        ShiftString(Cow::Owned(capitalized.join("")))
    }

    pub fn to_dot_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        ShiftString(Cow::Owned(words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join(".")))
    }

    pub fn to_path_case(self) -> ShiftString<'static> {
        let words = split_words(&self.0);
        if words.is_empty() { return ShiftString(Cow::Owned(String::new())); }
        ShiftString(Cow::Owned(words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("/")))
    }
}

fn split_words(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];

        if !ch.is_alphanumeric() {
            if !current.is_empty() {
                words.push(current.clone());
                current.clear();
            }
            i += 1;
            continue;
        }

        if !current.is_empty() {
            let prev = current.chars().last().unwrap();

            if (prev.is_lowercase() && ch.is_uppercase())
                || (prev.is_uppercase() && ch.is_uppercase()
                    && i + 1 < chars.len() && chars[i + 1].is_lowercase()
                    && current.len() > 1) {
                words.push(current.clone());
                current.clear();
            }
        }

        current.push(ch);
        i += 1;
    }

    if !current.is_empty() {
        words.push(current);
    }

    words
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_uppercase() {
        assert_eq!(Shift::string("hello").to_uppercase().build(), "HELLO");
    }

    #[test]
    fn test_lowercase() {
        assert_eq!(Shift::string("HELLO").to_lowercase().build(), "hello");
    }

    #[test]
    fn test_capitalize() {
        assert_eq!(Shift::string("hello world").capitalize().build(), "Hello world");
    }

    #[test]
    fn test_decapitalize() {
        assert_eq!(Shift::string("Hello").decapitalize().build(), "hello");
    }

    #[test]
    fn test_title_case() {
        assert_eq!(Shift::string("hello world").to_title_case().build(), "Hello World");
    }

    #[test]
    fn test_sentence_case() {
        assert_eq!(Shift::string("hello WORLD").to_sentence_case().build(), "Hello world");
    }

    #[test]
    fn test_alternating_case() {
        assert_eq!(Shift::string("hello").to_alternating_case().build(), "HeLlO");
    }

    #[test]
    fn test_inverse_case() {
        assert_eq!(Shift::string("Hello World").to_inverse_case().build(), "hELLO wORLD");
    }

    #[test]
    fn test_camel_case_from_spaces() {
        assert_eq!(Shift::string("hello world").to_camel_case().build(), "helloWorld");
    }

    #[test]
    fn test_camel_case_from_snake() {
        assert_eq!(Shift::string("hello_world").to_camel_case().build(), "helloWorld");
    }

    #[test]
    fn test_camel_case_from_pascal() {
        assert_eq!(Shift::string("HelloWorld").to_camel_case().build(), "helloWorld");
    }

    #[test]
    fn test_camel_case_single_word() {
        assert_eq!(Shift::string("hello").to_camel_case().build(), "hello");
    }

    #[test]
    fn test_camel_case_from_upper_snake() {
        assert_eq!(Shift::string("HELLO_WORLD").to_camel_case().build(), "helloWorld");
    }

    #[test]
    fn test_camel_case_multi_word() {
        assert_eq!(Shift::string("foo bar baz").to_camel_case().build(), "fooBarBaz");
    }

    #[test]
    fn test_snake_case_from_spaces() {
        assert_eq!(Shift::string("hello world").to_snake_case().build(), "hello_world");
    }

    #[test]
    fn test_snake_case_from_camel() {
        assert_eq!(Shift::string("helloWorld").to_snake_case().build(), "hello_world");
    }

    #[test]
    fn test_snake_case_from_pascal() {
        assert_eq!(Shift::string("HelloWorld").to_snake_case().build(), "hello_world");
    }

    #[test]
    fn test_snake_case_from_upper() {
        assert_eq!(Shift::string("HELLO WORLD").to_snake_case().build(), "hello_world");
    }

    #[test]
    fn test_snake_case_already_snake() {
        assert_eq!(Shift::string("hello_world").to_snake_case().build(), "hello_world");
    }

    #[test]
    fn test_snake_case_single_word() {
        assert_eq!(Shift::string("Hello").to_snake_case().build(), "hello");
    }

    #[test]
    fn test_snake_case_multi_word() {
        assert_eq!(Shift::string("fooBarBaz").to_snake_case().build(), "foo_bar_baz");
    }

    #[test]
    fn test_kebab_case() {
        assert_eq!(Shift::string("helloWorld").to_kebab_case().build(), "hello-world");
        assert_eq!(Shift::string("foo bar").to_kebab_case().build(), "foo-bar");
    }

    #[test]
    fn test_train_case() {
        assert_eq!(Shift::string("helloWorld").to_train_case().build(), "Hello-World");
    }

    #[test]
    fn test_constant_case() {
        assert_eq!(Shift::string("helloWorld").to_constant_case().build(), "HELLO_WORLD");
    }

    #[test]
    fn test_pascal_case() {
        assert_eq!(Shift::string("hello world").to_pascal_case().build(), "HelloWorld");
        assert_eq!(Shift::string("hello_world").to_pascal_case().build(), "HelloWorld");
    }

    #[test]
    fn test_dot_case() {
        assert_eq!(Shift::string("helloWorld").to_dot_case().build(), "hello.world");
    }

    #[test]
    fn test_path_case() {
        assert_eq!(Shift::string("HelloWorld").to_path_case().build(), "hello/world");
    }
}
