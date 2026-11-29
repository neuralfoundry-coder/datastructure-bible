//! `Option<Box<Node>>` 링크로 만든 이진 탐색 트리(맵).
//!
//! 모든 연산은 반복문으로 구현해 퇴화한 트리(깊이 n)에서도
//! 호출 스택이 넘치지 않는다. h는 트리 높이다.
use std::cmp::Ordering;

type Link<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
struct Node<K, V> {
    key: K,
    val: V,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// 정렬된 키–값 맵. 불변식: 각 노드의 왼쪽 키 < 노드 키 < 오른쪽 키.
#[derive(Debug)]
pub struct Bst<K, V> {
    root: Link<K, V>,
    len: usize,
}

impl<K: Ord, V> Default for Bst<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> Bst<K, V> {
    pub fn new() -> Self {
        Bst { root: None, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 탐색. O(h).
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

    /// 삽입. 같은 키가 있으면 값을 바꾸고 옛 값을 돌려준다. O(h).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let mut slot = &mut self.root;
        // 빈 자리(None)를 가리키는 &mut 를 따라 내려간다.
        while let Some(n) = slot {
            match key.cmp(&n.key) {
                Ordering::Less => slot = &mut n.left,
                Ordering::Greater => slot = &mut n.right,
                Ordering::Equal => {
                    return Some(std::mem::replace(&mut n.val, val));
                }
            }
        }
        *slot = Some(Box::new(Node {
            key,
            val,
            left: None,
            right: None,
        }));
        self.len += 1;
        None
    }

    /// 삭제(Hibbard 방식). 자식이 둘이면 중위 후속자를 끌어온다. O(h).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let mut slot = &mut self.root;
        loop {
            let n = slot.as_mut()?;
            match key.cmp(&n.key) {
                Ordering::Less => slot = &mut slot.as_mut().unwrap().left,
                Ordering::Greater => {
                    slot = &mut slot.as_mut().unwrap().right
                }
                Ordering::Equal => break,
            }
        }
        let mut node = slot.take().unwrap();
        *slot = match (node.left.take(), node.right.take()) {
            (None, None) => None,
            (Some(l), None) => Some(l),
            (None, Some(r)) => Some(r),
            (Some(l), Some(r)) => {
                let (mut succ, rest) = Self::take_min(r);
                succ.left = Some(l);
                succ.right = rest;
                Some(succ)
            }
        };
        self.len -= 1;
        Some(node.val)
    }

    /// 부분트리에서 최솟값 노드를 떼어 내고 (최솟값, 나머지)를 준다.
    fn take_min(mut t: Box<Node<K, V>>) -> (Box<Node<K, V>>, Link<K, V>) {
        if t.left.is_none() {
            let rest = t.right.take();
            return (t, rest);
        }
        let mut parent = &mut t;
        while parent.left.as_ref().unwrap().left.is_some() {
            parent = parent.left.as_mut().unwrap();
        }
        let mut min = parent.left.take().unwrap();
        parent.left = min.right.take();
        (min, Some(t))
    }

    /// 가장 작은 키. O(h).
    pub fn min(&self) -> Option<&K> {
        let mut n = self.root.as_deref()?;
        while let Some(l) = n.left.as_deref() {
            n = l;
        }
        Some(&n.key)
    }

    /// 가장 큰 키. O(h).
    pub fn max(&self) -> Option<&K> {
        let mut n = self.root.as_deref()?;
        while let Some(r) = n.right.as_deref() {
            n = r;
        }
        Some(&n.key)
    }

    /// 중위 후속자: key 보다 큰 키 중 가장 작은 것. key 가 트리에
    /// 없어도 된다. 내려가며 "왼쪽으로 꺾은 마지막 노드"를 기억. O(h).
    pub fn successor(&self, key: &K) -> Option<&K> {
        let mut cur = self.root.as_deref();
        let mut best = None;
        while let Some(n) = cur {
            if *key < n.key {
                best = Some(&n.key);
                cur = n.left.as_deref();
            } else {
                cur = n.right.as_deref();
            }
        }
        best
    }

    /// 중위 선행자: key 보다 작은 키 중 가장 큰 것. O(h).
    pub fn predecessor(&self, key: &K) -> Option<&K> {
        let mut cur = self.root.as_deref();
        let mut best = None;
        while let Some(n) = cur {
            if n.key < *key {
                best = Some(&n.key);
                cur = n.right.as_deref();
            } else {
                cur = n.left.as_deref();
            }
        }
        best
    }

    /// [lo, hi] 안의 키를 오름차순으로. O(h + k), k = 결과 수.
    pub fn range(&self, lo: &K, hi: &K) -> Vec<&K> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        let mut cur = self.root.as_deref();
        loop {
            // lo 보다 작은 왼쪽 가지는 건너뛴다.
            while let Some(n) = cur {
                if n.key < *lo {
                    cur = n.right.as_deref();
                } else {
                    stack.push(n);
                    cur = n.left.as_deref();
                }
            }
            match stack.pop() {
                None => break,
                Some(n) => {
                    if n.key > *hi {
                        break;
                    }
                    out.push(&n.key);
                    cur = n.right.as_deref();
                }
            }
        }
        out
    }

    /// 높이(빈 트리 -1). 반복 BFS 로 O(n).
    pub fn height(&self) -> isize {
        let mut level: Vec<&Node<K, V>> =
            self.root.as_deref().into_iter().collect();
        let mut h = -1;
        while !level.is_empty() {
            h += 1;
            level = level
                .iter()
                .flat_map(|n| {
                    n.left.as_deref().into_iter().chain(n.right.as_deref())
                })
                .collect();
        }
        h
    }

    /// 중위 순서 반복자. 다음 원소 O(1) 분할상환, 공간 O(h).
    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut it = Iter { stack: Vec::new() };
        it.push_left(self.root.as_deref());
        it
    }

    /// BST 불변식 검사(테스트용). O(n).
    pub fn check(&self) -> bool {
        let keys: Vec<&K> = self.iter().map(|(k, _)| k).collect();
        keys.windows(2).all(|w| w[0] < w[1]) && keys.len() == self.len
    }
}

pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn push_left(&mut self, mut cur: Option<&'a Node<K, V>>) {
        while let Some(n) = cur {
            self.stack.push(n);
            cur = n.left.as_deref();
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let n = self.stack.pop()?;
        self.push_left(n.right.as_deref());
        Some((&n.key, &n.val))
    }
}

/// 기본 Drop 은 재귀라 깊이 n 트리에서 스택이 넘친다.
/// 회전으로 왼쪽 자식을 없애며 오른쪽 사슬을 따라 하나씩 해제한다.
impl<K, V> Drop for Bst<K, V> {
    fn drop(&mut self) {
        let mut cur = self.root.take();
        while let Some(mut n) = cur {
            match n.left.take() {
                Some(mut l) => {
                    // 오른쪽 회전: l 이 새 꼭대기, n 은 l 의 오른쪽으로.
                    n.left = l.right.take();
                    l.right = Some(n);
                    cur = Some(l);
                }
                None => cur = n.right.take(), // n 은 여기서 해제된다.
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::BTreeMap;

    #[test]
    fn empty_and_single() {
        let mut t: Bst<i32, ()> = Bst::new();
        assert_eq!(t.min(), None);
        assert_eq!(t.remove(&1), None);
        assert_eq!(t.height(), -1);
        t.insert(5, ());
        assert_eq!(t.successor(&5), None);
        assert_eq!(t.predecessor(&5), None);
        assert_eq!(t.successor(&4), Some(&5));
        assert_eq!(t.remove(&5), Some(()));
        assert!(t.is_empty());
    }

    #[test]
    fn three_delete_cases() {
        let mut t = Bst::new();
        for k in [50, 30, 70, 20, 40, 60, 80, 65] {
            t.insert(k, k * 10);
        }
        assert_eq!(t.remove(&20), Some(200)); // 잎
        assert_eq!(t.remove(&60), Some(600)); // 자식 하나
        assert_eq!(t.remove(&50), Some(500)); // 자식 둘(루트)
        let ks: Vec<_> = t.iter().map(|(k, _)| *k).collect();
        assert_eq!(ks, vec![30, 40, 65, 70, 80]);
        assert!(t.check());
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = XorShift(0xdead_beef);
        for round in 0..40 {
            let mut t = Bst::new();
            let mut m = BTreeMap::new();
            let span = 10 + round * 25;
            for _ in 0..3000 {
                let k = rng.below(span) as i64;
                match rng.below(6) {
                    0 | 1 | 2 => {
                        assert_eq!(t.insert(k, k * 3), m.insert(k, k * 3))
                    }
                    3 => assert_eq!(t.remove(&k), m.remove(&k)),
                    4 => {
                        assert_eq!(t.get(&k), m.get(&k));
                        let s = m.range(k + 1..).next().map(|x| x.0);
                        assert_eq!(t.successor(&k), s);
                        let p = m.range(..k).next_back().map(|x| x.0);
                        assert_eq!(t.predecessor(&k), p);
                    }
                    _ => {
                        let hi = k + rng.below(20) as i64;
                        let want: Vec<_> =
                            m.range(k..=hi).map(|x| x.0).collect();
                        assert_eq!(t.range(&k, &hi), want);
                    }
                }
                assert_eq!(t.len(), m.len());
            }
            assert!(t.check());
            assert_eq!(t.min(), m.keys().next());
            assert_eq!(t.max(), m.keys().next_back());
            let a: Vec<_> = t.iter().collect();
            let b: Vec<_> = m.iter().collect();
            assert_eq!(a, b);
        }
    }

    #[test]
    fn sorted_input_degenerates_but_survives() {
        let n = 5_000;
        let mut t = Bst::new();
        for k in 0..n {
            t.insert(k, ());
        }
        assert_eq!(t.height(), n as isize - 1); // 완전히 한 줄
        assert_eq!(t.get(&(n - 1)), Some(&()));
        assert_eq!(t.successor(&(n - 2)), Some(&(n - 1)));
    }

    #[test]
    fn deep_drop_is_iterative() {
        // 삽입은 O(n^2)이라 사슬을 직접 만든다.
        let n = 1_000_000;
        let mut root: Link<usize, ()> = None;
        for k in 0..n {
            root = Some(Box::new(Node {
                key: k,
                val: (),
                left: root,
                right: None,
            }));
        }
        let t = Bst { root, len: n };
        assert_eq!(t.max(), Some(&(n - 1)));
        drop(t); // 재귀 Drop 이었다면 여기서 스택이 넘친다.
    }
}
