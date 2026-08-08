use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn mask_all(self) -> ShiftString<'static> {
        let len = self.0.len();
        ShiftString(Cow::Owned("*".repeat(len)))
    }

    pub fn mask_from(self, start: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if start >= chars.len() {
            return ShiftString(Cow::Owned(s));
        }
        let masked: String = chars[..start].iter().copied()
            .chain(std::iter::repeat_n('*', chars.len() - start))
            .collect();
        ShiftString(Cow::Owned(masked))
    }

    pub fn mask_keep_start(self, keep: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if keep >= chars.len() {
            return ShiftString(Cow::Owned(s));
        }
        let masked: String = chars[..keep].iter().copied()
            .chain(std::iter::repeat_n('*', chars.len() - keep))
            .collect();
        ShiftString(Cow::Owned(masked))
    }

    pub fn mask_keep_end(self, keep: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if keep >= chars.len() {
            return ShiftString(Cow::Owned(s));
        }
        let start = chars.len() - keep;
        let masked: String = std::iter::repeat_n('*', start)
            .chain(chars[start..].iter().copied())
            .collect();
        ShiftString(Cow::Owned(masked))
    }

    pub fn mask_keep_both(self, keep_start: usize, keep_end: usize) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let chars: Vec<char> = s.chars().collect();
        if keep_start + keep_end >= chars.len() {
            return ShiftString(Cow::Owned(s));
        }
        let masked: String = chars[..keep_start].iter().copied()
            .chain(std::iter::repeat_n('*', chars.len() - keep_start - keep_end))
            .chain(chars[chars.len() - keep_end..].iter().copied())
            .collect();
        ShiftString(Cow::Owned(masked))
    }

    pub fn mask_email(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        if let Some(at) = s.find('@') {
            let name = &s[..at];
            let domain = &s[at..];
            if name.len() <= 1 {
                return ShiftString(Cow::Owned(format!("*{}", domain)));
            }
            let masked_name = format!("{}***", &name[..1]);
            ShiftString(Cow::Owned(format!("{}{}", masked_name, domain)))
        } else {
            ShiftString(Cow::Owned(s))
        }
    }

    pub fn mask_phone(self) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 4 {
            return ShiftString(Cow::Owned(s));
        }
        let keep = &digits[digits.len() - 4..];
        let masked = format!("***-***-{}", keep);
        ShiftString(Cow::Owned(masked))
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_mask_all() {
        assert_eq!(Shift::string("hello").mask_all().build(), "*****");
    }

    #[test]
    fn test_mask_from() {
        assert_eq!(Shift::string("hello").mask_from(2).build(), "he***");
    }

    #[test]
    fn test_mask_keep_start() {
        assert_eq!(Shift::string("hello").mask_keep_start(2).build(), "he***");
    }

    #[test]
    fn test_mask_keep_end() {
        assert_eq!(Shift::string("hello").mask_keep_end(2).build(), "***lo");
    }

    #[test]
    fn test_mask_keep_both() {
        assert_eq!(Shift::string("hello").mask_keep_both(1, 1).build(), "h***o");
    }

    #[test]
    fn test_mask_email() {
        assert_eq!(Shift::string("user@example.com").mask_email().build(), "u***@example.com");
    }

    #[test]
    fn test_mask_phone() {
        assert_eq!(Shift::string("08123456789").mask_phone().build(), "***-***-6789");
    }

    #[test]
    fn test_mask_phone_with_format() {
        assert_eq!(Shift::string("+62 812-3456-789").mask_phone().build(), "***-***-6789");
    }

    #[test]
    fn test_mask_from_empty() {
        assert_eq!(Shift::string("").mask_all().build(), "");
    }
}
