//! 카피 온 라이트 B-트리. 노드를 제자리에서 고치지 않고, 바뀌는
//! 경로만 복사해 새 뿌리를 만든다. 옛 뿌리는 그대로 스냅숏이 된다.
//! (Btrfs·ZFS·LMDB가 쓰는 방식. 디스크 대신 `Rc` 노드를 쓴다.)
use std::rc::Rc;

/// 노드 하나의 최대 키 수(2B - 1, B = 3).
const MAX: usize = 5;

#[derive(Debug, Clone)]
enum Node<K, V> {
    Leaf(Vec<(K, V)>),
    /// keys[i]는 children[i+1]의 최소 키.
    Inner(Vec<K>, Vec<Rc<Node<K, V>>>),
}

/// 불변 B-트리 하나의 "판(version)". 복제는 O(1)이다.
#[derive(Debug)]
pub struct CowTree<K, V> {
    root: Option<Rc<Node<K, V>>>,
    len: usize,
}

impl<K, V> Clone for CowTree<K, V> {
    /// 스냅숏: 뿌리 포인터만 복사한다. O(1).
    fn clone(&self) -> Self {
        CowTree {
            root: self.root.clone(),
            len: self.len,
        }
    }
}

impl<K: Ord + Clone, V: Clone> Default for CowTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// 삽입 결과: 새 노드, 그리고 분할되었다면 (오른쪽 최소 키, 오른쪽).
type Ins<K, V> = (Rc<Node<K, V>>, Option<(K, Rc<Node<K, V>>)>);

impl<K: Ord + Clone, V: Clone> CowTree<K, V> {
    pub fn new() -> Self {
        CowTree { root: None, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// O(log n).
    pub fn get(&self, k: &K) -> Option<&V> {
        let mut n = self.root.as_deref()?;
        loop {
            match n {
                Node::Leaf(es) => {
                    let i = es.binary_search_by(|e| e.0.cmp(k)).ok()?;
                    return Some(&es[i].1);
                }
                Node::Inner(ks, cs) => {
                    n = &cs[ks.partition_point(|x| x <= k)];
                }
            }
        }
    }

    /// 새 판을 돌려준다. 자기 자신(옛 판)은 바뀌지 않는다.
    /// 뿌리에서 잎까지 O(log n)개 노드만 새로 만든다.
    pub fn insert(&self, k: K, v: V) -> Self {
        let Some(root) = &self.root else {
            return CowTree {
                root: Some(Rc::new(Node::Leaf(vec![(k, v)]))),
                len: 1,
            };
        };
        let mut added = false;
        let (n, split) = ins(root, k, v, &mut added);
        let root = match split {
            None => n,
            Some((sk, r)) => Rc::new(Node::Inner(vec![sk], vec![n, r])),
        };
        CowTree {
            root: Some(root),
            len: self.len + added as usize,
        }
    }

    /// 정렬된 모든 항목.
    pub fn items(&self) -> Vec<(K, V)> {
        let mut out = Vec::with_capacity(self.len);
        if let Some(r) = &self.root {
            walk(r, &mut out);
        }
        out
    }

    /// 두 판이 공유하는 노드 수(구조적 공유 확인용).
    pub fn shared_nodes(&self, other: &Self) -> usize {
        let mut a = Vec::new();
        let mut b = Vec::new();
        if let Some(r) = &self.root {
            ptrs(r, &mut a);
        }
        if let Some(r) = &other.root {
            ptrs(r, &mut b);
        }
        b.sort();
        a.iter().filter(|p| b.binary_search(p).is_ok()).count()
    }

    /// 전체 노드 수.
    pub fn node_count(&self) -> usize {
        let mut a = Vec::new();
        if let Some(r) = &self.root {
            ptrs(r, &mut a);
        }
        a.len()
    }
}

fn ins<K: Ord + Clone, V: Clone>(
    n: &Rc<Node<K, V>>,
    k: K,
    v: V,
    added: &mut bool,
) -> Ins<K, V> {
    match &**n {
        Node::Leaf(es) => {
            // 잎을 복사해 고친다(카피 온 라이트).
            let mut es = es.clone();
            match es.binary_search_by(|e| e.0.cmp(&k)) {
                Ok(i) => es[i].1 = v,
                Err(i) => {
                    es.insert(i, (k, v));
                    *added = true;
                }
            }
            if es.len() <= MAX {
                return (Rc::new(Node::Leaf(es)), None);
            }
            let right = es.split_off(es.len() / 2);
            let sk = right[0].0.clone();
            (
                Rc::new(Node::Leaf(es)),
                Some((sk, Rc::new(Node::Leaf(right)))),
            )
        }
        Node::Inner(ks, cs) => {
            let i = ks.partition_point(|x| *x <= k);
            let (c, split) = ins(&cs[i], k, v, added);
            // 형제 포인터는 Rc 복제(공유), 바뀐 자식만 교체.
            let (mut ks, mut cs) = (ks.clone(), cs.clone());
            cs[i] = c;
            if let Some((sk, r)) = split {
                ks.insert(i, sk);
                cs.insert(i + 1, r);
            }
            if ks.len() <= MAX {
                return (Rc::new(Node::Inner(ks, cs)), None);
            }
            let mid = ks.len() / 2;
            let rk = ks.split_off(mid + 1);
            let up = ks.pop().unwrap();
            let rc = cs.split_off(mid + 1);
            (
                Rc::new(Node::Inner(ks, cs)),
                Some((up, Rc::new(Node::Inner(rk, rc)))),
            )
        }
    }
}

fn walk<K: Clone, V: Clone>(n: &Node<K, V>, out: &mut Vec<(K, V)>) {
    match n {
        Node::Leaf(es) => out.extend(es.iter().cloned()),
        Node::Inner(_, cs) => cs.iter().for_each(|c| walk(c, out)),
    }
}

fn ptrs<K, V>(n: &Rc<Node<K, V>>, out: &mut Vec<usize>) {
    out.push(Rc::as_ptr(n) as usize);
    if let Node::Inner(_, cs) = &**n {
        cs.iter().for_each(|c| ptrs(c, out));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn snapshots_are_frozen() {
        let mut t = CowTree::new();
        for i in 0..100 {
            t = t.insert(i, i);
        }
        let snap = t.clone();
        let t2 = t.insert(50, -1).insert(1000, 7);
        assert_eq!(snap.get(&50), Some(&50));
        assert_eq!(snap.get(&1000), None);
        assert_eq!(t2.get(&50), Some(&-1));
        assert_eq!(t2.len(), 101);
        // 두 번 삽입해도 공유하지 않는 노드는 경로 두 개 정도뿐이다.
        let total = t2.node_count();
        assert!(total - t2.shared_nodes(&snap) <= 2 * 4 + 2);
    }

    #[test]
    fn random_against_btreemap_with_snapshots() {
        let mut r = Rng(31);
        let mut t: CowTree<u32, u64> = CowTree::new();
        let mut m: BTreeMap<u32, u64> = BTreeMap::new();
        let mut snaps = Vec::new();
        for step in 0..5000 {
            let k = r.below(2000) as u32;
            let v = r.next();
            t = t.insert(k, v);
            m.insert(k, v);
            if step % 500 == 0 {
                snaps.push((t.clone(), m.clone()));
            }
            let q = r.below(2100) as u32;
            assert_eq!(t.get(&q), m.get(&q));
        }
        assert_eq!(t.len(), m.len());
        let want: Vec<_> = m.into_iter().collect();
        assert_eq!(t.items(), want);
        for (st, sm) in snaps {
            let want: Vec<_> = sm.into_iter().collect();
            assert_eq!(st.items(), want, "옛 스냅숏이 변했다");
        }
    }
}
