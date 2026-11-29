//! 아레나 기반 스킵 리스트.
//!
//! 노드는 `Vec<Node>` 안에 두고 포인터 대신 색인(usize)으로 잇는다.
//! 0번 칸은 머리(head) 노드이며 키를 갖지 않는다. `NIL`은 끝이다.
//! `span[i]`는 i층 링크가 0층 기준으로 몇 칸을 건너뛰는지 센다.
//! 기대 복잡도(레벨 확률 p = 1/4, 원소 n개):
//! 탐색·삽입·삭제·순위·선택 모두 O(log n), 공간 O(n).

use crate::rng::XorShift64;
use std::cmp::Ordering;

/// 최대 층 수. p = 1/4이면 4^32개까지 넉넉하다.
pub const MAX_LEVEL: usize = 32;
const NIL: usize = usize::MAX;
const HEAD: usize = 0;

struct Node<K, V> {
    kv: Option<(K, V)>,
    next: Vec<usize>,
    span: Vec<usize>,
}

/// 키 순서로 정렬된 스킵 리스트 맵.
pub struct SkipList<K, V> {
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>,
    level: usize,
    len: usize,
    rng: XorShift64,
}

impl<K: Ord, V> SkipList<K, V> {
    /// 빈 리스트. 같은 씨앗이면 같은 모양이 나온다.
    pub fn with_seed(seed: u64) -> Self {
        let head = Node {
            kv: None,
            next: vec![NIL; MAX_LEVEL],
            span: vec![0; MAX_LEVEL],
        };
        SkipList {
            nodes: vec![head],
            free: Vec::new(),
            level: 1,
            len: 0,
            rng: XorShift64::new(seed),
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 현재 사용 중인 층 수. O(1).
    pub fn level(&self) -> usize {
        self.level
    }

    fn key(&self, i: usize) -> &K {
        &self.nodes[i].kv.as_ref().expect("머리 노드엔 키가 없다").0
    }

    /// 확률 1/4로 한 층씩 올라간다. 기대 높이 4/3.
    fn random_level(&mut self) -> usize {
        let mut lvl = 1;
        // 하위 2비트가 모두 0일 확률이 1/4이다.
        while lvl < MAX_LEVEL && self.rng.next_u64() & 3 == 0 {
            lvl += 1;
        }
        lvl
    }

    /// 층마다 "마지막으로 키보다 작은 노드"와 그 순위를 모은다.
    fn find_path(
        &self,
        key: &K,
    ) -> ([usize; MAX_LEVEL], [usize; MAX_LEVEL]) {
        let mut update = [HEAD; MAX_LEVEL];
        let mut rank = [0usize; MAX_LEVEL];
        let mut x = HEAD;
        for i in (0..self.level).rev() {
            rank[i] = if i + 1 == self.level { 0 } else { rank[i + 1] };
            loop {
                let nx = self.nodes[x].next[i];
                if nx != NIL && self.key(nx) < key {
                    rank[i] += self.nodes[x].span[i];
                    x = nx;
                } else {
                    break;
                }
            }
            update[i] = x;
        }
        (update, rank)
    }

    /// 키를 찾아 값의 참조를 돌려준다. 기대 O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        let (update, _) = self.find_path(key);
        let nx = self.nodes[update[0]].next[0];
        if nx != NIL && self.key(nx) == key {
            self.nodes[nx].kv.as_ref().map(|kv| &kv.1)
        } else {
            None
        }
    }

    /// 탐색 중 키 비교 횟수를 센다(실험용). 기대 O(log n).
    pub fn search_cost(&self, key: &K) -> usize {
        let mut cost = 0;
        let mut x = HEAD;
        for i in (0..self.level).rev() {
            loop {
                let nx = self.nodes[x].next[i];
                if nx == NIL {
                    break;
                }
                cost += 1;
                match self.key(nx).cmp(key) {
                    Ordering::Less => x = nx,
                    Ordering::Equal => return cost,
                    Ordering::Greater => break,
                }
            }
        }
        cost
    }

    /// 삽입. 같은 키가 있으면 값을 바꾸고 옛 값을 돌려준다.
    /// 기대 O(log n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let (mut update, mut rank) = self.find_path(&key);
        let nx = self.nodes[update[0]].next[0];
        if nx != NIL && *self.key(nx) == key {
            let kv = self.nodes[nx].kv.as_mut().unwrap();
            return Some(std::mem::replace(&mut kv.1, val));
        }
        let lvl = self.random_level();
        if lvl > self.level {
            for i in self.level..lvl {
                rank[i] = 0;
                update[i] = HEAD;
                // 빈 층의 머리 링크는 "끝까지 len칸"으로 둔다.
                self.nodes[HEAD].span[i] = self.len;
            }
            self.level = lvl;
        }
        let node = Node {
            kv: Some((key, val)),
            next: vec![NIL; lvl],
            span: vec![0; lvl],
        };
        let id = match self.free.pop() {
            Some(slot) => {
                self.nodes[slot] = node;
                slot
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() - 1
            }
        };
        for i in 0..lvl {
            let u = update[i];
            let gap = rank[0] - rank[i];
            self.nodes[id].next[i] = self.nodes[u].next[i];
            self.nodes[u].next[i] = id;
            self.nodes[id].span[i] = self.nodes[u].span[i] - gap;
            self.nodes[u].span[i] = gap + 1;
        }
        // 새 노드보다 높은 링크는 한 칸을 더 건너뛴다.
        for i in lvl..self.level {
            self.nodes[update[i]].span[i] += 1;
        }
        self.len += 1;
        None
    }

    /// 삭제. 있던 값을 돌려준다. 기대 O(log n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (update, _) = self.find_path(key);
        let x = self.nodes[update[0]].next[0];
        if x == NIL || self.key(x) != key {
            return None;
        }
        for (i, &u) in update.iter().enumerate().take(self.level) {
            if self.nodes[u].next[i] == x {
                let xs = self.nodes[x].span[i];
                self.nodes[u].span[i] += xs;
                self.nodes[u].span[i] -= 1;
                self.nodes[u].next[i] = self.nodes[x].next[i];
            } else {
                self.nodes[u].span[i] -= 1;
            }
        }
        while self.level > 1 && self.nodes[HEAD].next[self.level - 1] == NIL
        {
            self.level -= 1;
        }
        self.len -= 1;
        let node = &mut self.nodes[x];
        node.next.clear();
        node.span.clear();
        let kv = node.kv.take();
        self.free.push(x);
        kv.map(|(_, v)| v)
    }

    /// `key`보다 작은 원소 수(0부터 센 순위). 기대 O(log n).
    pub fn rank(&self, key: &K) -> usize {
        self.find_path(key).1[0]
    }

    /// 0부터 센 `r`번째 원소. 기대 O(log n).
    pub fn select(&self, r: usize) -> Option<(&K, &V)> {
        if r >= self.len {
            return None;
        }
        let target = r + 1;
        let mut seen = 0;
        let mut x = HEAD;
        for i in (0..self.level).rev() {
            loop {
                let nx = self.nodes[x].next[i];
                let step = self.nodes[x].span[i];
                if nx != NIL && seen + step <= target {
                    seen += step;
                    x = nx;
                } else {
                    break;
                }
            }
            if seen == target {
                break;
            }
        }
        self.nodes[x].kv.as_ref().map(|(k, v)| (k, v))
    }

    /// `lo` 이상 `hi` 미만 키를 차례로 돌려준다.
    /// 기대 O(log n + m), m은 결과 수.
    pub fn range<'a>(
        &'a self,
        lo: &K,
        hi: K,
    ) -> impl Iterator<Item = (&'a K, &'a V)> + 'a {
        let start = self.nodes[self.find_path(lo).0[0]].next[0];
        Iter {
            list: self,
            cur: start,
        }
        .take_while(move |(k, _)| *k < &hi)
    }

    /// 0층을 따라 모든 원소를 키 순서로 돈다. O(n).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        Iter {
            list: self,
            cur: self.nodes[HEAD].next[0],
        }
    }

    /// 층별 노드 수(실험용). 0번이 바닥층.
    pub fn level_counts(&self) -> Vec<usize> {
        let mut out = vec![0; self.level];
        for n in self.nodes.iter().skip(1) {
            for c in out.iter_mut().take(n.next.len()) {
                *c += 1;
            }
        }
        out
    }
}

struct Iter<'a, K, V> {
    list: &'a SkipList<K, V>,
    cur: usize,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        if self.cur == NIL {
            return None;
        }
        let node = &self.list.nodes[self.cur];
        self.cur = node.next[0];
        node.kv.as_ref().map(|(k, v)| (k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn empty_and_single() {
        let mut s: SkipList<i32, i32> = SkipList::with_seed(1);
        assert!(s.is_empty());
        assert_eq!(s.get(&3), None);
        assert_eq!(s.remove(&3), None);
        assert_eq!(s.select(0), None);
        assert_eq!(s.insert(3, 30), None);
        assert_eq!(s.insert(3, 31), Some(30));
        assert_eq!(s.len(), 1);
        assert_eq!(s.select(0), Some((&3, &31)));
        assert_eq!(s.remove(&3), Some(31));
        assert!(s.is_empty());
        assert_eq!(s.level(), 1);
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = XorShift64::new(2024);
        for round in 0..20 {
            let mut s = SkipList::with_seed(round + 7);
            let mut m = BTreeMap::new();
            for _ in 0..3000 {
                let k = rng.below(500) as i64;
                match rng.below(5) {
                    0 | 1 => {
                        let v = rng.next_u64();
                        assert_eq!(s.insert(k, v), m.insert(k, v));
                    }
                    2 => assert_eq!(s.remove(&k), m.remove(&k)),
                    3 => {
                        let r = m.range(..k).count();
                        assert_eq!(s.rank(&k), r);
                        let i = rng.below(m.len() as u64 + 1) as usize;
                        assert_eq!(s.select(i), m.iter().nth(i));
                    }
                    _ => {
                        let hi = k + rng.below(50) as i64;
                        let a: Vec<_> = s.range(&k, hi).collect();
                        let b: Vec<_> = m.range(k..hi).collect();
                        assert_eq!(a, b);
                    }
                }
                assert_eq!(s.len(), m.len());
                assert_eq!(s.get(&k), m.get(&k));
            }
            assert!(s.iter().eq(m.iter()));
        }
    }

    #[test]
    fn levels_are_geometric() {
        let mut s = SkipList::with_seed(42);
        for i in 0..100_000 {
            s.insert(i, ());
        }
        let c = s.level_counts();
        // 층마다 대략 1/4씩 줄어든다(넉넉한 허용 오차).
        for w in c.windows(2).take(5) {
            let ratio = w[1] as f64 / w[0] as f64;
            assert!((0.2..0.3).contains(&ratio), "{ratio}");
        }
        let avg: f64 = (0..1000)
            .map(|k| s.search_cost(&(k * 97)) as f64)
            .sum::<f64>()
            / 1000.0;
        // 이론값 근처: (log_4 n) / p ≈ 33. 상한만 느슨하게 본다.
        assert!(avg < 60.0, "{avg}");
    }
}
