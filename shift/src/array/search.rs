use crate::ShiftArray;

impl<T: PartialEq> ShiftArray<T> {
    pub fn index_of(&self, item: &T) -> Option<usize> {
        self.0.iter().position(|x| x == item)
    }

    pub fn last_index_of(&self, item: &T) -> Option<usize> {
        self.0.iter().rposition(|x| x == item)
    }

    pub fn positions_of(&self, item: &T) -> Vec<usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, x)| *x == item)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn count_of(&self, item: &T) -> usize {
        self.0.iter().filter(|x| *x == item).count()
    }

    pub fn find_any(&self, items: &[T]) -> Option<usize> {
        self.0.iter().position(|x| items.contains(x))
    }

    pub fn adjacent_find(&self) -> Option<usize> {
        self.0.windows(2).position(|w| w[0] == w[1])
    }

    pub fn is_palindrome(&self) -> bool {
        let n = self.0.len();
        (0..n / 2).all(|i| self.0[i] == self.0[n - 1 - i])
    }

    pub fn is_subsequence(&self, sub: &[T]) -> bool {
        if sub.is_empty() {
            return true;
        }
        let mut it = self.0.iter();
        for s in sub {
            match it.find(|x| *x == s) {
                Some(_) => {}
                None => return false,
            }
        }
        true
    }

    pub fn index_of_subsequence(&self, sub: &[T]) -> Option<usize> {
        if sub.is_empty() {
            return Some(0);
        }
        if sub.len() > self.0.len() {
            return None;
        }
        self.0.windows(sub.len()).position(|w| w == sub)
    }

    pub fn count_equals(&self, other: &[T]) -> usize {
        self.0.iter().zip(other.iter()).filter(|(a, b)| a == b).count()
    }

    pub fn starts_with_slice(&self, prefix: &[T]) -> bool {
        prefix.len() <= self.0.len() && self.0[..prefix.len()] == *prefix
    }

    pub fn ends_with_slice(&self, suffix: &[T]) -> bool {
        suffix.len() <= self.0.len() && self.0[self.0.len() - suffix.len()..] == *suffix
    }
}

impl<T> ShiftArray<T> {
    pub fn any<F: Fn(&T) -> bool>(&self, f: F) -> bool {
        self.0.iter().any(f)
    }

    pub fn all<F: Fn(&T) -> bool>(&self, f: F) -> bool {
        self.0.iter().all(f)
    }

    pub fn none<F: Fn(&T) -> bool>(&self, f: F) -> bool {
        self.0.iter().all(|x| !f(x))
    }

    pub fn find_by<F: Fn(&T) -> bool>(&self, f: F) -> Option<usize> {
        self.0.iter().position(f)
    }

    pub fn rfind_by<F: Fn(&T) -> bool>(&self, f: F) -> Option<usize> {
        self.0.iter().rposition(f)
    }

    pub fn find_all_by<F: Fn(&T) -> bool>(&self, f: F) -> Vec<usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, x)| f(x))
            .map(|(i, _)| i)
            .collect()
    }
}

impl<T: Ord + Clone> ShiftArray<T> {
    pub fn sorted(&self) -> Vec<T> {
        let mut v = self.0.clone();
        v.sort();
        v
    }

    pub fn sorted_desc(&self) -> Vec<T> {
        let mut v = self.0.clone();
        v.sort_by(|a, b| b.cmp(a));
        v
    }

    pub fn binary_search(&self, item: &T) -> Option<usize> {
        self.0.binary_search(item).ok()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_index_of() {
        let a = Shift::array(vec![1, 2, 3, 2]);
        assert_eq!(a.index_of(&2), Some(1));
        assert_eq!(a.last_index_of(&2), Some(3));
        assert_eq!(a.index_of(&9), None);
    }

    #[test]
    fn test_positions_of() {
        let a = Shift::array(vec!["a", "b", "a", "c", "a"]);
        assert_eq!(a.positions_of(&"a"), vec![0, 2, 4]);
        assert_eq!(a.count_of(&"a"), 3);
    }

    #[test]
    fn test_find_any() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.find_any(&[8, 3]), Some(2));
        assert_eq!(a.find_any(&[8, 9]), None);
    }

    #[test]
    fn test_adjacent_find() {
        let a = Shift::array(vec![1, 2, 2, 3]);
        assert_eq!(a.adjacent_find(), Some(1));
        let b = Shift::array(vec![1, 2, 3]);
        assert_eq!(b.adjacent_find(), None);
    }

    #[test]
    fn test_is_palindrome() {
        assert!(Shift::array(vec![1, 2, 3, 2, 1]).is_palindrome());
        assert!(!Shift::array(vec![1, 2, 3]).is_palindrome());
    }

    #[test]
    fn test_is_subsequence() {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        assert!(a.is_subsequence(&[1, 3, 5]));
        assert!(!a.is_subsequence(&[1, 5, 3]));
    }

    #[test]
    fn test_index_of_subsequence() {
        let a = Shift::array(vec![1, 2, 3, 4, 1, 2]);
        assert_eq!(a.index_of_subsequence(&[1, 2]), Some(0));
        assert_eq!(a.index_of_subsequence(&[4, 1]), Some(3));
        assert_eq!(a.index_of_subsequence(&[9]), None);
    }

    #[test]
    fn test_count_equals() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.count_equals(&[1, 9, 3, 9]), 2);
    }

    #[test]
    fn test_starts_ends_slice() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert!(a.starts_with_slice(&[1, 2]));
        assert!(a.ends_with_slice(&[3, 4]));
        assert!(!a.starts_with_slice(&[2, 3]));
    }

    #[test]
    fn test_predicate_search() {
        let a = Shift::array(vec![1, 3, 5, 7]);
        assert!(a.any(|x| *x > 6));
        assert!(a.all(|x| *x % 2 == 1));
        assert!(a.none(|x| *x == 2));
        assert_eq!(a.find_by(|x| *x > 4), Some(2));
        assert_eq!(a.rfind_by(|x| *x > 4), Some(3));
        assert_eq!(a.find_all_by(|x| *x > 4), vec![2, 3]);
    }

    #[test]
    fn test_sorted() {
        let a = Shift::array(vec![3, 1, 2]);
        assert_eq!(a.sorted(), vec![1, 2, 3]);
        assert_eq!(a.sorted_desc(), vec![3, 2, 1]);
        assert_eq!(a.sorted(), vec![1, 2, 3]);
    }

    #[test]
    fn test_binary_search() {
        let a = Shift::array(vec![1, 3, 5, 7, 9]);
        assert_eq!(a.binary_search(&5), Some(2));
        assert_eq!(a.binary_search(&8), None);
    }
}
