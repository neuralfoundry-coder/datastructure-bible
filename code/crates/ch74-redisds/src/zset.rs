//! 정렬 집합(sorted set) 축소판: 스킵 리스트 + 해시 표.
//!
//! 레디스 `zskiplist`처럼 각 전진 포인터에 *건너뛰는 거리*(span)를
//! 붙여 순위(ZRANK)를 O(log n) 기대 시간에 구한다. 노드는 아레나
//! `Vec`에 두고 인덱스로 잇는다(unsafe 없음).
use crate::Rng;
use std::collections::HashMap;

const MAX_LEVEL: usize = 32;
const NIL: usize = usize::MAX;

#[derive(Debug, Clone)]
struct Node {
    score: f64,
    member: String,
    next: Vec<usize>,
    span: Vec<usize>,
}

/// 점수 오름차순, 같은 점수는 멤버 사전순인 정렬 집합.
#[derive(Debug)]
pub struct ZSet {
    nodes: Vec<Node>,
    free: Vec<usize>,
    level: usize,
    len: usize,
    dict: HashMap<String, f64>,
    rng: Rng,
}

fn less(s1: f64, m1: &str, s2: f64, m2: &str) -> bool {
    s1 < s2 || (s1 == s2 && m1 < m2)
}

impl Default for ZSet {
    fn default() -> Self {
        Self::new()
    }
}

impl ZSet {
    /// 빈 집합. 노드 0은 머리(head) 감시 노드다.
    pub fn new() -> Self {
        let head = Node {
            score: f64::NEG_INFINITY,
            member: String::new(),
            next: vec![NIL; MAX_LEVEL],
            span: vec![0; MAX_LEVEL],
        };
        ZSet {
            nodes: vec![head],
            free: Vec::new(),
            level: 1,
            len: 0,
            dict: HashMap::new(),
            rng: Rng::new(0x5eed),
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 레디스와 같이 p = 1/4로 층을 고른다.
    fn random_level(&mut self) -> usize {
        let mut l = 1;
        while l < MAX_LEVEL && self.rng.below(4) == 0 {
            l += 1;
        }
        l
    }

    /// ZSCORE. 해시 표로 O(1) 기대.
    pub fn score(&self, m: &str) -> Option<f64> {
        self.dict.get(m).copied()
    }

    /// ZADD. 이미 있으면 점수를 바꾼다(지우고 다시 넣기).
    /// 새로 들어갔으면 `true`. O(log n) 기대.
    pub fn add(&mut self, m: &str, s: f64) -> bool {
        assert!(!s.is_nan(), "NaN 점수는 순서가 없다");
        let fresh = match self.dict.get(m) {
            Some(&old) => {
                if old == s {
                    return false;
                }
                self.sl_delete(old, m);
                false
            }
            None => true,
        };
        self.dict.insert(m.to_string(), s);
        self.sl_insert(s, m);
        fresh
    }

    /// ZREM. O(log n) 기대.
    pub fn remove(&mut self, m: &str) -> bool {
        match self.dict.remove(m) {
            Some(s) => {
                self.sl_delete(s, m);
                true
            }
            None => false,
        }
    }

    fn sl_insert(&mut self, s: f64, m: &str) {
        let mut update = [0usize; MAX_LEVEL];
        let mut rank = [0usize; MAX_LEVEL];
        let mut x = 0;
        for i in (0..self.level).rev() {
            rank[i] = if i == self.level - 1 { 0 } else { rank[i + 1] };
            loop {
                let nx = self.nodes[x].next[i];
                if nx != NIL
                    && less(
                        self.nodes[nx].score,
                        &self.nodes[nx].member,
                        s,
                        m,
                    )
                {
                    rank[i] += self.nodes[x].span[i];
                    x = nx;
                } else {
                    break;
                }
            }
            update[i] = x;
        }
        let lvl = self.random_level();
        if lvl > self.level {
            for i in self.level..lvl {
                rank[i] = 0;
                update[i] = 0;
                self.nodes[0].span[i] = self.len;
            }
            self.level = lvl;
        }
        let node = Node {
            score: s,
            member: m.to_string(),
            next: vec![NIL; lvl],
            span: vec![0; lvl],
        };
        let id = match self.free.pop() {
            Some(f) => {
                self.nodes[f] = node;
                f
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() - 1
            }
        };
        for i in 0..lvl {
            let u = update[i];
            self.nodes[id].next[i] = self.nodes[u].next[i];
            self.nodes[u].next[i] = id;
            let us = self.nodes[u].span[i];
            self.nodes[id].span[i] = us - (rank[0] - rank[i]);
            self.nodes[u].span[i] = rank[0] - rank[i] + 1;
        }
        for i in lvl..self.level {
            self.nodes[update[i]].span[i] += 1;
        }
        self.len += 1;
    }

    fn sl_delete(&mut self, s: f64, m: &str) {
        let mut update = [0usize; MAX_LEVEL];
        let mut x = 0;
        for i in (0..self.level).rev() {
            loop {
                let nx = self.nodes[x].next[i];
                if nx != NIL
                    && less(
                        self.nodes[nx].score,
                        &self.nodes[nx].member,
                        s,
                        m,
                    )
                {
                    x = nx;
                } else {
                    break;
                }
            }
            update[i] = x;
        }
        let t = self.nodes[x].next[0];
        debug_assert!(t != NIL && self.nodes[t].member == m);
        for i in 0..self.level {
            let u = update[i];
            if self.nodes[u].next[i] == t {
                self.nodes[u].span[i] += self.nodes[t].span[i];
                self.nodes[u].span[i] -= 1;
                self.nodes[u].next[i] = self.nodes[t].next[i];
            } else {
                self.nodes[u].span[i] -= 1;
            }
        }
        while self.level > 1 && self.nodes[0].next[self.level - 1] == NIL {
            self.level -= 1;
        }
        self.free.push(t);
        self.len -= 1;
    }

    /// ZRANK: 0부터 센 순위. span을 더하며 내려간다.
    /// O(log n) 기대.
    pub fn rank(&self, m: &str) -> Option<usize> {
        let s = *self.dict.get(m)?;
        let mut x = 0;
        let mut r = 0;
        for i in (0..self.level).rev() {
            loop {
                let nx = self.nodes[x].next[i];
                if nx == NIL {
                    break;
                }
                let n = &self.nodes[nx];
                if less(n.score, &n.member, s, m) || n.member == m {
                    r += self.nodes[x].span[i];
                    x = nx;
                    if n.member == m {
                        return Some(r - 1);
                    }
                } else {
                    break;
                }
            }
        }
        None
    }

    /// ZRANGE start..=stop(순위 기준). O(log n + k) 기대.
    pub fn range(&self, start: usize, stop: usize) -> Vec<(String, f64)> {
        let mut out = Vec::new();
        if start >= self.len || start > stop {
            return out;
        }
        // span으로 start+1번째 노드까지 내려간다.
        let target = start + 1;
        let mut x = 0;
        let mut r = 0;
        for i in (0..self.level).rev() {
            while self.nodes[x].next[i] != NIL
                && r + self.nodes[x].span[i] <= target
            {
                r += self.nodes[x].span[i];
                x = self.nodes[x].next[i];
            }
        }
        let mut k = start;
        while x != NIL && k <= stop {
            out.push((self.nodes[x].member.clone(), self.nodes[x].score));
            x = self.nodes[x].next[0];
            k += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[derive(PartialEq, PartialOrd)]
    struct Key(f64, String);
    impl Eq for Key {}
    impl Ord for Key {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            self.partial_cmp(o).unwrap()
        }
    }

    #[test]
    fn basics() {
        let mut z = ZSet::new();
        assert!(z.range(0, 10).is_empty());
        assert!(z.add("kim", 3.0));
        assert!(z.add("lee", 1.0));
        assert!(z.add("park", 3.0));
        assert!(!z.add("lee", 5.0));
        assert_eq!(z.rank("lee"), Some(2));
        assert_eq!(z.rank("kim"), Some(0));
        assert_eq!(z.range(1, 5).len(), 2);
        assert!(z.remove("kim"));
        assert_eq!(z.rank("park"), Some(0));
        assert_eq!(z.rank("nobody"), None);
    }

    #[test]
    fn random_vs_btreeset() {
        let mut r = Rng::new(1990);
        let mut z = ZSet::new();
        let mut set: BTreeSet<Key> = BTreeSet::new();
        let mut sc: HashMap<String, f64> = HashMap::new();
        for _ in 0..20_000 {
            let m = format!("m{}", r.below(300));
            match r.below(4) {
                0 | 1 => {
                    let s = r.below(50) as f64;
                    let fresh = !sc.contains_key(&m);
                    if let Some(old) = sc.insert(m.clone(), s) {
                        set.remove(&Key(old, m.clone()));
                    }
                    set.insert(Key(s, m.clone()));
                    assert_eq!(z.add(&m, s), fresh);
                }
                2 => {
                    let had = sc.remove(&m);
                    if let Some(old) = had {
                        set.remove(&Key(old, m.clone()));
                    }
                    assert_eq!(z.remove(&m), had.is_some());
                }
                _ => {
                    let want = sc
                        .get(&m)
                        .map(|&s| set.range(..Key(s, m.clone())).count());
                    assert_eq!(z.rank(&m), want);
                    let a = r.below(320) as usize;
                    let b = a + r.below(10) as usize;
                    let want: Vec<_> = set
                        .iter()
                        .skip(a)
                        .take(b - a + 1)
                        .map(|k| (k.1.clone(), k.0))
                        .collect();
                    assert_eq!(z.range(a, b), want);
                }
            }
            assert_eq!(z.len(), set.len());
        }
    }
}
