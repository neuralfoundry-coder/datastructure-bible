//! 트립(treap, Seidel & Aragon 1989; Vuillemin 1980의 데카르트 트리).
//!
//! 키로는 이진 탐색 트리, 무작위 우선순위로는 최대 힙이다. 우선순위가
//! 무작위이므로 모양은 "무작위 순서로 삽입한 BST"와 같은 분포를 따르고,
//! 기대 깊이는 O(log n)이다. 모든 연산을 분할(split)과 병합(merge)
//! 두 가지로 만든다.

use crate::Rng;
use std::cmp::Ordering;

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    val: V,
    pri: u64,
    size: usize, // 이 노드를 루트로 하는 부분 트리의 원소 수
    left: Link<K, V>,
    right: Link<K, V>,
}

fn size<K, V>(t: &Link<K, V>) -> usize {
    t.as_ref().map_or(0, |n| n.size)
}

fn pull<K, V>(n: &mut Node<K, V>) {
    n.size = 1 + size(&n.left) + size(&n.right);
}

/// t를 (key 미만, key 이상)으로 나눈다. 기대 O(log n).
fn split<K: Ord, V>(t: Link<K, V>, key: &K) -> (Link<K, V>, Link<K, V>) {
    match t {
        None => (None, None),
        Some(mut n) => {
            if n.key < *key {
                let (a, b) = split(n.right.take(), key);
                n.right = a;
                pull(&mut n);
                (Some(n), b)
            } else {
                let (a, b) = split(n.left.take(), key);
                n.left = b;
                pull(&mut n);
                (a, Some(n))
            }
        }
    }
}

/// a의 모든 키 < b의 모든 키일 때 둘을 합친다. 기대 O(log n).
fn merge<K, V>(a: Link<K, V>, b: Link<K, V>) -> Link<K, V> {
    match (a, b) {
        (None, t) | (t, None) => t,
        (Some(mut x), Some(mut y)) => {
            if x.pri > y.pri {
                x.right = merge(x.right.take(), Some(y));
                pull(&mut x);
                Some(x)
            } else {
                y.left = merge(Some(x), y.left.take());
                pull(&mut y);
                Some(y)
            }
        }
    }
}

/// 트립 맵.
pub struct Treap<K, V> {
    root: Link<K, V>,
    rng: Rng,
}

impl<K: Ord, V> Treap<K, V> {
    /// 씨앗을 받아 빈 트립을 만든다. 씨앗을 공격자가 알면 안 된다
    /// (안전과 신뢰 절 참고). O(1).
    pub fn with_seed(seed: u64) -> Self {
        Treap {
            root: None,
            rng: Rng::new(seed),
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        size(&self.root)
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// 탐색. 기대 O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = &self.root;
        while let Some(n) = cur {
            match key.cmp(&n.key) {
                Ordering::Less => cur = &n.left,
                Ordering::Greater => cur = &n.right,
                Ordering::Equal => return Some(&n.val),
            }
        }
        None
    }

    /// 삽입 = split 두 번 + merge 두 번. 기대 O(log n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let (lt, ge) = split(self.root.take(), &key);
        // ge를 [key] 와 (key 초과)로 다시 나눈다.
        let (eq, gt) = split_first_if(ge, &key);
        let old = eq.map(|n| n.val);
        let node = Box::new(Node {
            key,
            val,
            pri: self.rng.next(),
            size: 1,
            left: None,
            right: None,
        });
        self.root = merge(merge(lt, Some(node)), gt);
        old
    }

    /// 삭제 = 대상 노드의 두 자식을 merge. 기대 O(log n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (lt, ge) = split(self.root.take(), key);
        let (eq, gt) = split_first_if(ge, key);
        self.root = merge(lt, gt);
        eq.map(|n| n.val)
    }

    /// 0부터 센 k번째로 작은 키. 크기 필드로 기대 O(log n).
    pub fn kth(&self, mut k: usize) -> Option<&K> {
        let mut cur = &self.root;
        while let Some(n) = cur {
            let ls = size(&n.left);
            match k.cmp(&ls) {
                Ordering::Less => cur = &n.left,
                Ordering::Equal => return Some(&n.key),
                Ordering::Greater => {
                    k -= ls + 1;
                    cur = &n.right;
                }
            }
        }
        None
    }

    /// key 이상인 원소를 모두 떼어 새 트립으로 돌려준다.
    /// `BTreeMap::split_off`와 같은 의미. 기대 O(log n).
    pub fn split_off(&mut self, key: &K) -> Treap<K, V> {
        let (a, b) = split(self.root.take(), key);
        self.root = a;
        Treap {
            root: b,
            rng: Rng::new(self.rng.next()),
        }
    }

    /// other의 모든 키가 self보다 클 때 이어 붙인다. 기대 O(log n).
    pub fn append_greater(&mut self, other: Treap<K, V>) {
        let mut other = other;
        if let (Some(a), Some(b)) = (self.max_key(), other.min_key()) {
            assert!(a < b, "append_greater: 키 구간이 겹친다");
        }
        self.root = merge(self.root.take(), other.root.take());
    }

    fn min_key(&self) -> Option<&K> {
        let mut n = self.root.as_ref()?;
        while let Some(l) = n.left.as_ref() {
            n = l;
        }
        Some(&n.key)
    }

    fn max_key(&self) -> Option<&K> {
        let mut n = self.root.as_ref()?;
        while let Some(r) = n.right.as_ref() {
            n = r;
        }
        Some(&n.key)
    }

    /// 높이. O(n).
    pub fn height(&self) -> usize {
        fn h<K, V>(t: &Link<K, V>) -> usize {
            t.as_ref().map_or(0, |n| 1 + h(&n.left).max(h(&n.right)))
        }
        h(&self.root)
    }

    /// 힙 성질·BST 순서·크기 필드를 검사한다. O(n).
    pub fn check(&self) -> bool {
        fn go<K: Ord, V>(
            t: &Link<K, V>,
            lo: Option<&K>,
            hi: Option<&K>,
        ) -> bool {
            let Some(n) = t else { return true };
            let ok_key = lo.map_or(true, |lo| *lo < n.key)
                && hi.map_or(true, |hi| n.key < *hi);
            let ok_pri = [&n.left, &n.right]
                .iter()
                .all(|c| c.as_ref().map_or(true, |c| c.pri <= n.pri));
            ok_key
                && ok_pri
                && n.size == 1 + size(&n.left) + size(&n.right)
                && go(&n.left, lo, Some(&n.key))
                && go(&n.right, Some(&n.key), hi)
        }
        go(&self.root, None, None)
    }

    /// 중위 순회 키. O(n).
    pub fn keys(&self) -> Vec<&K> {
        let mut out = Vec::new();
        let mut st = Vec::new();
        let mut cur = self.root.as_deref();
        loop {
            while let Some(n) = cur {
                st.push(n);
                cur = n.left.as_deref();
            }
            match st.pop() {
                None => break,
                Some(n) => {
                    out.push(&n.key);
                    cur = n.right.as_deref();
                }
            }
        }
        out
    }
}

/// 모든 키가 key 이상인 t에서 key와 같은 노드(있다면 최솟값)를
/// 떼어 낸다. 반환: (떼어 낸 노드, 나머지).
fn split_first_if<K: Ord, V>(
    t: Link<K, V>,
    key: &K,
) -> (Link<K, V>, Link<K, V>) {
    match t {
        None => (None, None),
        Some(mut n) => {
            if n.key == *key {
                let rest = merge(n.left.take(), n.right.take());
                (Some(n), rest)
            } else {
                let (eq, l) = split_first_if(n.left.take(), key);
                n.left = l;
                pull(&mut n);
                (eq, Some(n))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn sorted_insert_still_balanced() {
        let mut t = Treap::with_seed(1);
        for i in 0..100_000u32 {
            t.insert(i, ());
        }
        assert!(t.check());
        // 기대 높이 ≈ 2.99 ln n ≈ 34. 넉넉히 80 이하.
        assert!(t.height() < 80, "height = {}", t.height());
    }

    #[test]
    fn split_and_append_roundtrip() {
        let mut t = Treap::with_seed(3);
        for i in 0..1000 {
            t.insert(i, i * 10);
        }
        let hi = t.split_off(&600);
        assert_eq!(t.len(), 600);
        assert_eq!(hi.len(), 400);
        assert_eq!(hi.kth(0), Some(&600));
        assert!(t.check() && hi.check());
        t.append_greater(hi);
        assert_eq!(t.len(), 1000);
        assert_eq!(t.get(&777), Some(&7770));
        assert!(t.check());
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = Rng::new(77);
        let mut t = Treap::with_seed(42);
        let mut m = BTreeMap::new();
        for step in 0..30_000u32 {
            let k = rng.below(600);
            match rng.below(3) {
                0 | 1 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                _ => assert_eq!(t.remove(&k), m.remove(&k)),
            }
            assert_eq!(t.get(&k), m.get(&k));
            assert_eq!(t.len(), m.len());
            if !m.is_empty() {
                let i = rng.below(m.len() as u64) as usize;
                assert_eq!(t.kth(i), m.keys().nth(i));
            }
            if step % 89 == 0 {
                assert!(t.check());
                let ks: Vec<_> = m.keys().collect();
                assert_eq!(t.keys(), ks);
            }
        }
    }
}
