//! 높이 필드를 저장하는 AVL 맵.
//!
//! 불변식: 모든 노드에서 |높이(왼쪽) - 높이(오른쪽)| <= 1.
//! 높이가 O(log n)이므로 재귀 깊이도 O(log n)이라 재귀로 짠다.
use std::cmp::Ordering;

type Link<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
pub struct Node<K, V> {
    pub key: K,
    pub val: V,
    /// 잎 노드의 높이는 1, 빈 링크는 0 으로 센다.
    height: i32,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// 회전 횟수 통계(실험·테스트용).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Stats {
    pub single: u64,
    pub double: u64,
}

#[derive(Debug, Default)]
pub struct Avl<K, V> {
    root: Link<K, V>,
    len: usize,
    pub stats: Stats,
}

fn h<K, V>(l: &Link<K, V>) -> i32 {
    l.as_ref().map_or(0, |n| n.height)
}

impl<K, V> Node<K, V> {
    fn fix_height(&mut self) {
        self.height = 1 + h(&self.left).max(h(&self.right));
    }
    /// 균형 인수 = 왼쪽 높이 - 오른쪽 높이.
    fn balance(&self) -> i32 {
        h(&self.left) - h(&self.right)
    }
}

/// 오른쪽 회전. y 의 왼쪽 자식 x 가 위로 올라간다. O(1).
///
/// ```text
///       y            x
///      / \          / \
///     x   C   =>   A   y
///    / \              / \
///   A   B            B   C
/// ```
fn rotate_right<K, V>(mut y: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let mut x = y.left.take().expect("왼쪽 자식이 있어야 한다");
    y.left = x.right.take();
    y.fix_height();
    x.right = Some(y);
    x.fix_height();
    x
}

/// 왼쪽 회전(오른쪽 회전의 거울상). O(1).
fn rotate_left<K, V>(mut x: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let mut y = x.right.take().expect("오른쪽 자식이 있어야 한다");
    x.right = y.left.take();
    x.fix_height();
    y.left = Some(x);
    y.fix_height();
    y
}

/// 높이를 고치고, 균형 인수가 ±2 이면 네 경우 중 하나로 회전한다.
fn rebalance<K, V>(
    mut n: Box<Node<K, V>>,
    st: &mut Stats,
) -> Box<Node<K, V>> {
    n.fix_height();
    let b = n.balance();
    if b > 1 {
        // 왼쪽이 무겁다: LL 또는 LR
        if n.left.as_ref().unwrap().balance() < 0 {
            n.left = Some(rotate_left(n.left.take().unwrap())); // LR
            st.double += 1;
        } else {
            st.single += 1; // LL
        }
        return rotate_right(n);
    }
    if b < -1 {
        // 오른쪽이 무겁다: RR 또는 RL
        if n.right.as_ref().unwrap().balance() > 0 {
            n.right = Some(rotate_right(n.right.take().unwrap())); // RL
            st.double += 1;
        } else {
            st.single += 1; // RR
        }
        return rotate_left(n);
    }
    n
}

impl<K: Ord, V> Avl<K, V> {
    pub fn new() -> Self {
        Avl {
            root: None,
            len: 0,
            stats: Stats::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 높이(빈 트리 0, 노드 하나 1). O(1).
    pub fn height(&self) -> i32 {
        h(&self.root)
    }

    /// 탐색. O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            cur = match key.cmp(&n.key) {
                Ordering::Less => n.left.as_deref(),
                Ordering::Greater => n.right.as_deref(),
                Ordering::Equal => return Some(&n.val),
            };
        }
        None
    }

    /// 삽입. 같은 키면 값을 바꾸고 옛 값을 준다. O(log n),
    /// 회전은 많아야 한 번(단일 또는 이중).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let mut old = None;
        let root = self.root.take();
        self.root =
            Some(Self::ins(root, key, val, &mut old, &mut self.stats));
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn ins(
        link: Link<K, V>,
        key: K,
        val: V,
        old: &mut Option<V>,
        st: &mut Stats,
    ) -> Box<Node<K, V>> {
        let mut n = match link {
            None => {
                return Box::new(Node {
                    key,
                    val,
                    height: 1,
                    left: None,
                    right: None,
                })
            }
            Some(n) => n,
        };
        match key.cmp(&n.key) {
            Ordering::Less => {
                n.left = Some(Self::ins(n.left.take(), key, val, old, st))
            }
            Ordering::Greater => {
                n.right = Some(Self::ins(n.right.take(), key, val, old, st))
            }
            Ordering::Equal => {
                *old = Some(std::mem::replace(&mut n.val, val));
                return n;
            }
        }
        rebalance(n, st)
    }

    /// 삭제. O(log n), 회전은 경로 위에서 O(log n)번까지 일어날 수 있다.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let mut out = None;
        let root = self.root.take();
        self.root = Self::del(root, key, &mut out, &mut self.stats);
        if out.is_some() {
            self.len -= 1;
        }
        out
    }

    fn del(
        link: Link<K, V>,
        key: &K,
        out: &mut Option<V>,
        st: &mut Stats,
    ) -> Link<K, V> {
        let mut n = link?;
        match key.cmp(&n.key) {
            Ordering::Less => {
                n.left = Self::del(n.left.take(), key, out, st)
            }
            Ordering::Greater => {
                n.right = Self::del(n.right.take(), key, out, st)
            }
            Ordering::Equal => {
                let (l, r) = (n.left.take(), n.right.take());
                *out = Some(n.val);
                return match (l, r) {
                    (None, r) => r,
                    (l, None) => l,
                    (l, Some(r)) => {
                        // 오른쪽 부분트리의 최솟값(중위 후속자)을 올린다.
                        let (mut m, rest) = Self::pop_min(r, st);
                        m.left = l;
                        m.right = rest;
                        Some(rebalance(m, st))
                    }
                };
            }
        }
        Some(rebalance(n, st))
    }

    /// 최솟값 노드를 떼어 내고, 남은 부분트리를 재균형해 돌려준다.
    fn pop_min(
        mut n: Box<Node<K, V>>,
        st: &mut Stats,
    ) -> (Box<Node<K, V>>, Link<K, V>) {
        match n.left.take() {
            None => {
                let rest = n.right.take();
                (n, rest)
            }
            Some(l) => {
                let (m, rest) = Self::pop_min(l, st);
                n.left = rest;
                (m, Some(rebalance(n, st)))
            }
        }
    }

    /// 중위 순서 키 목록. O(n).
    pub fn keys(&self) -> Vec<&K> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = Vec::new();
        let mut cur = self.root.as_deref();
        while cur.is_some() || !stack.is_empty() {
            while let Some(n) = cur {
                stack.push(n);
                cur = n.left.as_deref();
            }
            let n = stack.pop().unwrap();
            out.push(&n.key);
            cur = n.right.as_deref();
        }
        out
    }

    /// 모든 불변식(순서, 저장 높이, 균형)을 검사한다. O(n).
    pub fn check(&self) -> Result<(), String> {
        fn go<K: Ord, V>(
            l: &Link<K, V>,
            lo: Option<&K>,
            hi: Option<&K>,
        ) -> Result<i32, String> {
            let Some(n) = l else { return Ok(0) };
            if lo.is_some_and(|lo| n.key <= *lo)
                || hi.is_some_and(|hi| n.key >= *hi)
            {
                return Err("순서 위반".into());
            }
            let a = go(&n.left, lo, Some(&n.key))?;
            let b = go(&n.right, Some(&n.key), hi)?;
            if (a - b).abs() > 1 {
                return Err(format!("균형 위반 {a} vs {b}"));
            }
            if n.height != 1 + a.max(b) {
                return Err("높이 필드 불일치".into());
            }
            Ok(n.height)
        }
        go(&self.root, None, None).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::BTreeMap;

    #[test]
    fn four_rotation_cases() {
        // LL, RR, LR, RL 각각 세 번째 삽입에서 한 번 회전한다.
        for (seq, single, double) in [
            ([3, 2, 1], 1, 0),
            ([1, 2, 3], 1, 0),
            ([3, 1, 2], 0, 1),
            ([1, 3, 2], 0, 1),
        ] {
            let mut t = Avl::new();
            for k in seq {
                t.insert(k, ());
            }
            assert_eq!(t.stats, Stats { single, double });
            assert_eq!(t.height(), 2);
            assert_eq!(t.keys(), vec![&1, &2, &3]);
        }
    }

    #[test]
    fn sorted_insert_stays_logarithmic() {
        let mut t = Avl::new();
        let n = 1 << 16;
        for k in 0..n {
            t.insert(k, ());
        }
        // 정렬 입력이면 완전 이진 트리가 되어 높이가 정확히 17 이다.
        assert_eq!(t.height(), 17);
        t.check().unwrap();
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = XorShift(0xa5a5_1234);
        for round in 0..30 {
            let mut t = Avl::new();
            let mut m = BTreeMap::new();
            let span = 8 + round * 40;
            for step in 0..4000 {
                let k = rng.below(span) as u32;
                if rng.below(3) < 2 {
                    assert_eq!(t.insert(k, step), m.insert(k, step));
                } else {
                    assert_eq!(t.remove(&k), m.remove(&k));
                }
                if step % 97 == 0 {
                    t.check().unwrap();
                }
                assert_eq!(t.get(&k), m.get(&k));
                assert_eq!(t.len(), m.len());
            }
            t.check().unwrap();
            let a: Vec<_> = t.keys();
            let b: Vec<_> = m.keys().collect();
            assert_eq!(a, b);
            // 높이 상한 1.4405 log2(n + 2) - 0.3277
            let n = t.len() as f64;
            let bound = 1.4405 * (n + 2.0).log2() - 0.3277;
            assert!(t.height() as f64 <= bound + 1e-9);
        }
    }

    #[test]
    fn remove_everything() {
        let mut t = Avl::new();
        for k in 0..1000 {
            t.insert(k, k);
        }
        for k in (0..1000).rev().step_by(2) {
            assert_eq!(t.remove(&k), Some(k));
        }
        for k in (0..1000).step_by(2) {
            assert_eq!(t.remove(&k), Some(k));
        }
        assert!(t.is_empty());
        assert_eq!(t.height(), 0);
    }
}
