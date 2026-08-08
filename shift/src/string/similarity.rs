use crate::ShiftString;
use std::collections::HashSet;

fn bigrams(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() < 2 {
        return vec![s.to_string()];
    }
    chars.windows(2).map(|w| w.iter().collect()).collect()
}

fn char_set(s: &str) -> HashSet<char> {
    s.chars().collect()
}

impl<'a> ShiftString<'a> {
    pub fn levenshtein(&self, other: &str) -> usize {
        let a: Vec<char> = self.0.chars().collect();
        let b: Vec<char> = other.chars().collect();
        let a_len = a.len();
        let b_len = b.len();

        if a_len == 0 { return b_len; }
        if b_len == 0 { return a_len; }

        let mut prev: Vec<usize> = (0..=b_len).collect();
        let mut curr = vec![0usize; b_len + 1];

        for i in 1..=a_len {
            curr[0] = i;
            for j in 1..=b_len {
                let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
                curr[j] = (curr[j - 1] + 1)
                    .min(prev[j] + 1)
                    .min(prev[j - 1] + cost);
            }
            std::mem::swap(&mut prev, &mut curr);
        }
        prev[b_len]
    }

    pub fn hamming(&self, other: &str) -> Option<usize> {
        let a: Vec<char> = self.0.chars().collect();
        let b: Vec<char> = other.chars().collect();
        if a.len() != b.len() {
            return None;
        }
        Some(a.iter().zip(b.iter()).filter(|(x, y)| x != y).count())
    }

    pub fn damerau_levenshtein(&self, other: &str) -> usize {
        let a: Vec<char> = self.0.chars().collect();
        let b: Vec<char> = other.chars().collect();
        let a_len = a.len();
        let b_len = b.len();

        if a_len == 0 { return b_len; }
        if b_len == 0 { return a_len; }

        let mut d = vec![vec![0usize; b_len + 1]; a_len + 1];
        for (i, row) in d.iter_mut().enumerate().take(a_len + 1) { row[0] = i; }
        for (j, val) in d[0].iter_mut().enumerate().take(b_len + 1) { *val = j; }

        for i in 1..=a_len {
            for j in 1..=b_len {
                let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
                d[i][j] = (d[i - 1][j] + 1)
                    .min(d[i][j - 1] + 1)
                    .min(d[i - 1][j - 1] + cost);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
                }
            }
        }
        d[a_len][b_len]
    }

    pub fn jaro(&self, other: &str) -> f64 {
        let a: Vec<char> = self.0.chars().collect();
        let b: Vec<char> = other.chars().collect();
        let a_len = a.len();
        let b_len = b.len();

        if a_len == 0 && b_len == 0 { return 1.0; }
        if a_len == 0 || b_len == 0 { return 0.0; }

        let window = (a_len.max(b_len) / 2).saturating_sub(1);
        let mut matched_a = vec![false; a_len];
        let mut matched_b = vec![false; b_len];
        let mut matches = 0usize;

        for i in 0..a_len {
            let lo = i.saturating_sub(window);
            let hi = (i + window + 1).min(b_len);
            for j in lo..hi {
                if matched_b[j] { continue; }
                if a[i] != b[j] { continue; }
                matched_a[i] = true;
                matched_b[j] = true;
                matches += 1;
                break;
            }
        }

        if matches == 0 { return 0.0; }

        let mut transpositions = 0usize;
        let mut k = 0;
        for i in 0..a_len {
            if !matched_a[i] { continue; }
            while !matched_b[k] { k += 1; }
            if a[i] != b[k] { transpositions += 1; }
            k += 1;
        }

        let m = matches as f64;
        let t = transpositions as f64;
        (m / a_len as f64 + m / b_len as f64 + (m - t / 2.0) / m) / 3.0
    }

    pub fn jaro_winkler(&self, other: &str) -> f64 {
        let dj = self.jaro(other);
        let prefix_len = self.0.chars()
            .zip(other.chars())
            .take_while(|(a, b)| a == b)
            .count()
            .min(4);
        dj + (prefix_len as f64 * 0.1 * (1.0 - dj))
    }

    pub fn sorensen_dice(&self, other: &str) -> f64 {
        let bg_a = bigrams(&self.0);
        let bg_b = bigrams(other);
        let set_a: HashSet<&str> = bg_a.iter().map(|s| s.as_str()).collect();
        let set_b: HashSet<&str> = bg_b.iter().map(|s| s.as_str()).collect();
        let intersection = set_a.intersection(&set_b).count();
        let total = set_a.len() + set_b.len();
        if total == 0 { return 1.0; }
        (2.0 * intersection as f64) / total as f64
    }

    pub fn cosine_similarity(&self, other: &str) -> f64 {
        let bg_a = bigrams(&self.0);
        let bg_b = bigrams(other);
        if bg_a.is_empty() && bg_b.is_empty() { return 1.0; }
        if bg_a.is_empty() || bg_b.is_empty() { return 0.0; }

        let mut freq: std::collections::HashMap<&str, (usize, usize)> = std::collections::HashMap::new();
        for bg in &bg_a { freq.entry(bg.as_str()).or_insert((0, 0)).0 += 1; }
        for bg in &bg_b { freq.entry(bg.as_str()).or_insert((0, 0)).1 += 1; }

        let mut dot = 0.0;
        let mut mag_a = 0.0;
        let mut mag_b = 0.0;
        for (fa, fb) in freq.values() {
            dot += (*fa as f64) * (*fb as f64);
            mag_a += (*fa as f64).powi(2);
            mag_b += (*fb as f64).powi(2);
        }
        let mag_a = mag_a.sqrt();
        let mag_b = mag_b.sqrt();
        if mag_a == 0.0 || mag_b == 0.0 { return 0.0; }
        dot / (mag_a * mag_b)
    }

    pub fn jaccard(&self, other: &str) -> f64 {
        let a = char_set(&self.0);
        let b = char_set(other);
        if a.is_empty() && b.is_empty() { return 1.0; }
        let intersection = a.intersection(&b).count();
        let union = a.union(&b).count();
        if union == 0 { return 0.0; }
        intersection as f64 / union as f64
    }

    pub fn overlap(&self, other: &str) -> f64 {
        let a = char_set(&self.0);
        let b = char_set(other);
        if a.is_empty() && b.is_empty() { return 1.0; }
        let intersection = a.intersection(&b).count() as f64;
        let min_len = a.len().min(b.len());
        if min_len == 0 { return 0.0; }
        intersection / min_len as f64
    }

    pub fn tversky(&self, other: &str, alpha: f64, beta: f64) -> f64 {
        let a_set = char_set(&self.0);
        let b_set = char_set(other);
        let intersection = a_set.intersection(&b_set).count() as f64;
        if intersection == 0.0 { return 0.0; }
        let a_diff = a_set.difference(&b_set).count() as f64;
        let b_diff = b_set.difference(&a_set).count() as f64;
        intersection / (intersection + alpha * a_diff + beta * b_diff)
    }

    pub fn longest_common_prefix(&self, other: &str) -> usize {
        self.0.chars()
            .zip(other.chars())
            .take_while(|(a, b)| a == b)
            .count()
    }

    pub fn longest_common_suffix(&self, other: &str) -> usize {
        let a: Vec<char> = self.0.chars().collect();
        let b: Vec<char> = other.chars().collect();
        a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count()
    }

    pub fn similar_words(&self, other: &str) -> f64 {
        let words_a: HashSet<&str> = self.0.split_whitespace().collect();
        let words_b: HashSet<&str> = other.split_whitespace().collect();
        if words_a.is_empty() && words_b.is_empty() { return 1.0; }
        let intersection = words_a.intersection(&words_b).count() as f64;
        let union = words_a.union(&words_b).count() as f64;
        if union == 0.0 { return 0.0; }
        intersection / union
    }

    pub fn similarity(&self, other: &str) -> f64 {
        let max_len = self.0.chars().count().max(other.chars().count());
        if max_len == 0 { return 1.0; }
        let dist = self.levenshtein(other);
        1.0 - (dist as f64 / max_len as f64)
    }

    pub fn normalized_similarity(&self, other: &str) -> f64 {
        let max_len = self.0.chars().count().max(other.chars().count());
        if max_len == 0 { return 1.0; }
        let dist = self.damerau_levenshtein(other);
        1.0 - (dist as f64 / max_len as f64)
    }

    pub fn contains_any(&self, patterns: &[&str]) -> bool {
        patterns.iter().any(|p| self.0.contains(p))
    }

    pub fn contains_all(&self, patterns: &[&str]) -> bool {
        patterns.iter().all(|p| self.0.contains(p))
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_levenshtein_same() {
        assert_eq!(Shift::string("hello").levenshtein("hello"), 0);
    }

    #[test]
    fn test_levenshtein_diff() {
        assert_eq!(Shift::string("kitten").levenshtein("sitting"), 3);
    }

    #[test]
    fn test_levenshtein_empty() {
        assert_eq!(Shift::string("").levenshtein("abc"), 3);
        assert_eq!(Shift::string("abc").levenshtein(""), 3);
    }

    #[test]
    fn test_hamming_equal() {
        assert_eq!(Shift::string("abc").hamming("abc"), Some(0));
    }

    #[test]
    fn test_hamming_diff() {
        assert_eq!(Shift::string("abc").hamming("abd"), Some(1));
    }

    #[test]
    fn test_hamming_diff_len() {
        assert_eq!(Shift::string("abc").hamming("ab"), None);
    }

    #[test]
    fn test_similarity() {
        let sim = Shift::string("hello").similarity("hallo");
        assert!((sim - 0.8).abs() < 0.01);
    }

    #[test]
    fn test_similarity_identical() {
        assert!((Shift::string("hello").similarity("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_similarity_empty() {
        assert!((Shift::string("").similarity("") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_contains_any() {
        assert!(Shift::string("hello world").contains_any(&["hello", "x"]));
        assert!(!Shift::string("hello").contains_any(&["x", "y"]));
    }

    #[test]
    fn test_contains_all() {
        assert!(Shift::string("hello world").contains_all(&["hello", "world"]));
        assert!(!Shift::string("hello world").contains_all(&["hello", "x"]));
    }

    #[test]
    fn test_damerau_levenshtein() {
        assert_eq!(Shift::string("ca").damerau_levenshtein("abc"), 3);
        assert_eq!(Shift::string("abcd").damerau_levenshtein("abxd"), 1);
        assert_eq!(Shift::string("ab").damerau_levenshtein("ba"), 1);
    }

    #[test]
    fn test_jaro_identical() {
        assert!((Shift::string("hello").jaro("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_jaro_partial() {
        let sim = Shift::string("martha").jaro("marhta");
        assert!((sim - 0.944).abs() < 0.01);
    }

    #[test]
    fn test_jaro_empty() {
        assert!((Shift::string("").jaro("") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_jaro_winkler() {
        let sim = Shift::string("martha").jaro_winkler("marhta");
        assert!((sim - 0.961).abs() < 0.01);
    }

    #[test]
    fn test_jaro_winkler_identical() {
        assert!((Shift::string("hello").jaro_winkler("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_sorensen_dice_identical() {
        assert!((Shift::string("hello").sorensen_dice("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_sorensen_dice_partial() {
        let sim = Shift::string("night").sorensen_dice("nacht");
        assert!(sim > 0.0 && sim < 1.0);
    }

    #[test]
    fn test_cosine_similarity_identical() {
        assert!((Shift::string("hello").cosine_similarity("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_cosine_similarity_partial() {
        let sim = Shift::string("abc").cosine_similarity("abd");
        assert!(sim > 0.0 && sim < 1.0);
    }

    #[test]
    fn test_jaccard_identical() {
        assert!((Shift::string("abc").jaccard("abc") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_jaccard_partial() {
        let sim = Shift::string("abc").jaccard("abd");
        assert!((sim - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_overlap_identical() {
        assert!((Shift::string("abc").overlap("abc") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_overlap_partial() {
        let sim = Shift::string("abc").overlap("abd");
        assert!((sim - 2.0 / 3.0).abs() < 0.01);
    }

    #[test]
    fn test_tversky_symmetric() {
        let sim1 = Shift::string("abc").tversky("abd", 1.0, 1.0);
        let sim2 = Shift::string("abd").tversky("abc", 1.0, 1.0);
        assert!((sim1 - sim2).abs() < 0.01);
    }

    #[test]
    fn test_tversky_asymmetric() {
        let sim = Shift::string("abc").tversky("abcdef", 0.5, 1.0);
        assert!(sim > 0.0 && sim <= 1.0);
    }

    #[test]
    fn test_longest_common_prefix() {
        assert_eq!(Shift::string("abcdef").longest_common_prefix("abcxyz"), 3);
    }

    #[test]
    fn test_longest_common_prefix_none() {
        assert_eq!(Shift::string("abc").longest_common_prefix("xyz"), 0);
    }

    #[test]
    fn test_longest_common_suffix() {
        assert_eq!(Shift::string("abcdef").longest_common_suffix("xyzdef"), 3);
    }

    #[test]
    fn test_longest_common_suffix_none() {
        assert_eq!(Shift::string("abc").longest_common_suffix("xyz"), 0);
    }

    #[test]
    fn test_similar_words_identical() {
        assert!((Shift::string("hello world").similar_words("hello world") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_similar_words_partial() {
        let sim = Shift::string("hello world foo").similar_words("hello world bar");
        assert!((sim - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_normalized_similarity() {
        assert!((Shift::string("hello").normalized_similarity("hello") - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_normalized_similarity_partial() {
        let sim = Shift::string("hello").normalized_similarity("hallo");
        assert!((sim - 0.8).abs() < 0.01);
    }
}
