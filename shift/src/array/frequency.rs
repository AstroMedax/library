use crate::ShiftArray;

impl<T: Clone + PartialEq> ShiftArray<T> {
    pub fn frequencies(&self) -> Vec<(T, usize)> {
        let mut out: Vec<(T, usize)> = Vec::new();
        for x in &self.0 {
            if let Some(e) = out.iter_mut().find(|(v, _)| v == x) {
                e.1 += 1;
            } else {
                out.push((x.clone(), 1));
            }
        }
        out
    }

    pub fn frequency_of(&self, item: &T) -> usize {
        self.0.iter().filter(|x| *x == item).count()
    }

    pub fn most_common(&self, n: usize) -> Vec<(T, usize)> {
        let mut f = self.frequencies();
        f.sort_by_key(|a| std::cmp::Reverse(a.1));
        f.into_iter().take(n).collect()
    }

    pub fn least_common(&self, n: usize) -> Vec<(T, usize)> {
        let mut f = self.frequencies();
        f.sort_by_key(|a| a.1);
        f.into_iter().take(n).collect()
    }

    pub fn top_n(&self, n: usize) -> Vec<T> {
        self.most_common(n).into_iter().map(|(x, _)| x).collect()
    }

    pub fn bottom_n(&self, n: usize) -> Vec<T> {
        self.least_common(n).into_iter().map(|(x, _)| x).collect()
    }

    pub fn rank_by_frequency(&self) -> Vec<T> {
        self.most_common(self.0.len()).into_iter().map(|(x, _)| x).collect()
    }

    pub fn distinct_count(&self) -> usize {
        self.frequencies().len()
    }

    pub fn proportions(&self) -> Vec<(T, f64)> {
        let n = self.0.len().max(1) as f64;
        self.frequencies()
            .into_iter()
            .map(|(v, c)| (v, c as f64 / n))
            .collect()
    }

    pub fn groups(&self) -> Vec<Vec<T>> {
        let mut out: Vec<Vec<T>> = Vec::new();
        for x in &self.0 {
            match out.last_mut() {
                Some(last) if last.last() == Some(x) => last.push(x.clone()),
                _ => out.push(vec![x.clone()]),
            }
        }
        out
    }

    pub fn runs(&self) -> Vec<(T, usize)> {
        self.groups()
            .into_iter()
            .map(|g| (g[0].clone(), g.len()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_frequencies() {
        let a = Shift::array(vec!["a", "b", "a", "c", "b", "b"]);
        assert_eq!(
            a.frequencies(),
            vec![("a", 2), ("b", 3), ("c", 1)]
        );
    }

    #[test]
    fn test_frequency_of() {
        let a = Shift::array(vec![1, 2, 2, 2, 3]);
        assert_eq!(a.frequency_of(&2), 3);
        assert_eq!(a.frequency_of(&9), 0);
    }

    #[test]
    fn test_most_least_common() {
        let a = Shift::array(vec![1, 2, 2, 3, 3, 3]);
        assert_eq!(a.most_common(2), vec![(3, 3), (2, 2)]);
        assert_eq!(a.least_common(1), vec![(1, 1)]);
    }

    #[test]
    fn test_top_bottom_n() {
        let a = Shift::array(vec![1, 2, 2, 3, 3, 3]);
        assert_eq!(a.top_n(2), vec![3, 2]);
        assert_eq!(a.bottom_n(1), vec![1]);
    }

    #[test]
    fn test_rank_by_frequency() {
        let a = Shift::array(vec![1, 2, 2, 3]);
        assert_eq!(a.rank_by_frequency(), vec![2, 1, 3]);
    }

    #[test]
    fn test_distinct_count() {
        let a = Shift::array(vec![1, 1, 2, 3, 3, 3]);
        assert_eq!(a.distinct_count(), 3);
    }

    #[test]
    fn test_proportions() {
        let a = Shift::array(vec![1, 1, 2]);
        let p = a.proportions();
        assert_eq!(p, vec![(1, 2.0 / 3.0), (2, 1.0 / 3.0)]);
    }

    #[test]
    fn test_groups_runs() {
        let a = Shift::array(vec![1, 1, 2, 2, 2, 3]);
        assert_eq!(a.groups(), vec![vec![1, 1], vec![2, 2, 2], vec![3]]);
        assert_eq!(a.runs(), vec![(1, 2), (2, 3), (3, 1)]);
    }
}
