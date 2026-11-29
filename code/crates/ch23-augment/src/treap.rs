//! 증강 트립(augmented treap).
//!
//! 모든 노드는 부분 트리 크기 `size`와, 사용자가 고른 요약값
//! `agg`를 함께 저장한다. 요약값은 `Measure` 트레이트로 정한다.
//! 증강의 원리: 노드의 추가 필드가 "자기 + 두 자식"만으로
//! O(1)에 다시 계산되면, 회전·분할·병합 뒤에도 그 필드를
//! 공짜로 유지할 수 있다. 기대 높이 O(log n).

use std::cmp::Ordering;

/// 부분 트리 요약값을 정하는 규칙(모노이드).
pub trait Measure<K> {
    /// 요약값의 타입.
    type Agg: Clone;
    /// 빈 트리의 요약값(항등원).
    fn identity() -> Self::Agg;
    /// 키 하나의 요약값.
    fn measure(key: &K) -> Self::Agg;
    /// 결합. 결합법칙을 만족해야 한다.
    fn combine(a: &Self::Agg, b: &Self::Agg) -> Self::Agg;
}

/// 요약값이 필요 없는 경우(순서 통계 트리는 `size`만 쓴다).
pub struct NoAgg;

impl<K> Measure<K> for NoAgg {
    type Agg = ();
    fn identity() {}
    fn measure(_: &K) {}
    fn combine(_: &(), _: &()) {}
}

pub(crate) type Link<K, A> = Option<Box<Node<K, A>>>;

pub(crate) struct Node<K, A> {
    pub(crate) key: K,
    pri: u64,
    pub(crate) size: usize,
    pub(crate) agg: A,
    pub(crate) left: Link<K, A>,
    pub(crate) right: Link<K, A>,
}

/// 키 집합을 저장하는 증강 트립.
pub struct AugTreap<K, M: Measure<K>> {
    pub(crate) root: Link<K, M::Agg>,
    seed: u64,
}

fn size<K, A>(t: &Link<K, A>) -> usize {
    t.as_ref().map_or(0, |n| n.size)
}

impl<K: Ord, M: Measure<K>> AugTreap<K, M> {
    /// 빈 트리.
    pub fn new(seed: u64) -> Self {
        AugTreap {
            root: None,
            seed: seed | 1,
        }
    }

    fn next_pri(&mut self) -> u64 {
        // xorshift64. 우선순위만 무작위면 된다.
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        x
    }

    fn agg_of(t: &Link<K, M::Agg>) -> M::Agg {
        t.as_ref().map_or_else(M::identity, |n| n.agg.clone())
    }

    /// 증강 필드 재계산: 자식 두 개와 자기만 본다. O(1).
    fn pull(n: &mut Node<K, M::Agg>) {
        n.size = 1 + size(&n.left) + size(&n.right);
        let mid = M::combine(&Self::agg_of(&n.left), &M::measure(&n.key));
        n.agg = M::combine(&mid, &Self::agg_of(&n.right));
    }

    /// (키 < k, 키 >= k)로 나눈다. 기대 O(log n).
    fn split(
        t: Link<K, M::Agg>,
        k: &K,
    ) -> (Link<K, M::Agg>, Link<K, M::Agg>) {
        match t {
            None => (None, None),
            Some(mut n) => {
                if n.key < *k {
                    let (a, b) = Self::split(n.right.take(), k);
                    n.right = a;
                    Self::pull(&mut n);
                    (Some(n), b)
                } else {
                    let (a, b) = Self::split(n.left.take(), k);
                    n.left = b;
                    Self::pull(&mut n);
                    (a, Some(n))
                }
            }
        }
    }

    /// a의 모든 키 < b의 모든 키일 때 잇는다. 기대 O(log n).
    fn merge(a: Link<K, M::Agg>, b: Link<K, M::Agg>) -> Link<K, M::Agg> {
        match (a, b) {
            (None, t) | (t, None) => t,
            (Some(mut x), Some(mut y)) => {
                if x.pri > y.pri {
                    x.right = Self::merge(x.right.take(), Some(y));
                    Self::pull(&mut x);
                    Some(x)
                } else {
                    y.left = Self::merge(Some(x), y.left.take());
                    Self::pull(&mut y);
                    Some(y)
                }
            }
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        size(&self.root)
    }

    /// 비었는지. O(1).
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// 전체 요약값. O(1).
    pub fn total(&self) -> M::Agg {
        Self::agg_of(&self.root)
    }

    /// 포함 여부. 기대 O(log n).
    pub fn contains(&self, k: &K) -> bool {
        let mut t = &self.root;
        while let Some(n) = t {
            match k.cmp(&n.key) {
                Ordering::Less => t = &n.left,
                Ordering::Greater => t = &n.right,
                Ordering::Equal => return true,
            }
        }
        false
    }

    /// 삽입. 새 키면 true. 기대 O(log n).
    pub fn insert(&mut self, k: K) -> bool {
        if self.contains(&k) {
            return false;
        }
        let pri = self.next_pri();
        let agg = M::measure(&k);
        let (a, b) = Self::split(self.root.take(), &k);
        let node = Box::new(Node {
            key: k,
            pri,
            size: 1,
            agg,
            left: None,
            right: None,
        });
        self.root = Self::merge(Self::merge(a, Some(node)), b);
        true
    }

    /// 삭제. 있었으면 true. 기대 O(log n).
    pub fn remove(&mut self, k: &K) -> bool {
        if !self.contains(k) {
            return false;
        }
        let (a, rest) = Self::split(self.root.take(), k);
        // rest의 맨 왼쪽이 k다. 그 노드만 떼어 낸다.
        let rest = Self::drop_min(rest);
        self.root = Self::merge(a, rest);
        true
    }

    fn drop_min(t: Link<K, M::Agg>) -> Link<K, M::Agg> {
        let mut n = t?;
        if n.left.is_none() {
            return n.right.take();
        }
        n.left = Self::drop_min(n.left.take());
        Self::pull(&mut n);
        Some(n)
    }

    /// 0부터 센 i번째로 작은 키(OS-SELECT). 기대 O(log n).
    pub fn select(&self, mut i: usize) -> Option<&K> {
        let mut t = &self.root;
        while let Some(n) = t {
            let ls = size(&n.left);
            match i.cmp(&ls) {
                Ordering::Less => t = &n.left,
                Ordering::Equal => return Some(&n.key),
                Ordering::Greater => {
                    i -= ls + 1;
                    t = &n.right;
                }
            }
        }
        None
    }

    /// k보다 작은 키의 수(OS-RANK). 기대 O(log n).
    pub fn rank(&self, k: &K) -> usize {
        let mut r = 0;
        let mut t = &self.root;
        while let Some(n) = t {
            if n.key < *k {
                r += size(&n.left) + 1;
                t = &n.right;
            } else {
                t = &n.left;
            }
        }
        r
    }

    /// lo 이상 hi 미만 키의 수. 기대 O(log n).
    pub fn count_range(&self, lo: &K, hi: &K) -> usize {
        self.rank(hi).saturating_sub(self.rank(lo))
    }

    /// 중위 순회로 키를 모은다. O(n).
    pub fn keys(&self) -> Vec<&K> {
        fn walk<'a, K, A>(t: &'a Link<K, A>, out: &mut Vec<&'a K>) {
            if let Some(n) = t {
                walk(&n.left, out);
                out.push(&n.key);
                walk(&n.right, out);
            }
        }
        let mut out = Vec::with_capacity(self.len());
        walk(&self.root, &mut out);
        out
    }

    /// 트리 높이(실험용). O(n).
    pub fn height(&self) -> usize {
        fn h<K, A>(t: &Link<K, A>) -> usize {
            t.as_ref().map_or(0, |n| 1 + h(&n.left).max(h(&n.right)))
        }
        h(&self.root)
    }
}

/// 순서 통계 트리: 크기 필드만 쓰는 증강 트립.
pub type OrderStatTree<K> = AugTreap<K, NoAgg>;

/// 예시 증강: 부분 트리 키의 합.
pub struct SumAgg;

impl Measure<i64> for SumAgg {
    type Agg = i64;
    fn identity() -> i64 {
        0
    }
    fn measure(k: &i64) -> i64 {
        *k
    }
    fn combine(a: &i64, b: &i64) -> i64 {
        a + b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 =
                self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn empty_tree() {
        let t: OrderStatTree<i32> = AugTreap::new(1);
        assert_eq!(t.len(), 0);
        assert_eq!(t.select(0), None);
        assert_eq!(t.rank(&5), 0);
        assert_eq!(t.height(), 0);
    }

    #[test]
    fn random_ops_match_btreeset() {
        let mut g = Lcg(99);
        let mut t: AugTreap<i64, SumAgg> = AugTreap::new(5);
        let mut s = BTreeSet::new();
        for _ in 0..20_000 {
            let k = g.next(1000) as i64 - 500;
            match g.next(4) {
                0 | 1 => assert_eq!(t.insert(k), s.insert(k)),
                2 => assert_eq!(t.remove(&k), s.remove(&k)),
                _ => {
                    assert_eq!(t.rank(&k), s.range(..k).count());
                    let i = g.next(s.len() as u64 + 1) as usize;
                    assert_eq!(t.select(i), s.iter().nth(i));
                    let hi = k + g.next(100) as i64;
                    assert_eq!(
                        t.count_range(&k, &hi),
                        s.range(k..hi).count()
                    );
                }
            }
            assert_eq!(t.len(), s.len());
        }
        assert_eq!(t.total(), s.iter().sum::<i64>());
        assert!(t.keys().into_iter().eq(s.iter()));
    }

    #[test]
    fn sorted_insert_stays_shallow() {
        let mut t: OrderStatTree<u32> = AugTreap::new(7);
        for i in 0..100_000 {
            t.insert(i);
        }
        // 정렬된 입력에도 기대 높이 O(log n): 2.99 log2 n ≈ 50 근처.
        assert!(t.height() < 80, "{}", t.height());
        assert_eq!(t.select(12_345), Some(&12_345));
    }
}
