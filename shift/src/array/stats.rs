use crate::ShiftArray;

impl<T: Copy + Into<f64>> ShiftArray<T> {
    pub fn sum(&self) -> f64 {
        self.0.iter().copied().map(|x| x.into()).sum()
    }

    pub fn product(&self) -> f64 {
        self.0.iter().copied().map(|x| x.into()).product()
    }

    pub fn mean(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        self.sum() / self.0.len() as f64
    }

    pub fn variance(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let m = self.mean();
        let s: f64 = self.0.iter().copied().map(|x| {
            let d = x.into() - m;
            d * d
        }).sum();
        s / self.0.len() as f64
    }

    pub fn sample_variance(&self) -> f64 {
        if self.0.len() < 2 {
            return 0.0;
        }
        let m = self.mean();
        let s: f64 = self.0.iter().copied().map(|x| {
            let d = x.into() - m;
            d * d
        }).sum();
        s / (self.0.len() - 1) as f64
    }

    pub fn stddev(&self) -> f64 {
        self.variance().sqrt()
    }

    pub fn sample_stddev(&self) -> f64 {
        self.sample_variance().sqrt()
    }

    pub fn geometric_mean(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut prod = 1.0f64;
        for x in &self.0 {
            prod *= (*x).into();
        }
        prod.powf(1.0 / self.0.len() as f64)
    }

    pub fn harmonic_mean(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let sum_inv: f64 = self.0.iter().copied().map(|x| 1.0 / x.into()).sum();
        if sum_inv == 0.0 {
            return 0.0;
        }
        self.0.len() as f64 / sum_inv
    }

    pub fn zscores(&self) -> Vec<f64> {
        let m = self.mean();
        let sd = self.stddev();
        if sd == 0.0 {
            return vec![0.0; self.0.len()];
        }
        self.0.iter().copied().map(|x| (x.into() - m) / sd).collect()
    }

    pub fn standardize(&self) -> Vec<f64> {
        self.zscores()
    }

    pub fn normalize(&self) -> Vec<f64> {
        let min = self.min_f64();
        let max = self.max_f64();
        let span = max - min;
        if span == 0.0 {
            return vec![0.0; self.0.len()];
        }
        self.0.iter().copied().map(|x| (x.into() - min) / span).collect()
    }

    pub fn abs_all(&self) -> Vec<f64> {
        self.0.iter().copied().map(|x| x.into().abs()).collect()
    }

    pub fn squared_all(&self) -> Vec<f64> {
        self.0.iter().copied().map(|x| {
            let v = x.into();
            v * v
        }).collect()
    }

    pub fn weighted_mean(&self, weights: &[f64]) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut num = 0.0;
        let mut den = 0.0;
        for (i, x) in self.0.iter().enumerate() {
            let w = if i < weights.len() { weights[i] } else { 0.0 };
            let v: f64 = (*x).into();
            num += w * v;
            den += w;
        }
        if den == 0.0 {
            return 0.0;
        }
        num / den
    }

    pub fn zscore_of(&self, value: f64) -> f64 {
        let m = self.mean();
        let sd = self.stddev();
        if sd == 0.0 {
            return 0.0;
        }
        (value - m) / sd
    }

    pub fn percentile(&self, p: f64) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f64> = self.0.iter().copied().map(|x| x.into()).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p = p.clamp(0.0, 100.0);
        let rank = (p / 100.0) * (sorted.len() - 1) as f64;
        let lo = rank.floor() as usize;
        let hi = rank.ceil() as usize;
        if lo == hi {
            return sorted[lo];
        }
        let frac = rank - lo as f64;
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    }

    pub fn quartiles(&self) -> [f64; 4] {
        if self.0.is_empty() {
            return [0.0; 4];
        }
        let mut s: Vec<f64> = self.0.iter().copied().map(|x| x.into()).collect();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mid = s.len() / 2;
        let q = |slice: &[f64]| -> f64 {
            let len = slice.len();
            if len == 0 {
                return 0.0;
            }
            if len % 2 == 1 {
                slice[len / 2]
            } else {
                (slice[len / 2 - 1] + slice[len / 2]) / 2.0
            }
        };
        let lo = &s[..mid];
        let hi = if s.len().is_multiple_of(2) { &s[mid..] } else { &s[mid + 1..] };
        [s[0], q(lo), q(&s), q(hi)]
    }

    pub fn median(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut s: Vec<f64> = self.0.iter().copied().map(|x| x.into()).collect();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = s.len();
        if n % 2 == 1 {
            s[n / 2]
        } else {
            (s[n / 2 - 1] + s[n / 2]) / 2.0
        }
    }

    pub fn skewness(&self) -> f64 {
        let n = self.0.len();
        if n < 2 {
            return 0.0;
        }
        let m = self.mean();
        let sd = self.stddev();
        if sd == 0.0 {
            return 0.0;
        }
        let s3: f64 = self.0.iter().copied().map(|x| {
            let d = (x.into() - m) / sd;
            d * d * d
        }).sum();
        (n as f64) / ((n - 1) as f64 * (n - 2) as f64) * s3
    }

    pub fn kurtosis(&self) -> f64 {
        let n = self.0.len();
        if n < 4 {
            return 0.0;
        }
        let m = self.mean();
        let sd = self.stddev();
        if sd == 0.0 {
            return 0.0;
        }
        let s4: f64 = self.0.iter().copied().map(|x| {
            let d = (x.into() - m) / sd;
            let d2 = d * d;
            d2 * d2
        }).sum();
        (n as f64 * (n as f64 + 1.0))
            / ((n as f64 - 1.0) * (n as f64 - 2.0) * (n as f64 - 3.0)) * s4
            - (3.0 * (n as f64 - 1.0).powi(2)) / ((n as f64 - 2.0) * (n as f64 - 3.0))
    }

    pub fn mad(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let m = self.mean();
        self.0.iter().copied().map(|x| (x.into() - m).abs()).sum::<f64>() / self.0.len() as f64
    }

    fn min_f64(&self) -> f64 {
        self.0.iter().copied().map(|x| x.into()).fold(f64::INFINITY, f64::min)
    }

    fn max_f64(&self) -> f64 {
        self.0.iter().copied().map(|x| x.into()).fold(f64::NEG_INFINITY, f64::max)
    }
}

impl<T: Copy + PartialOrd> ShiftArray<T> {
    pub fn min(&self) -> Option<T> {
        self.0
            .iter()
            .copied()
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub fn max(&self) -> Option<T> {
        self.0
            .iter()
            .copied()
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub fn minmax(&self) -> Option<(T, T)> {
        self.min().zip(self.max())
    }

    pub fn clamp_all(&self, lo: T, hi: T) -> Vec<T> {
        self.0
            .iter()
            .copied()
            .map(|x| {
                if x < lo {
                    lo
                } else if x > hi {
                    hi
                } else {
                    x
                }
            })
            .collect()
    }
}

impl<T: Copy + PartialOrd + Into<f64>> ShiftArray<T> {
    pub fn range(&self) -> f64 {
        match (self.min(), self.max()) {
            (Some(mn), Some(mx)) => mx.into() - mn.into(),
            _ => 0.0,
        }
    }

    pub fn midrange(&self) -> f64 {
        match (self.min(), self.max()) {
            (Some(mn), Some(mx)) => (mn.into() + mx.into()) / 2.0,
            _ => 0.0,
        }
    }
}

impl<T: Clone + PartialEq> ShiftArray<T> {
    pub fn mode(&self) -> Vec<T> {
        let mut best: Vec<(T, usize)> = Vec::new();
        let mut max_f = 0usize;
        for x in &self.0 {
            let f = self.0.iter().filter(|y| *y == x).count();
            if f > max_f {
                max_f = f;
                best.clear();
                best.push((x.clone(), f));
            } else if f == max_f && !best.iter().any(|(b, _)| b == x) {
                best.push((x.clone(), f));
            }
        }
        best.into_iter().map(|(x, _)| x).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shift;

    #[test]
    fn test_sum_product() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.sum(), 10.0);
        assert_eq!(a.product(), 24.0);
    }

    #[test]
    fn test_mean_median() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.mean(), 2.5);
        assert_eq!(a.median(), 2.5);
        let b = Shift::array(vec![1, 2, 3]);
        assert_eq!(b.median(), 2.0);
    }

    #[test]
    fn test_mode() {
        let a = Shift::array(vec![1, 2, 2, 3, 3, 3, 4]);
        assert_eq!(a.mode(), vec![3]);
    }

    #[test]
    fn test_variance_stddev() {
        let a = Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]);
        assert!((a.variance() - 4.0).abs() < 1e-9);
        assert!((a.stddev() - 2.0).abs() < 1e-9);
        assert_eq!(a.sample_variance(), a.variance() * 8.0 / 7.0);
    }

    #[test]
    fn test_min_max_minmax() {
        let a = Shift::array(vec![3, 1, 4, 1, 5]);
        assert_eq!(a.min(), Some(1));
        assert_eq!(a.max(), Some(5));
        assert_eq!(a.minmax(), Some((1, 5)));
        let e: ShiftArray<i32> = Shift::array(Vec::<i32>::new());
        assert_eq!(e.min(), None);
    }

    #[test]
    fn test_range_midrange() {
        let a = Shift::array(vec![1, 2, 3, 10]);
        assert_eq!(a.range(), 9.0);
        assert_eq!(a.midrange(), 5.5);
    }

    #[test]
    fn test_percentile_quartiles() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.percentile(50.0), 2.5);
        let q = a.quartiles();
        assert_eq!(q, [1.0, 1.5, 2.5, 3.5]);
    }

    #[test]
    fn test_normalize_standardize() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        let n = a.normalize();
        assert_eq!(n, vec![0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]);
        let z = a.zscores();
        assert!((z[0] - -1.3416).abs() < 1e-3);
    }

    #[test]
    fn test_geometric_harmonic_mean() {
        let a = Shift::array(vec![1, 4]);
        assert!((a.geometric_mean() - 2.0).abs() < 1e-9);
        assert!((a.harmonic_mean() - 1.6).abs() < 1e-9);
    }

    #[test]
    fn test_abs_squared_all() {
        let a = Shift::array(vec![-2, 3]);
        assert_eq!(a.abs_all(), vec![2.0, 3.0]);
        assert_eq!(a.squared_all(), vec![4.0, 9.0]);
    }

    #[test]
    fn test_clamp_all() {
        let a = Shift::array(vec![1, 5, 10, 20]);
        assert_eq!(a.clamp_all(5, 10), vec![5, 5, 10, 10]);
    }

    #[test]
    fn test_skewness_kurtosis_mad() {
        let a = Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(a.skewness(), 0.0);
        assert!(a.kurtosis() < 0.0);
        assert!((a.mad() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_weighted_mean() {
        let a = Shift::array(vec![10, 20, 30]);
        assert_eq!(a.weighted_mean(&[1.0, 1.0, 2.0]), 22.5);
    }

    #[test]
    fn test_empty_array() {
        let a: ShiftArray<i32> = Shift::array(Vec::new());
        assert_eq!(a.sum(), 0.0);
        assert_eq!(a.mean(), 0.0);
        assert_eq!(a.median(), 0.0);
    }
}
