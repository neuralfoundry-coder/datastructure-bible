//! 집합 ADT: 인터페이스 하나, 구현 둘.

/// 집합(set) 추상 자료형.
///
/// 명세: 같은 원소는 한 번만 들어 있다. `insert`는 새로 넣었을
/// 때 `true`, `remove`는 실제로 지웠을 때 `true`를 돌려준다.
pub trait Set<T> {
    /// 빈 집합을 만든다.
    fn new() -> Self;
    /// 원소를 넣는다.
    fn insert(&mut self, x: T) -> bool;
    /// 원소를 지운다.
    fn remove(&mut self, x: &T) -> bool;
    /// 원소가 있는지 묻는다.
    fn contains(&self, x: &T) -> bool;
    /// 원소 개수.
    fn len(&self) -> usize;
    /// 비었는지.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 정렬하지 않은 `Vec`으로 표현한 집합.
///
/// 표현 불변식: `items`에 중복이 없다.
/// 비용: `insert`·`remove`·`contains` 모두 O(n).
#[derive(Debug, Default, Clone)]
pub struct UnsortedVecSet<T> {
    items: Vec<T>,
}

impl<T: PartialEq> Set<T> for UnsortedVecSet<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }
    fn insert(&mut self, x: T) -> bool {
        if self.items.contains(&x) {
            return false;
        }
        self.items.push(x);
        true
    }
    fn remove(&mut self, x: &T) -> bool {
        match self.items.iter().position(|y| y == x) {
            Some(i) => {
                // 순서는 명세에 없으므로 O(1) swap_remove를 쓴다.
                self.items.swap_remove(i);
                true
            }
            None => false,
        }
    }
    fn contains(&self, x: &T) -> bool {
        self.items.contains(x)
    }
    fn len(&self) -> usize {
        self.items.len()
    }
}

/// 정렬된 `Vec`으로 표현한 집합.
///
/// 표현 불변식: `items`가 엄격히 증가한다(중복 없음 포함).
/// 비용: `contains` O(log n), `insert`·`remove` O(n)(이동 비용).
#[derive(Debug, Default, Clone)]
pub struct SortedVecSet<T> {
    items: Vec<T>,
}

impl<T: Ord> SortedVecSet<T> {
    /// 표현 불변식을 검사한다. 테스트와 디버그 빌드용. O(n).
    pub fn check_rep(&self) -> bool {
        self.items.windows(2).all(|w| w[0] < w[1])
    }

    /// 오름차순 반복자. 표현을 드러내지 않고 순서를 제공한다.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }
}

impl<T: Ord> Set<T> for SortedVecSet<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }
    fn insert(&mut self, x: T) -> bool {
        match self.items.binary_search(&x) {
            Ok(_) => false,
            Err(i) => {
                self.items.insert(i, x);
                debug_assert!(self.check_rep());
                true
            }
        }
    }
    fn remove(&mut self, x: &T) -> bool {
        match self.items.binary_search(x) {
            Ok(i) => {
                self.items.remove(i);
                true
            }
            Err(_) => false,
        }
    }
    fn contains(&self, x: &T) -> bool {
        self.items.binary_search(x).is_ok()
    }
    fn len(&self) -> usize {
        self.items.len()
    }
}

/// 구현을 몰라도 쓸 수 있는 제네릭 함수: 중복 개수 세기.
/// 비용은 구현에 따라 달라진다(정렬 Vec이면 O(n^2) 이동 포함).
pub fn count_distinct<T, S: Set<T>>(
    xs: impl IntoIterator<Item = T>,
) -> usize {
    let mut s = S::new();
    for x in xs {
        s.insert(x);
    }
    s.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::BTreeSet;

    fn agrees_with_btreeset<S: Set<u64>>(seed: u64) {
        let mut rng = XorShift(seed);
        let mut mine = S::new();
        let mut model = BTreeSet::new();
        for _ in 0..5_000 {
            let x = rng.below(200);
            match rng.below(3) {
                0 => assert_eq!(mine.insert(x), model.insert(x)),
                1 => assert_eq!(mine.remove(&x), model.remove(&x)),
                _ => assert_eq!(mine.contains(&x), model.contains(&x)),
            }
            assert_eq!(mine.len(), model.len());
        }
    }

    #[test]
    fn unsorted_matches_model() {
        agrees_with_btreeset::<UnsortedVecSet<u64>>(0x9e37_79b9);
    }

    #[test]
    fn sorted_matches_model() {
        agrees_with_btreeset::<SortedVecSet<u64>>(0xdead_beef);
    }

    #[test]
    fn empty_and_duplicates() {
        let mut s: SortedVecSet<i32> = Set::new();
        assert!(s.is_empty());
        assert!(!s.remove(&1));
        assert!(s.insert(1));
        assert!(!s.insert(1));
        assert_eq!(s.len(), 1);
        assert!(s.check_rep());
    }

    #[test]
    fn sorted_iter_is_ordered() {
        let mut s: SortedVecSet<i32> = Set::new();
        for x in [5, 1, 4, 1, 3] {
            s.insert(x);
        }
        let v: Vec<_> = s.iter().copied().collect();
        assert_eq!(v, vec![1, 3, 4, 5]);
    }

    #[test]
    fn generic_function_same_answer() {
        let xs = vec![3, 1, 3, 2, 1, 9];
        let a = count_distinct::<_, UnsortedVecSet<_>>(xs.clone());
        let b = count_distinct::<_, SortedVecSet<_>>(xs);
        assert_eq!(a, 4);
        assert_eq!(a, b);
    }
}
