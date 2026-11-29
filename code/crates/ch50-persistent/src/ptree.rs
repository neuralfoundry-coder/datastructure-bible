//! 경로 복사 영속 트립 맵.
//!
//! 우선순위는 키의 해시에서 결정적으로 뽑는다. 따라서 같은 키 집합은
//! 언제나 같은 모양의 트리가 되고, 기대 높이는 O(log n)이다.

use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

type Link<K, V> = Option<Rc<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    val: V,
    prio: u64,
    left: Link<K, V>,
    right: Link<K, V>,
}

fn prio<K: Hash>(k: &K) -> u64 {
    let mut h = DefaultHasher::new();
    k.hash(&mut h);
    h.finish()
}

/// 영속 정렬 맵. 갱신은 루트–대상 경로의 노드만 새로 만든다.
pub struct PMap<K, V> {
    root: Link<K, V>,
    len: usize,
}

impl<K, V> Clone for PMap<K, V> {
    fn clone(&self) -> Self {
        PMap {
            root: self.root.clone(),
            len: self.len,
        }
    }
}

impl<K: Ord + Hash + Clone, V: Clone> Default for PMap<K, V> {
    fn default() -> Self {
        PMap { root: None, len: 0 }
    }
}

impl<K: Ord + Hash + Clone, V: Clone> PMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 탐색. 기대 O(log n), 복사 없음.
    pub fn get(&self, k: &K) -> Option<&V> {
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            cur = match k.cmp(&n.key) {
                Ordering::Less => n.left.as_deref(),
                Ordering::Greater => n.right.as_deref(),
                Ordering::Equal => return Some(&n.val),
            };
        }
        None
    }

    fn mk(
        n: &Node<K, V>,
        left: Link<K, V>,
        right: Link<K, V>,
    ) -> Link<K, V> {
        Some(Rc::new(Node {
            key: n.key.clone(),
            val: n.val.clone(),
            prio: n.prio,
            left,
            right,
        }))
    }

    /// 키 < k 와 키 >= k 로 나눈다. 경로 위 노드만 복사한다.
    fn split(t: &Link<K, V>, k: &K) -> (Link<K, V>, Link<K, V>) {
        match t {
            None => (None, None),
            Some(n) => {
                if n.key < *k {
                    let (a, b) = Self::split(&n.right, k);
                    (Self::mk(n, n.left.clone(), a), b)
                } else {
                    let (a, b) = Self::split(&n.left, k);
                    (a, Self::mk(n, b, n.right.clone()))
                }
            }
        }
    }

    /// 모든 키가 a < b 일 때 합친다.
    fn merge(a: &Link<K, V>, b: &Link<K, V>) -> Link<K, V> {
        match (a, b) {
            (None, _) => b.clone(),
            (_, None) => a.clone(),
            (Some(x), Some(y)) => {
                if x.prio > y.prio {
                    let r = Self::merge(&x.right, b);
                    Self::mk(x, x.left.clone(), r)
                } else {
                    let l = Self::merge(a, &y.left);
                    Self::mk(y, l, y.right.clone())
                }
            }
        }
    }

    /// 가장 작은 원소를 떼어 낸다(키 >= k 쪽에서 k 자신 제거용).
    fn drop_min(t: &Link<K, V>) -> Link<K, V> {
        match t {
            None => None,
            Some(n) => match &n.left {
                None => n.right.clone(),
                Some(_) => {
                    let l = Self::drop_min(&n.left);
                    Self::mk(n, l, n.right.clone())
                }
            },
        }
    }

    /// k를 v로 설정한 새 버전. 기대 O(log n) 노드 복사.
    pub fn insert(&self, k: K, v: V) -> Self {
        let had = self.get(&k).is_some();
        let (l, r) = Self::split(&self.root, &k);
        let r = if had { Self::drop_min(&r) } else { r };
        let single = Some(Rc::new(Node {
            prio: prio(&k),
            key: k,
            val: v,
            left: None,
            right: None,
        }));
        let root = Self::merge(&Self::merge(&l, &single), &r);
        PMap {
            root,
            len: self.len + usize::from(!had),
        }
    }

    /// k를 지운 새 버전. 없으면 같은 트리를 공유한다.
    pub fn remove(&self, k: &K) -> Self {
        if self.get(k).is_none() {
            return self.clone();
        }
        let (l, r) = Self::split(&self.root, k);
        let r = Self::drop_min(&r);
        PMap {
            root: Self::merge(&l, &r),
            len: self.len - 1,
        }
    }

    /// 중위 순회 결과.
    pub fn to_vec(&self) -> Vec<(K, V)> {
        fn go<K: Clone, V: Clone>(t: &Link<K, V>, out: &mut Vec<(K, V)>) {
            if let Some(n) = t {
                go(&n.left, out);
                out.push((n.key.clone(), n.val.clone()));
                go(&n.right, out);
            }
        }
        let mut v = Vec::with_capacity(self.len);
        go(&self.root, &mut v);
        v
    }

    /// 여러 버전이 가진 서로 다른 노드 수(구조 공유 측정용).
    pub fn distinct_nodes(versions: &[Self]) -> usize {
        let mut seen = std::collections::HashSet::new();
        let mut stack: Vec<&Rc<Node<K, V>>> = Vec::new();
        for v in versions {
            stack.extend(v.root.iter());
        }
        while let Some(n) = stack.pop() {
            if seen.insert(Rc::as_ptr(n) as usize) {
                stack.extend(n.left.iter());
                stack.extend(n.right.iter());
            }
        }
        seen.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn old_versions_survive() {
        let a = PMap::new().insert(1, "a").insert(2, "b");
        let b = a.insert(2, "B").insert(3, "c");
        let c = b.remove(&1);
        assert_eq!(a.to_vec(), [(1, "a"), (2, "b")]);
        assert_eq!(b.to_vec(), [(1, "a"), (2, "B"), (3, "c")]);
        assert_eq!(c.to_vec(), [(2, "B"), (3, "c")]);
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn sharing_is_logarithmic() {
        let mut vers = vec![PMap::new()];
        for i in 0..2000u32 {
            let next = vers.last().unwrap().insert(i, i);
            vers.push(next);
        }
        let n = PMap::distinct_nodes(&vers);
        // 전부 복사하면 약 2백만 개. 경로 복사는 수만 개 수준.
        assert!(n < 2000 * 40, "n = {n}");
    }

    #[test]
    fn random_versions_vs_btreemap() {
        let mut rng = Rng(2024);
        let mut vers: Vec<(PMap<u64, u64>, BTreeMap<u64, u64>)> =
            vec![(PMap::new(), BTreeMap::new())];
        for _ in 0..4000 {
            let i = rng.below(vers.len() as u64) as usize;
            let (p, m) = (vers[i].0.clone(), vers[i].1.clone());
            let k = rng.below(200);
            let (p2, mut m2) = (p.clone(), m.clone());
            let p2 = if rng.below(3) == 0 {
                m2.remove(&k);
                p2.remove(&k)
            } else {
                let v = rng.next();
                m2.insert(k, v);
                p2.insert(k, v)
            };
            assert_eq!(p2.get(&k), m2.get(&k));
            vers.push((p2, m2));
        }
        for (p, m) in &vers {
            let want: Vec<_> = m.iter().map(|(a, b)| (*a, *b)).collect();
            assert_eq!(p.to_vec(), want);
            assert_eq!(p.len(), m.len());
        }
    }
}
