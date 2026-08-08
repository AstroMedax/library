use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn surround(self, prefix: &str, suffix: &str) -> ShiftString<'static> {
        self.rebuild(format!("{}{}{}", prefix, self.0, suffix))
    }

    pub fn enclose(self, left: &str, right: &str) -> ShiftString<'static> {
        self.rebuild(format!("{}{}{}", left, self.0, right))
    }

    pub fn quote(self) -> ShiftString<'static> {
        self.rebuild(format!("'{}'", self.0))
    }

    pub fn double_quote(self) -> ShiftString<'static> {
        self.rebuild(format!("\"{}\"", self.0))
    }

    pub fn backtick(self) -> ShiftString<'static> {
        self.rebuild(format!("`{}`", self.0))
    }

    pub fn wrap_in_brackets(self) -> ShiftString<'static> {
        self.rebuild(format!("[{}]", self.0))
    }

    pub fn wrap_in_parentheses(self) -> ShiftString<'static> {
        self.rebuild(format!("({})", self.0))
    }

    pub fn wrap_in_braces(self) -> ShiftString<'static> {
        self.rebuild(format!("{{{}}}", self.0))
    }

    pub fn wrap_in_angles(self) -> ShiftString<'static> {
        self.rebuild(format!("<{}>", self.0))
    }

    pub fn strip_enclosure(self, left: &str, right: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if s.starts_with(left) && s.ends_with(right) {
            let inner = &s[left.len()..s.len() - right.len()];
            ShiftString(Cow::Owned(inner.to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn unwrap_brackets(self) -> ShiftString<'static> {
        self.strip_enclosure("[", "]")
    }

    pub fn unwrap_parentheses(self) -> ShiftString<'static> {
        self.strip_enclosure("(", ")")
    }

    pub fn unwrap_braces(self) -> ShiftString<'static> {
        self.strip_enclosure("{", "}")
    }

    pub fn unwrap_angles(self) -> ShiftString<'static> {
        self.strip_enclosure("<", ">")
    }

    pub fn unwrap_quotes(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if (s.starts_with('"') && s.ends_with('"'))
            || (s.starts_with('\'') && s.ends_with('\''))
            || (s.starts_with('`') && s.ends_with('`')) {
            ShiftString(Cow::Owned(s[1..s.len()-1].to_string()))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_surround() {
        assert_eq!(Shift::string("hello").surround("<", ">").build(), "<hello>");
    }

    #[test]
    fn test_quote() {
        assert_eq!(Shift::string("hello").quote().build(), "'hello'");
    }

    #[test]
    fn test_double_quote() {
        assert_eq!(Shift::string("hello").double_quote().build(), "\"hello\"");
    }

    #[test]
    fn test_backtick() {
        assert_eq!(Shift::string("hello").backtick().build(), "`hello`");
    }

    #[test]
    fn test_wrap_in_brackets() {
        assert_eq!(Shift::string("hello").wrap_in_brackets().build(), "[hello]");
    }

    #[test]
    fn test_wrap_in_parentheses() {
        assert_eq!(Shift::string("hello").wrap_in_parentheses().build(), "(hello)");
    }

    #[test]
    fn test_wrap_in_braces() {
        assert_eq!(Shift::string("hello").wrap_in_braces().build(), "{hello}");
    }

    #[test]
    fn test_wrap_in_angles() {
        assert_eq!(Shift::string("hello").wrap_in_angles().build(), "<hello>");
    }

    #[test]
    fn test_strip_enclosure() {
        assert_eq!(Shift::string("<hello>").strip_enclosure("<", ">").build(), "hello");
    }

    #[test]
    fn test_strip_enclosure_no_match() {
        assert_eq!(Shift::string("hello").strip_enclosure("<", ">").build(), "hello");
    }

    #[test]
    fn test_unwrap_brackets() {
        assert_eq!(Shift::string("[hello]").unwrap_brackets().build(), "hello");
    }

    #[test]
    fn test_unwrap_parentheses() {
        assert_eq!(Shift::string("(hello)").unwrap_parentheses().build(), "hello");
    }

    #[test]
    fn test_unwrap_braces() {
        assert_eq!(Shift::string("{hello}").unwrap_braces().build(), "hello");
    }

    #[test]
    fn test_unwrap_angles() {
        assert_eq!(Shift::string("<hello>").unwrap_angles().build(), "hello");
    }

    #[test]
    fn test_unwrap_quotes() {
        assert_eq!(Shift::string("\"hello\"").unwrap_quotes().build(), "hello");
        assert_eq!(Shift::string("'hello'").unwrap_quotes().build(), "hello");
        assert_eq!(Shift::string("`hello`").unwrap_quotes().build(), "hello");
    }

    #[test]
    fn test_unwrap_quotes_no_match() {
        assert_eq!(Shift::string("hello").unwrap_quotes().build(), "hello");
    }
}
