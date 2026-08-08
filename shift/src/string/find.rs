use crate::ShiftString;

#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

impl<'a> ShiftString<'a> {
    pub fn find(&self, pattern: &str) -> Option<Match> {
        self.0.find(pattern).map(|start| {
            let end = start + pattern.len();
            Match {
                start,
                end,
                text: self.0[start..end].to_string(),
            }
        })
    }

    pub fn find_all(&self, pattern: &str) -> Vec<Match> {
        self.0.match_indices(pattern).map(|(start, m)| {
            let end = start + m.len();
            Match {
                start,
                end,
                text: m.to_string(),
            }
        }).collect()
    }

    pub fn find_nth(&self, pattern: &str, n: usize) -> Option<Match> {
        self.0.match_indices(pattern).nth(n - 1).map(|(start, m)| {
            let end = start + m.len();
            Match {
                start,
                end,
                text: m.to_string(),
            }
        })
    }

    pub fn find_from_end(&self, pattern: &str) -> Option<Match> {
        self.0.rfind(pattern).map(|start| {
            let end = start + pattern.len();
            Match {
                start,
                end,
                text: self.0[start..end].to_string(),
            }
        })
    }

    pub fn find_between(&self, left: &str, right: &str) -> Vec<String> {
        let mut result = Vec::new();
        let s = &self.0[..];
        let mut pos = 0;
        loop {
            let start = s[pos..].find(left);
            if let Some(l) = start {
                let content_start = pos + l + left.len();
                let end = s[content_start..].find(right);
                if let Some(r) = end {
                    result.push(s[content_start..content_start + r].to_string());
                    pos = content_start + r + right.len();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        result
    }

    #[cfg(feature = "regex")]
    pub fn find_pattern(&self, pattern: &str) -> Option<Match> {
        let re = regex::Regex::new(pattern).ok()?;
        re.find(&self.0).map(|m| Match {
            start: m.start(),
            end: m.end(),
            text: m.as_str().to_string(),
        })
    }

    #[cfg(feature = "regex")]
    pub fn find_all_pattern(&self, pattern: &str) -> Vec<Match> {
        let re = regex::Regex::new(pattern).unwrap();
        re.find_iter(&self.0).map(|m| Match {
            start: m.start(),
            end: m.end(),
            text: m.as_str().to_string(),
        }).collect()
    }

    #[cfg(feature = "regex")]
    pub fn capture_groups(&self, pattern: &str) -> Vec<Vec<String>> {
        let re = regex::Regex::new(pattern).unwrap();
        re.captures_iter(&self.0).map(|cap| {
            (0..cap.len()).map(|i| {
                cap.get(i).map(|m| m.as_str().to_string()).unwrap_or_default()
            }).collect()
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_find() {
        let m = Shift::string("hello world").find("world").unwrap();
        assert_eq!(m.start, 6);
        assert_eq!(m.text, "world");
    }

    #[test]
    fn test_find_not_found() {
        assert!(Shift::string("hello").find("x").is_none());
    }

    #[test]
    fn test_find_all() {
        let result = Shift::string("a a a").find_all("a");
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].start, 0);
        assert_eq!(result[1].start, 2);
        assert_eq!(result[2].start, 4);
    }

    #[test]
    fn test_find_nth() {
        let m = Shift::string("a a a").find_nth("a", 2).unwrap();
        assert_eq!(m.start, 2);
    }

    #[test]
    fn test_find_from_end() {
        let m = Shift::string("hello hello").find_from_end("hello").unwrap();
        assert_eq!(m.start, 6);
    }

    #[test]
    fn test_find_between() {
        let result = Shift::string("x(hello)y(world)z").find_between("(", ")");
        assert_eq!(result, vec!["hello", "world"]);
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_find_pattern() {
        let m = Shift::string("hello 123 world").find_pattern(r"\d+").unwrap();
        assert_eq!(m.text, "123");
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_find_all_pattern() {
        let result = Shift::string("a1 b2 c3").find_all_pattern(r"\d");
        assert_eq!(result.len(), 3);
    }

    #[test]
    #[cfg(feature = "regex")]
    fn test_capture_groups() {
        let result = Shift::string("hello:world").capture_groups(r"(\w+):(\w+)");
        assert_eq!(result[0][1], "hello");
        assert_eq!(result[0][2], "world");
    }
}
