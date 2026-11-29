//! Bw-트리의 핵심 아이디어: 논리 페이지 번호(PID) → 물리 포인터를
//! 잇는 매핑 테이블, 그리고 페이지를 제자리에서 고치지 않고 앞에
//! *델타 레코드*를 붙이는 갱신. 실제 Bw-트리는 매핑 테이블 칸을
//! 비교 후 교환(CAS) 한 번으로 바꿔 래치 없이 동작한다. 여기서는
//! 단일 스레드로 자료구조 모양만 재현한다.
use std::rc::Rc;

/// 델타 사슬의 한 마디. 불변이므로 `Rc`로 공유한다.
pub enum Delta<K, V> {
    Insert(K, V, Rc<Delta<K, V>>),
    Delete(K, Rc<Delta<K, V>>),
    /// 정렬된 기본 페이지.
    Base(Vec<(K, V)>),
}

/// 페이지 하나짜리 Bw-트리 잎 모형.
pub struct BwLeaf<K, V> {
    /// 매핑 테이블. 실제로는 `AtomicPtr` 배열이다.
    pub table: Vec<Rc<Delta<K, V>>>,
    /// 사슬이 이보다 길어지면 통합(consolidation)한다.
    pub limit: usize,
}

impl<K: Ord + Clone, V: Clone> BwLeaf<K, V> {
    pub fn new(limit: usize) -> Self {
        BwLeaf {
            table: vec![Rc::new(Delta::Base(vec![]))],
            limit,
        }
    }

    /// 사슬 길이(델타 수).
    pub fn chain_len(&self, pid: usize) -> usize {
        let mut n = 0;
        let mut d = &self.table[pid];
        loop {
            match &**d {
                Delta::Insert(_, _, nx) | Delta::Delete(_, nx) => {
                    n += 1;
                    d = nx;
                }
                Delta::Base(_) => return n,
            }
        }
    }

    /// 사슬을 앞에서부터 읽는다. 처음 만난 델타가 최신이다.
    /// 시간 $O(c + log b)$, $c$는 사슬 길이.
    pub fn get(&self, pid: usize, k: &K) -> Option<V> {
        let mut d = &self.table[pid];
        loop {
            match &**d {
                Delta::Insert(dk, v, nx) => {
                    if dk == k {
                        return Some(v.clone());
                    }
                    d = nx;
                }
                Delta::Delete(dk, nx) => {
                    if dk == k {
                        return None;
                    }
                    d = nx;
                }
                Delta::Base(b) => {
                    return b
                        .binary_search_by(|p| p.0.cmp(k))
                        .ok()
                        .map(|i| b[i].1.clone())
                }
            }
        }
    }

    /// 새 델타를 만들어 매핑 테이블 칸을 바꾼다(실제로는 CAS).
    pub fn upsert(&mut self, pid: usize, k: K, v: V) {
        let head = self.table[pid].clone();
        self.table[pid] = Rc::new(Delta::Insert(k, v, head));
        self.maybe_consolidate(pid);
    }

    pub fn delete(&mut self, pid: usize, k: K) {
        let head = self.table[pid].clone();
        self.table[pid] = Rc::new(Delta::Delete(k, head));
        self.maybe_consolidate(pid);
    }

    fn maybe_consolidate(&mut self, pid: usize) {
        if self.chain_len(pid) <= self.limit {
            return;
        }
        // 사슬을 거꾸로(오래된 것부터) 적용해 새 기본 페이지를 만든다.
        let mut ops = vec![];
        let mut d = self.table[pid].clone();
        let base = loop {
            let nx = match &*d {
                Delta::Insert(k, v, nx) => {
                    ops.push((k.clone(), Some(v.clone())));
                    nx.clone()
                }
                Delta::Delete(k, nx) => {
                    ops.push((k.clone(), None));
                    nx.clone()
                }
                Delta::Base(b) => break b.clone(),
            };
            d = nx;
        };
        let mut m: std::collections::BTreeMap<K, V> =
            base.into_iter().collect();
        for (k, v) in ops.into_iter().rev() {
            match v {
                Some(v) => m.insert(k, v),
                None => m.remove(&k),
            };
        }
        // 옛 사슬은 읽는 중인 스레드가 있을 수 있으므로 실제로는
        // 에포크 기반 회수(56장)로 나중에 해제한다. `Rc`가 대신한다.
        self.table[pid] = Rc::new(Delta::Base(m.into_iter().collect()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn random_vs_btreemap() {
        let mut rng = Rng::new(2013);
        let mut bw = BwLeaf::new(8);
        let mut m = BTreeMap::new();
        for step in 0..20_000u64 {
            let k = rng.below(300);
            match rng.below(3) {
                0 => {
                    bw.upsert(0, k, step);
                    m.insert(k, step);
                }
                1 => {
                    bw.delete(0, k);
                    m.remove(&k);
                }
                _ => assert_eq!(bw.get(0, &k), m.get(&k).copied()),
            }
            assert!(bw.chain_len(0) <= 8);
        }
    }

    #[test]
    fn old_snapshot_still_readable() {
        let mut bw = BwLeaf::new(2);
        bw.upsert(0, 1, "a");
        let snap = bw.table[0].clone(); // 읽는 스레드가 쥔 옛 포인터
        bw.upsert(0, 1, "b");
        bw.upsert(0, 2, "c");
        bw.upsert(0, 3, "d"); // 통합 발생
        assert_eq!(bw.get(0, &1), Some("b"));
        let Delta::Insert(k, v, _) = &*snap else {
            panic!()
        };
        assert_eq!((*k, *v), (1, "a"));
    }
}
