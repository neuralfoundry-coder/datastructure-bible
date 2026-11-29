//! 피보나치 힙(Fibonacci heap, Fredman–Tarjan 1984/1987).
//! 노드를 벡터(아레나)에 두고 인덱스로 연결한다. 형제들은
//! 원형 이중 연결 리스트(left/right)로 묶인다.

const NIL: usize = usize::MAX;

/// 넣은 원소를 가리키는 손잡이. `decrease_key`에 쓴다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle(usize);

impl Handle {
    /// push 순서대로 0, 1, 2, ...로 매겨지는 번호.
    pub fn index(self) -> usize {
        self.0
    }
}

struct Node<K> {
    key: K,
    parent: usize,
    child: usize,
    left: usize,
    right: usize,
    degree: usize,
    /// 부모가 된 뒤 자식을 하나 잃었는가.
    mark: bool,
    alive: bool,
}

/// 감소 키가 실패하는 이유.
#[derive(Debug, PartialEq, Eq)]
pub enum DecreaseError {
    /// 이미 꺼낸 원소의 손잡이다.
    Removed,
    /// 새 키가 원래 키보다 크다.
    Larger,
}

/// 피보나치 최소 힙.
///
/// - push, peek, decrease_key: 상각 O(1)
/// - pop: 상각 O(log n)
///
/// 꺼낸 노드의 칸은 재사용하지 않는다(손잡이 오용을 막기 위해).
pub struct FibHeap<K: Ord + Clone> {
    nodes: Vec<Node<K>>,
    min: usize,
    len: usize,
    /// 분석용 카운터: 지금까지 일어난 link(잇기) 횟수.
    pub links: usize,
    /// 분석용 카운터: 지금까지 일어난 cut(자르기) 횟수.
    pub cuts: usize,
}

impl<K: Ord + Clone> Default for FibHeap<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Clone> FibHeap<K> {
    /// 빈 힙.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            min: NIL,
            len: 0,
            links: 0,
            cuts: 0,
        }
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 원소의 현재 키. 꺼낸 원소면 None.
    pub fn key(&self, h: Handle) -> Option<&K> {
        let n = self.nodes.get(h.0)?;
        n.alive.then_some(&n.key)
    }

    /// x를 원형 리스트에서 떼어 낸다(x 자신의 포인터는 그대로).
    fn unlink(&mut self, x: usize) {
        let (l, r) = (self.nodes[x].left, self.nodes[x].right);
        self.nodes[l].right = r;
        self.nodes[r].left = l;
    }

    /// x를 `at` 오른쪽에 끼운다.
    fn insert_after(&mut self, at: usize, x: usize) {
        let r = self.nodes[at].right;
        self.nodes[x].left = at;
        self.nodes[x].right = r;
        self.nodes[at].right = x;
        self.nodes[r].left = x;
    }

    /// x를 뿌리 리스트에 넣고 min을 갱신한다. O(1).
    fn add_root(&mut self, x: usize) {
        self.nodes[x].parent = NIL;
        if self.min == NIL {
            self.nodes[x].left = x;
            self.nodes[x].right = x;
            self.min = x;
        } else {
            self.insert_after(self.min, x);
            if self.nodes[x].key < self.nodes[self.min].key {
                self.min = x;
            }
        }
    }

    /// 원형 리스트를 벡터로 모은다.
    fn ring(&self, start: usize) -> Vec<usize> {
        let mut v = Vec::new();
        if start == NIL {
            return v;
        }
        let mut c = start;
        loop {
            v.push(c);
            c = self.nodes[c].right;
            if c == start {
                return v;
            }
        }
    }

    /// 원소를 넣는다. 뿌리 리스트에 붙이기만 한다. 최악 O(1).
    pub fn push(&mut self, key: K) -> Handle {
        let i = self.nodes.len();
        self.nodes.push(Node {
            key,
            parent: NIL,
            child: NIL,
            left: i,
            right: i,
            degree: 0,
            mark: false,
            alive: true,
        });
        self.add_root(i);
        self.len += 1;
        Handle(i)
    }

    /// 최솟값을 본다. O(1).
    pub fn peek(&self) -> Option<(Handle, &K)> {
        (self.min != NIL)
            .then(|| (Handle(self.min), &self.nodes[self.min].key))
    }

    /// 최솟값을 꺼낸다. 자식들을 뿌리로 올리고 통합(consolidate)한다.
    pub fn pop(&mut self) -> Option<(Handle, K)> {
        let z = self.min;
        if z == NIL {
            return None;
        }
        for c in self.ring(self.nodes[z].child) {
            self.nodes[c].mark = false;
            self.insert_after(z, c);
            self.nodes[c].parent = NIL;
        }
        self.nodes[z].child = NIL;
        let next = self.nodes[z].right;
        self.unlink(z);
        self.nodes[z].alive = false;
        self.len -= 1;
        if next == z {
            self.min = NIL;
        } else {
            self.min = next;
            self.consolidate();
        }
        Some((Handle(z), self.nodes[z].key.clone()))
    }

    /// y를 x의 자식으로 만든다(key[x] <= key[y]).
    fn link(&mut self, y: usize, x: usize) {
        self.links += 1;
        self.nodes[y].parent = x;
        self.nodes[y].mark = false;
        let c = self.nodes[x].child;
        if c == NIL {
            self.nodes[y].left = y;
            self.nodes[y].right = y;
            self.nodes[x].child = y;
        } else {
            self.insert_after(c, y);
        }
        self.nodes[x].degree += 1;
    }

    /// 같은 차수의 뿌리가 남지 않을 때까지 잇는다.
    fn consolidate(&mut self) {
        let roots = self.ring(self.min);
        let mut by_degree: Vec<usize> = Vec::new();
        for w in roots {
            let mut x = w;
            let mut d = self.nodes[x].degree;
            loop {
                if d >= by_degree.len() {
                    by_degree.resize(d + 1, NIL);
                }
                let y = by_degree[d];
                if y == NIL {
                    break;
                }
                let (mut a, mut b) = (x, y);
                if self.nodes[b].key < self.nodes[a].key {
                    std::mem::swap(&mut a, &mut b);
                }
                self.link(b, a);
                by_degree[d] = NIL;
                x = a;
                d += 1;
            }
            by_degree[d] = x;
        }
        // 남은 뿌리들로 뿌리 리스트를 새로 만든다.
        self.min = NIL;
        for r in by_degree.into_iter().filter(|&r| r != NIL) {
            self.add_root(r);
        }
    }

    /// 키를 줄인다. 힙 순서가 깨지면 잘라서 뿌리로 올리고,
    /// 표시된 조상을 연쇄적으로 자른다(cascading cut). 상각 O(1).
    pub fn decrease_key(
        &mut self,
        h: Handle,
        key: K,
    ) -> Result<(), DecreaseError> {
        let x = h.0;
        if x >= self.nodes.len() || !self.nodes[x].alive {
            return Err(DecreaseError::Removed);
        }
        if key > self.nodes[x].key {
            return Err(DecreaseError::Larger);
        }
        self.nodes[x].key = key;
        let y = self.nodes[x].parent;
        if y != NIL && self.nodes[x].key < self.nodes[y].key {
            self.cut(x, y);
            self.cascading_cut(y);
        }
        if self.nodes[x].key < self.nodes[self.min].key {
            self.min = x;
        }
        Ok(())
    }

    /// x를 부모 y에서 떼어 뿌리 리스트로 옮긴다.
    fn cut(&mut self, x: usize, y: usize) {
        self.cuts += 1;
        if self.nodes[x].right == x {
            self.nodes[y].child = NIL;
        } else {
            if self.nodes[y].child == x {
                self.nodes[y].child = self.nodes[x].right;
            }
            self.unlink(x);
        }
        self.nodes[y].degree -= 1;
        self.nodes[x].mark = false;
        self.add_root(x);
    }

    fn cascading_cut(&mut self, mut y: usize) {
        loop {
            let z = self.nodes[y].parent;
            if z == NIL {
                return;
            }
            if !self.nodes[y].mark {
                self.nodes[y].mark = true;
                return;
            }
            self.cut(y, z);
            y = z;
        }
    }

    /// 뿌리 개수와 최대 차수(분석·시각화용).
    pub fn shape(&self) -> (usize, usize) {
        let roots = self.ring(self.min);
        let maxd = roots.iter().map(|&r| self.nodes[r].degree).max();
        (roots.len(), maxd.unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::BTreeSet;

    /// push / pop / decrease_key 무작위 시퀀스를
    /// (키, 손잡이) 순서 집합과 비교한다.
    #[test]
    fn random_against_btreeset() {
        let mut rng = Rng(7);
        let mut h = FibHeap::new();
        let mut set: BTreeSet<(u64, usize)> = BTreeSet::new();
        let mut live: Vec<Handle> = Vec::new();
        for _ in 0..60_000 {
            match rng.next() % 10 {
                0..=3 => {
                    let k = rng.next() % 100_000;
                    let hd = h.push(k);
                    set.insert((k, hd.0));
                    live.push(hd);
                }
                4..=6 if !live.is_empty() => {
                    let i = (rng.next() as usize) % live.len();
                    let hd = live[i];
                    let Some(&old) = h.key(hd) else {
                        live.swap_remove(i);
                        continue;
                    };
                    let new = old - rng.next() % (old + 1);
                    h.decrease_key(hd, new).unwrap();
                    set.remove(&(old, hd.0));
                    set.insert((new, hd.0));
                }
                _ => {
                    // 같은 키가 여럿이면 어느 것이 나와도 된다.
                    let want = set.first().map(|p| p.0);
                    let got = h.pop();
                    assert_eq!(got.as_ref().map(|p| p.1), want);
                    if let Some((hd, k)) = got {
                        assert!(set.remove(&(k, hd.0)));
                    }
                }
            }
            assert_eq!(h.len(), set.len());
            let top = h.peek().map(|(_, k)| *k);
            assert_eq!(top, set.first().map(|p| p.0));
        }
    }

    #[test]
    fn errors_and_empty() {
        let mut h: FibHeap<i32> = FibHeap::new();
        assert!(h.pop().is_none());
        let a = h.push(5);
        assert_eq!(h.decrease_key(a, 9), Err(DecreaseError::Larger));
        assert_eq!(h.pop().map(|p| p.1), Some(5));
        assert_eq!(h.decrease_key(a, 1), Err(DecreaseError::Removed));
        assert!(h.is_empty());
    }

    /// 꺼내기 뒤 최대 차수는 log_phi n 정도로 제한된다.
    #[test]
    fn degree_bound() {
        let mut h = FibHeap::new();
        let mut hs = Vec::new();
        let n = 1 << 14;
        for i in 0..n {
            hs.push(h.push(n + i));
        }
        h.pop();
        let mut rng = Rng(3);
        for _ in 0..4000 {
            let x = hs[(rng.next() as usize) % hs.len()];
            if let Some(&k) = h.key(x) {
                h.decrease_key(x, k / 2).unwrap();
            }
            if rng.next() % 4 == 0 {
                h.pop();
                let (_, d) = h.shape();
                let bound = (h.len() as f64).ln() / 1.618f64.ln();
                assert!((d as f64) <= bound + 2.0);
            }
        }
    }
}
