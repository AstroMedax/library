use crate::ShiftArray;

impl<T: Clone> ShiftArray<T> {
    pub fn from_single(item: T) -> Vec<T> {
        vec![item]
    }

    pub fn from_repeat(item: T, n: usize) -> Vec<T> {
        vec![item; n]
    }

    pub fn from_fn<F: FnMut(usize) -> T>(n: usize, mut f: F) -> Vec<T> {
        (0..n).map(&mut f).collect()
    }
}

impl ShiftArray<i64> {
    pub fn from_range(start: i64, end: i64) -> Vec<i64> {
        (start..=end).collect()
    }

    pub fn range_step(start: i64, end: i64, step: i64) -> Vec<i64> {
        if step == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut cur = start;
        if step > 0 {
            while cur <= end {
                out.push(cur);
                cur += step;
            }
        } else {
            while cur >= end {
                out.push(cur);
                cur += step;
            }
        }
        out
    }

    pub fn zeros(n: usize) -> Vec<i64> {
        vec![0; n]
    }

    pub fn ones(n: usize) -> Vec<i64> {
        vec![1; n]
    }
}

impl<T> ShiftArray<T> {
    pub fn flatten<U>(self) -> Vec<U>
    where
        T: IntoIterator<Item = U>,
    {
        self.0.into_iter().flatten().collect()
    }

    pub fn zip_with<I>(self, other: I) -> Vec<(T, I::Item)>
    where
        I: IntoIterator,
    {
        self.0.into_iter().zip(other).collect()
    }
}

impl<T: Clone> ShiftArray<T> {
    pub fn repeat(&self, n: usize) -> Vec<T> {
        let mut v = Vec::with_capacity(self.0.len().saturating_mul(n));
        for _ in 0..n {
            v.extend(self.0.iter().cloned());
        }
        v
    }

    pub fn cycle(&self, n: usize) -> Vec<T> {
        self.repeat(n)
    }

    pub fn chunk(&self, size: usize) -> Vec<Vec<T>> {
        if size == 0 {
            return Vec::new();
        }
        self.0.chunks(size).map(|c| c.to_vec()).collect()
    }

    pub fn windows(&self, size: usize) -> Vec<Vec<T>> {
        if size == 0 || size > self.0.len() {
            return Vec::new();
        }
        self.0.windows(size).map(|w| w.to_vec()).collect()
    }

    pub fn partition_by<F: Fn(&T) -> bool>(&self, pred: F) -> (Vec<T>, Vec<T>) {
        let mut yes = Vec::new();
        let mut no = Vec::new();
        for x in &self.0 {
            if pred(x) {
                yes.push(x.clone());
            } else {
                no.push(x.clone());
            }
        }
        (yes, no)
    }

    pub fn take(&self, n: usize) -> Vec<T> {
        self.0.iter().take(n).cloned().collect()
    }

    pub fn skip(&self, n: usize) -> Vec<T> {
        self.0.iter().skip(n).cloned().collect()
    }

    pub fn take_last(&self, n: usize) -> Vec<T> {
        let len = self.0.len();
        let start = len.saturating_sub(n);
        self.0[start..].to_vec()
    }

    pub fn skip_last(&self, n: usize) -> Vec<T> {
        let len = self.0.len();
        let end = len.saturating_sub(n);
        self.0[..end].to_vec()
    }

    pub fn resize_to(&self, new_len: usize, fill: T) -> Vec<T> {
        let mut v = self.0.clone();
        v.resize(new_len, fill);
        v
    }

    pub fn interleave<I: IntoIterator<Item = T>>(&self, other: I) -> Vec<T> {
        let mut out = Vec::with_capacity(self.0.len() * 2);
        let mut it = other.into_iter();
        for x in &self.0 {
            out.push(x.clone());
            if let Some(y) = it.next() {
                out.push(y);
            }
        }
        out.extend(it);
        out
    }

    pub fn prepend(&self, item: T) -> Vec<T> {
        let mut v = vec![item];
        v.extend(self.0.iter().cloned());
        v
    }

    pub fn append_item(&self, item: T) -> Vec<T> {
        let mut v = self.0.clone();
        v.push(item);
        v
    }

    pub fn reversed(&self) -> Vec<T> {
        let mut v = self.0.clone();
        v.reverse();
        v
    }

    pub fn step_by(&self, n: usize) -> Vec<T> {
        if n == 0 {
            return Vec::new();
        }
        self.0.iter().step_by(n).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shift;

    #[test]
    fn test_from_single() {
        let v: Vec<i32> = ShiftArray::from_single(7);
        assert_eq!(v, vec![7]);
    }

    #[test]
    fn test_from_repeat() {
        let v: Vec<i32> = ShiftArray::from_repeat(3, 4);
        assert_eq!(v, vec![3, 3, 3, 3]);
    }

    #[test]
    fn test_from_fn() {
        let v: Vec<i32> = ShiftArray::from_fn(5, |i| i as i32 * 2);
        assert_eq!(v, vec![0, 2, 4, 6, 8]);
    }

    #[test]
    fn test_from_range() {
        let v: Vec<i64> = ShiftArray::from_range(1, 5);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_range_step() {
        let v: Vec<i64> = ShiftArray::range_step(0, 10, 3);
        assert_eq!(v, vec![0, 3, 6, 9]);
    }

    #[test]
    fn test_zeros_ones() {
        assert_eq!(ShiftArray::zeros(3), vec![0, 0, 0]);
        assert_eq!(ShiftArray::ones(3), vec![1, 1, 1]);
    }

    #[test]
    fn test_flatten() {
        let a = Shift::array(vec![vec![1, 2], vec![3], vec![4, 5]]);
        assert_eq!(a.flatten(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_zip_with() {
        let a = Shift::array(vec![1, 2, 3]);
        assert_eq!(a.zip_with(vec![4, 5, 6]), vec![(1, 4), (2, 5), (3, 6)]);
    }

    #[test]
    fn test_repeat_cycle() {
        let a = Shift::array(vec![1, 2]);
        assert_eq!(a.repeat(2), vec![1, 2, 1, 2]);
        assert_eq!(a.cycle(2), vec![1, 2, 1, 2]);
    }

    #[test]
    fn test_chunk() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        assert_eq!(a.chunk(2), vec![vec![1, 2], vec![3, 4], vec![5]]);
    }

    #[test]
    fn test_windows() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.windows(2), vec![vec![1, 2], vec![2, 3], vec![3, 4]]);
    }

    #[test]
    fn test_partition_by() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        let (evens, odds) = a.partition_by(|x| x % 2 == 0);
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(odds, vec![1, 3, 5]);
    }

    #[test]
    fn test_take_skip() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        assert_eq!(a.take(2), vec![1, 2]);
        assert_eq!(a.skip(2), vec![3, 4, 5]);
        assert_eq!(a.take_last(2), vec![4, 5]);
        assert_eq!(a.skip_last(2), vec![1, 2, 3]);
    }

    #[test]
    fn test_resize_to() {
        let a = Shift::array(vec![1, 2, 3]);
        assert_eq!(a.resize_to(5, 0), vec![1, 2, 3, 0, 0]);
        assert_eq!(a.resize_to(2, 0), vec![1, 2]);
    }

    #[test]
    fn test_interleave() {
        let a = Shift::array(vec![1, 3, 5]);
        assert_eq!(a.interleave(vec![2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_prepend_append() {
        let a = Shift::array(vec![2, 3]);
        assert_eq!(a.prepend(1), vec![1, 2, 3]);
        assert_eq!(a.append_item(4), vec![2, 3, 4]);
    }

    #[test]
    fn test_reversed_step_by() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.reversed(), vec![4, 3, 2, 1]);
        assert_eq!(a.step_by(2), vec![1, 3]);
    }
}
