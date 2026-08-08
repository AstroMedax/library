use crate::ShiftArray;

impl<T: PartialEq> ShiftArray<T> {
    pub fn nth_index(&self, item: &T, n: usize) -> Option<usize> {
        let mut seen = 0usize;
        for (i, x) in self.0.iter().enumerate() {
            if x == item {
                if seen == n {
                    return Some(i);
                }
                seen += 1;
            }
        }
        None
    }

    pub fn index_ranges(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut start = 0usize;
        for i in 1..=self.0.len() {
            if i == self.0.len() || self.0[i] != self.0[start] {
                out.push((start, i - start));
                start = i;
            }
        }
        out
    }
}

impl<T: PartialOrd> ShiftArray<T> {
    pub fn position_min(&self) -> Option<usize> {
        self.0
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
    }

    pub fn position_max(&self) -> Option<usize> {
        self.0
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
    }

    pub fn position_minmax(&self) -> Option<(usize, usize)> {
        match (self.position_min(), self.position_max()) {
            (Some(a), Some(b)) => Some((a, b)),
            _ => None,
        }
    }

    pub fn positions_of_min(&self) -> Vec<usize> {
        let Some(mn) = self.0.iter().min_by(|a, b| {
            a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
        }) else {
            return Vec::new();
        };
        self.0
            .iter()
            .enumerate()
            .filter(|(_, x)| *x == mn)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn positions_of_max(&self) -> Vec<usize> {
        let Some(mx) = self.0.iter().max_by(|a, b| {
            a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
        }) else {
            return Vec::new();
        };
        self.0
            .iter()
            .enumerate()
            .filter(|(_, x)| *x == mx)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn extremes(&self) -> Option<(T, T, usize, usize)>
    where
        T: Clone,
    {
        match (self.position_min(), self.position_max()) {
            (Some(im), Some(ix)) => Some((self.0[im].clone(), self.0[ix].clone(), im, ix)),
            _ => None,
        }
    }
}

impl<T: Copy + Into<f64>> ShiftArray<T> {
    pub fn position_nearest(&self, value: f64) -> Option<usize> {
        self.0
            .iter()
            .copied()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = ((*a).into() - value).abs();
                let db = ((*b).into() - value).abs();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }

    pub fn position_farthest(&self, value: f64) -> Option<usize> {
        self.0
            .iter()
            .copied()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                let da = ((*a).into() - value).abs();
                let db = ((*b).into() - value).abs();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_nth_index() {
        let a = Shift::array(vec!["x", "y", "x", "y", "x"]);
        assert_eq!(a.nth_index(&"x", 0), Some(0));
        assert_eq!(a.nth_index(&"x", 1), Some(2));
        assert_eq!(a.nth_index(&"x", 2), Some(4));
        assert_eq!(a.nth_index(&"x", 3), None);
    }

    #[test]
    fn test_index_ranges() {
        let a = Shift::array(vec![1, 1, 2, 2, 2, 3]);
        assert_eq!(a.index_ranges(), vec![(0, 2), (2, 3), (5, 1)]);
    }

    #[test]
    fn test_position_min_max() {
        let a = Shift::array(vec![3, 1, 4, 1, 5]);
        assert_eq!(a.position_min(), Some(1));
        assert_eq!(a.position_max(), Some(4));
        assert_eq!(a.position_minmax(), Some((1, 4)));
    }

    #[test]
    fn test_positions_of_min_max() {
        let a = Shift::array(vec![2, 1, 3, 1]);
        assert_eq!(a.positions_of_min(), vec![1, 3]);
        assert_eq!(a.positions_of_max(), vec![2]);
    }

    #[test]
    fn test_extremes() {
        let a = Shift::array(vec![3, 1, 4, 1, 5]);
        assert_eq!(a.extremes(), Some((1, 5, 1, 4)));
    }

    #[test]
    fn test_position_nearest_farthest() {
        let a = Shift::array(vec![10, 20, 30, 40]);
        assert_eq!(a.position_nearest(25.0), Some(1));
        assert_eq!(a.position_farthest(25.0), Some(3));
    }
}
