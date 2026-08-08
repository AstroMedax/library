use std::borrow::Cow;

pub mod array;
pub mod string;
mod rng;

pub struct Shift;

impl Shift {
    pub fn string<'a>(s: impl Into<Cow<'a, str>>) -> ShiftString<'a> {
        ShiftString::new(s)
    }

    pub fn array<T>(items: impl IntoIterator<Item = T>) -> ShiftArray<T> {
        ShiftArray(items.into_iter().collect())
    }
}

#[derive(Debug, Clone)]
pub struct ShiftString<'a>(Cow<'a, str>);

#[derive(Debug, Clone)]
pub struct ShiftArray<T>(Vec<T>);

impl<T> ShiftArray<T> {
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }

    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }
}

impl<'a> ShiftString<'a> {
    pub fn new(s: impl Into<Cow<'a, str>>) -> Self {
        ShiftString(s.into())
    }

    pub fn build(self) -> Cow<'a, str> {
        self.0
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[allow(dead_code)]
    fn ensure_owned(&mut self) -> &mut String {
        self.0.to_mut()
    }

    #[allow(dead_code)]
    fn into_owned(mut self) -> String {
        self.0.to_mut().clone()
    }

    fn rebuild(&self, s: String) -> ShiftString<'static> {
        ShiftString(Cow::Owned(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_basic() {
        assert_eq!(Shift::string("hello").build(), "hello");
    }

    #[test]
    fn test_new_build() {
        let s = ShiftString::new("test");
        assert_eq!(s.build(), "test");
    }

    #[test]
    fn test_as_str() {
        let s = Shift::string("hello world");
        assert_eq!(s.as_str(), "hello world");
    }

    #[test]
    fn test_chain() {
        let result = Shift::string("hello nama hello")
            .replace_from_end("hello", "anjay")
            .to_uppercase()
            .build();
        assert_eq!(result, "HELLO NAMA ANJAY");
    }

    #[test]
    fn test_borrowed_no_mutation() {
        let input = "hello world";
        let s = Shift::string(input);
        assert!(matches!(s.build(), Cow::Borrowed(_)));
    }

    #[test]
    fn test_owned_after_mutation() {
        let s = Shift::string("hello").to_uppercase();
        assert!(matches!(s.build(), Cow::Owned(_)));
    }
}
