use crate::ShiftArray;

impl<T: Clone + PartialEq> ShiftArray<T> {
    pub fn unique(&self) -> Vec<T> {
        let mut out = Vec::new();
        for x in &self.0 {
            if !out.contains(x) {
                out.push(x.clone());
            }
        }
        out
    }

    pub fn dedup(&self) -> Vec<T> {
        let mut out = Vec::new();
        for x in &self.0 {
            if out.last() != Some(x) {
                out.push(x.clone());
            }
        }
        out
    }

    pub fn duplicates(&self) -> Vec<T> {
        self.frequencies()
            .into_iter()
            .filter(|(_, c)| *c > 1)
            .map(|(v, _)| v)
            .collect()
    }

    pub fn unique_count(&self) -> usize {
        self.unique().len()
    }

    pub fn contains(&self, item: &T) -> bool {
        self.0.contains(item)
    }

    pub fn contains_any(&self, items: &[T]) -> bool {
        items.iter().any(|i| self.0.contains(i))
    }

    pub fn contains_all(&self, items: &[T]) -> bool {
        items.iter().all(|i| self.0.contains(i))
    }

    pub fn contains_none(&self, items: &[T]) -> bool {
        items.iter().all(|i| !self.0.contains(i))
    }

    pub fn union(&self, other: &[T]) -> Vec<T> {
        let mut out = self.unique();
        for x in other {
            if !out.contains(x) {
                out.push(x.clone());
            }
        }
        out
    }

    pub fn intersection(&self, other: &[T]) -> Vec<T> {
        let mut out = Vec::new();
        for x in self.unique() {
            if other.contains(&x) && !out.contains(&x) {
                out.push(x);
            }
        }
        out
    }

    pub fn difference(&self, other: &[T]) -> Vec<T> {
        self.unique().into_iter().filter(|x| !other.contains(x)).collect()
    }

    pub fn symmetric_difference(&self, other: &[T]) -> Vec<T> {
        let mut out = self.difference(other);
        for x in other {
            if !self.0.contains(x) && !out.contains(x) {
                out.push(x.clone());
            }
        }
        out
    }

    pub fn xor(&self, other: &[T]) -> Vec<T> {
        self.symmetric_difference(other)
    }

    pub fn is_subset(&self, other: &[T]) -> bool {
        self.0.iter().all(|x| other.contains(x))
    }

    pub fn is_superset(&self, other: &[T]) -> bool {
        other.iter().all(|x| self.0.contains(x))
    }

    pub fn is_disjoint(&self, other: &[T]) -> bool {
        !self.0.iter().any(|x| other.contains(x))
    }

    pub fn common_count(&self, other: &[T]) -> usize {
        self.unique().iter().filter(|x| other.contains(x)).count()
    }

    pub fn missing(&self, other: &[T]) -> Vec<T> {
        other
            .iter()
            .filter(|x| !self.0.contains(x))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::Shift;

    #[test]
    fn test_unique() {
        let a = Shift::array(vec![1, 2, 2, 3, 1, 3]);
        assert_eq!(a.unique(), vec![1, 2, 3]);
    }

    #[test]
    fn test_dedup() {
        let a = Shift::array(vec![1, 1, 2, 2, 2, 1]);
        assert_eq!(a.dedup(), vec![1, 2, 1]);
    }

    #[test]
    fn test_duplicates() {
        let a = Shift::array(vec![1, 2, 2, 3, 3, 3]);
        assert_eq!(a.duplicates(), vec![2, 3]);
    }

    #[test]
    fn test_unique_count() {
        let a = Shift::array(vec![1, 1, 2, 3, 3]);
        assert_eq!(a.unique_count(), 3);
    }

    #[test]
    fn test_contains_variants() {
        let a = Shift::array(vec![1, 2, 3]);
        assert!(a.contains(&2));
        assert!(!a.contains(&9));
        assert!(a.contains_any(&[8, 3]));
        assert!(a.contains_all(&[1, 3]));
        assert!(a.contains_none(&[7, 8]));
        assert!(!a.contains_all(&[1, 9]));
    }

    #[test]
    fn test_union() {
        let a = Shift::array(vec![1, 2, 3]);
        assert_eq!(a.union(&[3, 4, 5]), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_intersection() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.intersection(&[2, 4, 6]), vec![2, 4]);
    }

    #[test]
    fn test_difference() {
        let a = Shift::array(vec![1, 2, 3, 4]);
        assert_eq!(a.difference(&[2, 4]), vec![1, 3]);
    }

    #[test]
    fn test_symmetric_difference() {
        let a = Shift::array(vec![1, 2, 3]);
        assert_eq!(a.symmetric_difference(&[3, 4, 5]), vec![1, 2, 4, 5]);
        assert_eq!(a.xor(&[3, 4, 5]), vec![1, 2, 4, 5]);
    }

    #[test]
    fn test_subset_superset() {
        let a = Shift::array(vec![1, 2, 3]);
        assert!(a.is_subset(&[1, 2, 3, 4]));
        assert!(a.is_superset(&[2]));
        assert!(!a.is_subset(&[1, 2]));
    }

    #[test]
    fn test_is_disjoint() {
        let a = Shift::array(vec![1, 2]);
        assert!(a.is_disjoint(&[3, 4]));
        assert!(!a.is_disjoint(&[2, 5]));
    }

    #[test]
    fn test_common_count() {
        let a = Shift::array(vec![1, 2, 2, 3]);
        assert_eq!(a.common_count(&[2, 3, 3, 9]), 2);
    }

    #[test]
    fn test_missing() {
        let a = Shift::array(vec![1, 2]);
        assert_eq!(a.missing(&[2, 3, 4]), vec![3, 4]);
    }
}
