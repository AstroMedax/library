use crate::array::rng::{random_index, xorshift_next};
use crate::ShiftArray;

impl<T: Clone> ShiftArray<T> {
    pub fn random_index(&self) -> Option<usize> {
        if self.0.is_empty() {
            return None;
        }
        Some(random_index(self.0.len()))
    }

    pub fn pick(&self) -> Option<T> {
        self.random_index().map(|i| self.0[i].clone())
    }

    pub fn pick_n(&self, n: usize) -> Vec<T> {
        (0..n).filter_map(|_| self.pick()).collect()
    }

    pub fn sample(&self, n: usize) -> Vec<T> {
        let n = n.min(self.0.len());
        let mut idx: Vec<usize> = (0..self.0.len()).collect();
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let j = random_index(idx.len());
            out.push(self.0[idx.swap_remove(j)].clone());
        }
        out
    }

    pub fn sample_reservoir(&self, n: usize) -> Vec<T> {
        let n = n.min(self.0.len());
        let mut out: Vec<T> = self.0.iter().take(n).cloned().collect();
        for (i, x) in self.0.iter().enumerate().skip(n) {
            let j = random_index(i + 1);
            if j < n {
                out[j] = x.clone();
            }
        }
        out
    }

    pub fn shuffle(&self) -> Vec<T> {
        let mut v = self.0.clone();
        for i in (1..v.len()).rev() {
            let j = random_index(i + 1);
            v.swap(i, j);
        }
        v
    }

    pub fn shuffle_in_place(&mut self) {
        for i in (1..self.0.len()).rev() {
            let j = random_index(i + 1);
            self.0.swap(i, j);
        }
    }

    pub fn random_permutation(&self) -> Vec<T> {
        self.shuffle()
    }

    pub fn random_subset(&self, k: usize) -> Vec<T> {
        self.sample(k)
    }

    pub fn random_chunk(&self, size: usize) -> Vec<T> {
        let size = size.min(self.0.len());
        if size == 0 {
            return Vec::new();
        }
        let start = random_index(self.0.len() - size + 1);
        self.0[start..start + size].to_vec()
    }

    pub fn rotate_random(&self) -> Vec<T> {
        if self.0.is_empty() {
            return Vec::new();
        }
        let k = random_index(self.0.len());
        let mut v = self.0.clone();
        v.rotate_left(k);
        v
    }

    pub fn weighted_pick(&self, weights: &[f64]) -> Option<T> {
        if self.0.is_empty() {
            return None;
        }
        let total: f64 = weights.iter().take(self.0.len()).sum();
        if total <= 0.0 {
            return self.pick();
        }
        let mut r = (xorshift_next() as f64 / u64::MAX as f64) * total;
        for (i, x) in self.0.iter().enumerate() {
            let w = if i < weights.len() { weights[i] } else { 0.0 };
            if r < w {
                return Some(x.clone());
            }
            r -= w;
        }
        self.0.last().cloned()
    }

    pub fn weighted_sample(&self, weights: &[f64], n: usize) -> Vec<T> {
        (0..n).filter_map(|_| self.weighted_pick(weights)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shift;

    #[test]
    fn test_pick() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        let p = a.pick().unwrap();
        assert!(a.contains(&p));
    }

    #[test]
    fn test_pick_n() {
        let a = Shift::array(vec![1, 2, 3]);
        let v = a.pick_n(10);
        assert_eq!(v.len(), 10);
    }

    #[test]
    fn test_sample_unique() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        let s = a.sample(3);
        assert_eq!(s.len(), 3);
        let mut u = s.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), 3);
    }

    #[test]
    fn test_sample_over_ask() {
        let a = Shift::array(vec![1, 2]);
        assert_eq!(a.sample(10).len(), 2);
    }

    #[test]
    fn test_shuffle_permutation() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        let s = a.shuffle();
        let mut sorted = s.clone();
        sorted.sort();
        assert_eq!(sorted, vec![1, 2, 3, 4, 5]);
        assert_eq!(a.shuffle().len(), 5);
        assert_eq!(a.random_permutation().len(), 5);
    }

    #[test]
    fn test_shuffle_in_place() {
        let mut a = Shift::array(vec![1, 2, 3, 4, 5]);
        a.shuffle_in_place();
        let mut sorted = a.into_vec();
        sorted.sort();
        assert_eq!(sorted, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_random_chunk() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        let c = a.random_chunk(2);
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn test_weighted_pick() {
        let a = Shift::array(vec!["low", "high"]);
        let mut lows = 0;
        for _ in 0..200 {
            if a.weighted_pick(&[1.0, 99.0]) == Some("high") {
                lows += 1;
            }
        }
        assert!(lows > 150, "high should dominate, got {lows}");
    }

    #[test]
    fn test_empty() {
        let a: ShiftArray<i32> = Shift::array(Vec::new());
        assert_eq!(a.pick(), None);
        assert_eq!(a.random_index(), None);
        assert_eq!(a.sample(2), Vec::<i32>::new());
    }
}
