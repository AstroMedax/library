use crate::ShiftString;
use std::borrow::Cow;

impl<'a> ShiftString<'a> {
    pub fn pad_left(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let pad_len = width.saturating_sub(s.len());
        if pad_len == 0 {
            return ShiftString(Cow::Owned(s));
        }
        let mut result = String::with_capacity(width);
        for _ in 0..pad_len / pad.len() {
            result.push_str(pad);
        }
        result.push_str(&pad[..pad_len % pad.len()]);
        result.push_str(&s);
        ShiftString(Cow::Owned(result))
    }

    pub fn pad_right(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let pad_len = width.saturating_sub(s.len());
        if pad_len == 0 {
            return ShiftString(Cow::Owned(s));
        }
        let mut result = String::with_capacity(width);
        result.push_str(&s);
        for _ in 0..pad_len / pad.len() {
            result.push_str(pad);
        }
        result.push_str(&pad[..pad_len % pad.len()]);
        ShiftString(Cow::Owned(result))
    }

    pub fn pad_center(self, width: usize, pad: &str) -> ShiftString<'static> {
        let s = self.0.into_owned();
        let pad_len = width.saturating_sub(s.len());
        if pad_len == 0 {
            return ShiftString(Cow::Owned(s));
        }
        let left = pad_len / 2;
        let right = pad_len - left;
        let mut result = String::with_capacity(width);
        for _ in 0..left / pad.len() {
            result.push_str(pad);
        }
        result.push_str(&pad[..left % pad.len()]);
        result.push_str(&s);
        for _ in 0..right / pad.len() {
            result.push_str(pad);
        }
        result.push_str(&pad[..right % pad.len()]);
        ShiftString(Cow::Owned(result))
    }

    pub fn pad_zero(self, width: usize) -> ShiftString<'static> {
        self.pad_left(width, "0")
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_pad_left() {
        assert_eq!(Shift::string("42").pad_left(5, "0").build(), "00042");
    }

    #[test]
    fn test_pad_right() {
        assert_eq!(Shift::string("42").pad_right(5, "0").build(), "42000");
    }

    #[test]
    fn test_pad_center() {
        assert_eq!(Shift::string("hi").pad_center(5, "-").build(), "-hi--");
    }

    #[test]
    fn test_pad_center_even() {
        assert_eq!(Shift::string("hi").pad_center(6, "-").build(), "--hi--");
    }

    #[test]
    fn test_pad_zero() {
        assert_eq!(Shift::string("7").pad_zero(3).build(), "007");
    }

    #[test]
    fn test_pad_no_op() {
        assert_eq!(Shift::string("hello").pad_left(3, "0").build(), "hello");
    }

    #[test]
    fn test_pad_multi_char() {
        assert_eq!(Shift::string("x").pad_left(5, "ab").build(), "ababx");
    }
}
