use crate::ShiftArray;

impl<T: ToString> ShiftArray<T> {
    pub fn join(&self, sep: &str) -> String {
        self.0
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(sep)
    }

    pub fn concat(&self) -> String {
        self.join("")
    }

    pub fn csv(&self) -> String {
        self.join(",")
    }

    pub fn tsv(&self) -> String {
        self.join("\t")
    }

    pub fn lines(&self) -> String {
        self.join("\n")
    }

    pub fn comma_separated(&self) -> String {
        self.join(", ")
    }

    pub fn pipe(&self) -> String {
        self.join("|")
    }
}

impl ShiftArray<String> {
    pub fn bullet_list(&self) -> String {
        self.0
            .iter()
            .map(|s| format!("- {s}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn numbered_list(&self) -> String {
        self.0
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{}. {s}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn prefix_all(&self, prefix: &str) -> Vec<String> {
        self.0.iter().map(|s| format!("{prefix}{s}")).collect()
    }

    pub fn suffix_all(&self, suffix: &str) -> Vec<String> {
        self.0.iter().map(|s| format!("{s}{suffix}")).collect()
    }

    pub fn wrap_all(&self, left: &str, right: &str) -> Vec<String> {
        self.0.iter().map(|s| format!("{left}{s}{right}")).collect()
    }

    pub fn upper_all(&self) -> Vec<String> {
        self.0.iter().map(|s| s.to_uppercase()).collect()
    }

    pub fn lower_all(&self) -> Vec<String> {
        self.0.iter().map(|s| s.to_lowercase()).collect()
    }

    pub fn trim_all(&self) -> Vec<String> {
        self.0.iter().map(|s| s.trim().to_string()).collect()
    }

    pub fn strip_all(&self, pat: &str) -> Vec<String> {
        self.0.iter().map(|s| s.replace(pat, "")).collect()
    }

    pub fn replace_all(&self, from: &str, to: &str) -> Vec<String> {
        self.0.iter().map(|s| s.replace(from, to)).collect()
    }

    pub fn longest(&self) -> Option<&String> {
        self.0.iter().max_by_key(|s| s.len())
    }

    pub fn shortest(&self) -> Option<&String> {
        self.0.iter().min_by_key(|s| s.len())
    }

    pub fn total_len(&self) -> usize {
        self.0.iter().map(|s| s.len()).sum()
    }

    pub fn average_len(&self) -> f64 {
        if self.0.is_empty() {
            0.0
        } else {
            self.total_len() as f64 / self.0.len() as f64
        }
    }

    pub fn sort_by_len(&self) -> Vec<String> {
        let mut v = self.0.clone();
        v.sort_by_key(|s| s.len());
        v
    }

    pub fn sort_alpha(&self) -> Vec<String> {
        let mut v = self.0.clone();
        v.sort();
        v
    }

    pub fn contains_substr(&self, sub: &str) -> Vec<&String> {
        self.0.iter().filter(|s| s.contains(sub)).collect()
    }

    pub fn starts_with_all(&self, prefix: &str) -> Vec<&String> {
        self.0.iter().filter(|s| s.starts_with(prefix)).collect()
    }

    pub fn ends_with_all(&self, suffix: &str) -> Vec<&String> {
        self.0.iter().filter(|s| s.ends_with(suffix)).collect()
    }

    pub fn sentence_case_all(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|s| {
                let mut c = s.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                    None => String::new(),
                }
            })
            .collect()
    }

    pub fn numbered(&self) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{}. {s}", i + 1))
            .collect()
    }

    pub fn join_pairs(&self, other: &ShiftArray<String>, sep: &str) -> Vec<String> {
        self.0
            .iter()
            .zip(other.0.iter())
            .map(|(a, b)| format!("{a}{sep}{b}"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_join() {
        let a = Shift::array(vec![1, 2, 3]);
        assert_eq!(a.join("-"), "1-2-3");
        assert_eq!(a.concat(), "123");
        assert_eq!(a.csv(), "1,2,3");
        assert_eq!(a.tsv(), "1\t2\t3");
        assert_eq!(a.comma_separated(), "1, 2, 3");
        assert_eq!(a.pipe(), "1|2|3");
    }

    #[test]
    fn test_lines() {
        let a = Shift::array(vec!["a", "b"]);
        assert_eq!(a.lines(), "a\nb");
    }

    #[test]
    fn test_lists() {
        let a = Shift::array(vec![String::from("x"), String::from("y")]);
        assert_eq!(a.bullet_list(), "- x\n- y");
        assert_eq!(a.numbered_list(), "1. x\n2. y");
        assert_eq!(a.numbered(), vec![String::from("1. x"), String::from("2. y")]);
    }

    #[test]
    fn test_prefix_suffix_wrap() {
        let a = Shift::array(vec![String::from("a"), String::from("b")]);
        assert_eq!(a.prefix_all(">"), vec![">a".to_string(), ">b".to_string()]);
        assert_eq!(a.suffix_all("!"), vec!["a!".to_string(), "b!".to_string()]);
        assert_eq!(a.wrap_all("(", ")"), vec!["(a)".to_string(), "(b)".to_string()]);
    }

    #[test]
    fn test_case_all() {
        let a = Shift::array(vec![String::from("aB"), String::from("Cd")]);
        assert_eq!(a.upper_all(), vec!["AB".to_string(), "CD".to_string()]);
        assert_eq!(a.lower_all(), vec!["ab".to_string(), "cd".to_string()]);
        assert_eq!(
            a.sentence_case_all(),
            vec!["Ab".to_string(), "Cd".to_string()]
        );
    }

    #[test]
    fn test_trim_strip_replace() {
        let a = Shift::array(vec![String::from(" hi "), String::from(" yo ")]);
        assert_eq!(a.trim_all(), vec!["hi".to_string(), "yo".to_string()]);
        let b = Shift::array(vec![String::from("a-b"), String::from("b-c")]);
        assert_eq!(b.strip_all("-"), vec!["ab".to_string(), "bc".to_string()]);
        assert_eq!(b.replace_all("b", "X"), vec!["a-X".to_string(), "X-c".to_string()]);
    }

    #[test]
    fn test_longest_shortest() {
        let a = Shift::array(vec![String::from("tiny"), String::from("longer")]);
        assert_eq!(a.longest(), Some(&String::from("longer")));
        assert_eq!(a.shortest(), Some(&String::from("tiny")));
        assert_eq!(a.total_len(), 10);
        assert_eq!(a.average_len(), 5.0);
    }

    #[test]
    fn test_sort() {
        let a = Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]);
        assert_eq!(
            a.sort_by_len(),
            vec![String::from("a"), String::from("bb"), String::from("ccc")]
        );
        assert_eq!(
            a.sort_alpha(),
            vec![String::from("a"), String::from("bb"), String::from("ccc")]
        );
    }

    #[test]
    fn test_filter_strings() {
        let a = Shift::array(vec![
            String::from("hello"),
            String::from("help"),
            String::from("world"),
        ]);
        assert_eq!(a.contains_substr("hel"), vec![&String::from("hello"), &String::from("help")]);
        assert_eq!(a.starts_with_all("he"), vec![&String::from("hello"), &String::from("help")]);
        assert_eq!(a.ends_with_all("ld"), vec![&String::from("world")]);
    }

    #[test]
    fn test_join_pairs() {
        let a = Shift::array(vec![String::from("a"), String::from("b")]);
        let b = Shift::array(vec![String::from("1"), String::from("2")]);
        assert_eq!(a.join_pairs(&b, "="), vec!["a=1".to_string(), "b=2".to_string()]);
    }
}
