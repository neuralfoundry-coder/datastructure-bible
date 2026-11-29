//! B+트리. 값은 잎에만 두고, 내부 노드는 길잡이 키만 가진다.
//! 잎은 `next`로 이어져 있어 범위 스캔이 잎을 옆으로 훑는다.
//!
//! 노드를 `Vec` 아레나에 두고 인덱스를 "페이지 번호"처럼 쓴다.
//! 삭제는 잎에서 지우기만 하고 병합하지 않는다(게으른 삭제).

const NONE: usize = usize::MAX;

enum Node<K, V> {
    Leaf {
        keys: Vec<K>,
        vals: Vec<V>,
        next: usize,
    },
    Internal {
        keys: Vec<K>,
        kids: Vec<usize>,
    },
}

/// 잎 연결 B+트리 맵.
pub struct BPlusTree<K, V> {
    pages: Vec<Node<K, V>>,
    root: usize,
    order: usize, // 노드당 최대 키 수
    len: usize,
    /// 마지막 range 호출에서 읽은 잎 페이지 수(계측).
    pub leaf_reads: usize,
}

/// 분할이 일어나면 (올릴 구분 키, 새 오른쪽 페이지).
type Split<K> = Option<(K, usize)>;

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    /// 노드당 최대 키 수 `order`(3 이상)로 빈 트리를 만든다.
    pub fn new(order: usize) -> Self {
        assert!(order >= 3);
        let leaf = Node::Leaf {
            keys: Vec::new(),
            vals: Vec::new(),
            next: NONE,
        };
        BPlusTree {
            pages: vec![leaf],
            root: 0,
            order,
            len: 0,
            leaf_reads: 0,
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// key가 있을 수 있는 잎 페이지. O(log n).
    fn find_leaf(&self, key: &K) -> usize {
        let mut p = self.root;
        while let Node::Internal { keys, kids } = &self.pages[p] {
            // 구분 키 s에 대해 key >= s 이면 오른쪽으로 간다.
            p = kids[keys.partition_point(|s| s <= key)];
        }
        p
    }

    /// 탐색. 언제나 잎까지 내려간다. O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        match &self.pages[self.find_leaf(key)] {
            Node::Leaf { keys, vals, .. } => {
                keys.binary_search(key).ok().map(|i| &vals[i])
            }
            Node::Internal { .. } => unreachable!(),
        }
    }

    /// 삽입. 넘친 노드는 반으로 나눠 구분 키를 올린다. O(log n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let (old, split) = self.insert_at(self.root, key, val);
        if let Some((sep, right)) = split {
            let new_root = Node::Internal {
                keys: vec![sep],
                kids: vec![self.root, right],
            };
            self.pages.push(new_root);
            self.root = self.pages.len() - 1;
        }
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn insert_at(
        &mut self,
        p: usize,
        key: K,
        val: V,
    ) -> (Option<V>, Split<K>) {
        let order = self.order;
        let new_page = self.pages.len();
        match &mut self.pages[p] {
            Node::Leaf { keys, vals, next } => {
                let i = match keys.binary_search(&key) {
                    Ok(i) => {
                        return (
                            Some(std::mem::replace(&mut vals[i], val)),
                            None,
                        )
                    }
                    Err(i) => i,
                };
                keys.insert(i, key);
                vals.insert(i, val);
                if keys.len() <= order {
                    return (None, None);
                }
                let mid = keys.len() / 2;
                let rk = keys.split_off(mid);
                let rv = vals.split_off(mid);
                // 잎 분할: 구분 키를 "복사"해 올린다
                let sep = rk[0].clone();
                let right = Node::Leaf {
                    keys: rk,
                    vals: rv,
                    next: *next,
                };
                *next = new_page;
                self.pages.push(right);
                (None, Some((sep, new_page)))
            }
            Node::Internal { keys, kids } => {
                let i = keys.partition_point(|s| *s <= key);
                let child = kids[i];
                let (old, split) = self.insert_at(child, key, val);
                let Some((sep, right)) = split else {
                    return (old, None);
                };
                let new_page = self.pages.len();
                let Node::Internal { keys, kids } = &mut self.pages[p]
                else {
                    unreachable!()
                };
                keys.insert(i, sep);
                kids.insert(i + 1, right);
                if keys.len() <= order {
                    return (old, None);
                }
                let mid = keys.len() / 2;
                let rk = keys.split_off(mid + 1);
                let rc = kids.split_off(mid + 1);
                // 내부 분할: 중앙 키를 "옮겨" 올린다
                let up = keys.pop().unwrap();
                self.pages.push(Node::Internal { keys: rk, kids: rc });
                (old, Some((up, new_page)))
            }
        }
    }

    /// 삭제(게으른 방식: 잎에서 지우기만 한다). O(log n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let p = self.find_leaf(key);
        let Node::Leaf { keys, vals, .. } = &mut self.pages[p] else {
            unreachable!()
        };
        let i = keys.binary_search(key).ok()?;
        keys.remove(i);
        self.len -= 1;
        Some(vals.remove(i))
    }

    /// lo 이상 hi 미만을 잎 사슬을 따라 훑는다.
    /// O(log n + 결과 수 / 잎 용량 + 빈 잎 수).
    pub fn range(&mut self, lo: &K, hi: &K) -> Vec<(&K, &V)> {
        let mut p = self.find_leaf(lo);
        let mut reads = 0;
        let mut out = Vec::new();
        'scan: while p != NONE {
            reads += 1;
            let Node::Leaf { keys, vals, next } = &self.pages[p] else {
                unreachable!()
            };
            let start = keys.partition_point(|k| k < lo);
            for i in start..keys.len() {
                if keys[i] >= *hi {
                    break 'scan;
                }
                out.push((&keys[i], &vals[i]));
            }
            p = *next;
        }
        self.leaf_reads = reads;
        out
    }

    /// 높이(층 수). O(h).
    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut p = self.root;
        while let Node::Internal { kids, .. } = &self.pages[p] {
            h += 1;
            p = kids[0];
        }
        h
    }

    /// 잎 사슬이 정렬되어 있고 원소 수가 맞는지 검사한다. O(n).
    pub fn check(&self) -> bool {
        let mut p = self.root;
        while let Node::Internal { kids, .. } = &self.pages[p] {
            p = kids[0];
        }
        let mut prev: Option<&K> = None;
        let mut count = 0;
        while p != NONE {
            let Node::Leaf { keys, next, .. } = &self.pages[p] else {
                return false;
            };
            for k in keys {
                if prev.is_some_and(|q| q >= k) {
                    return false;
                }
                prev = Some(k);
                count += 1;
            }
            p = *next;
        }
        count == self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn range_reads_few_leaves() {
        let mut t = BPlusTree::new(64);
        for i in 0..100_000u32 {
            t.insert(i, i);
        }
        assert!(t.check());
        assert!(t.height() <= 4);
        let r = t.range(&5_000, &6_000);
        assert_eq!(r.len(), 1000);
        // 잎은 절반 이상(32개) 차 있으므로 1000개는 33개 이하 잎에
        let reads = t.leaf_reads;
        assert!(reads <= 1000 / 32 + 2, "reads = {reads}");
    }

    #[test]
    fn random_ops_match_btreemap() {
        for order in [3, 4, 7, 32] {
            let mut rng = Rng::new(order as u64 + 9);
            let mut t = BPlusTree::new(order);
            let mut m = BTreeMap::new();
            for step in 0..20_000u32 {
                let k = rng.below(1000);
                if rng.below(4) < 3 {
                    assert_eq!(t.insert(k, step), m.insert(k, step));
                } else {
                    assert_eq!(t.remove(&k), m.remove(&k));
                }
                assert_eq!(t.get(&k), m.get(&k));
                if step % 47 == 0 {
                    assert!(t.check());
                    let lo = rng.below(1000);
                    let hi = lo + rng.below(300);
                    let want: Vec<_> = m.range(lo..hi).collect();
                    assert_eq!(t.range(&lo, &hi), want);
                }
            }
        }
    }
}
