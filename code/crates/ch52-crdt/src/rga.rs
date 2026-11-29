//! RGA(Replicated Growable Array): 협업 편집용 시퀀스 CRDT.
use crate::ReplicaId;
use std::collections::{HashMap, HashSet};

/// 원소 식별자 = (람포트 시각, 복제본). 사전식으로 비교한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id {
    /// 람포트 시각.
    pub clock: u64,
    /// 만든 복제본.
    pub replica: ReplicaId,
}

/// 다른 복제본에 보낼 연산.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op<T> {
    /// `after` 바로 뒤(`None`이면 맨 앞)에 `id`로 `value` 삽입.
    Insert { id: Id, after: Option<Id>, value: T },
    /// `id` 원소를 묘비로 만든다.
    Delete { id: Id },
}

#[derive(Clone, Debug)]
struct Node<T> {
    id: Id,
    value: T,
    dead: bool,
}

/// RGA 복제본. 원소를 묘비 포함 평평한 배열로 보관한다.
/// 위치 찾기 O(n), 원격 삽입 O(n). 실전 구현은 트리로
/// 위치를 O(log n)에 찾는다.
#[derive(Clone, Debug)]
pub struct Rga<T> {
    me: ReplicaId,
    clock: u64,
    nodes: Vec<Node<T>>,
    index: HashMap<Id, usize>,
    pending: Vec<Op<T>>,
    seen: HashSet<Id>,
}

impl<T: Clone> Rga<T> {
    /// 복제본 `me`의 빈 문서.
    pub fn new(me: ReplicaId) -> Self {
        Self {
            me,
            clock: 0,
            nodes: Vec::new(),
            index: HashMap::new(),
            pending: Vec::new(),
            seen: HashSet::new(),
        }
    }

    /// 보이는 원소들.
    pub fn to_vec(&self) -> Vec<T> {
        self.nodes
            .iter()
            .filter(|n| !n.dead)
            .map(|n| n.value.clone())
            .collect()
    }

    /// 보이는 원소 수.
    pub fn len(&self) -> usize {
        self.nodes.iter().filter(|n| !n.dead).count()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 보이는 위치 `pos`의 원소 Id(묘비 건너뜀).
    fn visible_id(&self, pos: usize) -> Option<Id> {
        self.nodes.iter().filter(|n| !n.dead).nth(pos).map(|n| n.id)
    }

    /// 보이는 위치 `pos` 앞에 삽입하고 보낼 연산을 돌려준다.
    pub fn insert_local(&mut self, pos: usize, value: T) -> Op<T> {
        assert!(pos <= self.len(), "위치 범위 초과");
        let after = if pos == 0 {
            None
        } else {
            self.visible_id(pos - 1)
        };
        self.clock += 1;
        let id = Id {
            clock: self.clock,
            replica: self.me,
        };
        let op = Op::Insert { id, after, value };
        self.apply(op.clone());
        op
    }

    /// 보이는 위치 `pos`를 지우고 보낼 연산을 돌려준다.
    pub fn delete_local(&mut self, pos: usize) -> Op<T> {
        let id = self.visible_id(pos).expect("위치 범위 초과");
        let op = Op::Delete { id };
        self.apply(op.clone());
        op
    }

    /// 원격 연산을 받는다. 선행 원소가 아직 없으면 보류했다가
    /// 나중에 적용한다(인과 순서 보장). 중복 연산은 무시한다.
    pub fn receive(&mut self, op: Op<T>) {
        self.pending.push(op);
        loop {
            let ready = self.pending.iter().position(|o| self.ready(o));
            match ready {
                Some(k) => {
                    let o = self.pending.swap_remove(k);
                    self.apply(o);
                }
                None => break,
            }
        }
    }

    /// 보류 중인 연산 수.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    fn ready(&self, op: &Op<T>) -> bool {
        match op {
            Op::Insert { after, .. } => {
                after.map_or(true, |a| self.index.contains_key(&a))
            }
            Op::Delete { id } => self.index.contains_key(id),
        }
    }

    fn apply(&mut self, op: Op<T>) {
        match op {
            Op::Insert { id, after, value } => {
                if !self.seen.insert(id) {
                    return; // 멱등: 이미 받은 삽입
                }
                self.clock = self.clock.max(id.clock);
                let mut i = match after {
                    None => 0,
                    Some(a) => self.index[&a] + 1,
                };
                // 핵심 규칙: 더 큰 Id를 가진 원소(와 그 자손)를
                // 건너뛴다. 자손의 Id는 조상보다 반드시 크다.
                while i < self.nodes.len() && self.nodes[i].id > id {
                    i += 1;
                }
                let node = Node {
                    id,
                    value,
                    dead: false,
                };
                self.nodes.insert(i, node);
                for (k, n) in self.nodes.iter().enumerate().skip(i) {
                    self.index.insert(n.id, k);
                }
            }
            Op::Delete { id } => {
                let k = self.index[&id];
                self.nodes[k].dead = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    fn text(r: &Rga<char>) -> String {
        r.to_vec().into_iter().collect()
    }

    #[test]
    fn concurrent_inserts_same_spot() {
        let mut a = Rga::new(1);
        let mut b = Rga::new(2);
        let o1 = a.insert_local(0, 'H');
        b.receive(o1);
        let x = a.insert_local(1, 'A');
        let y = b.insert_local(1, 'B');
        a.receive(y);
        b.receive(x);
        assert_eq!(text(&a), text(&b));
        assert_eq!(text(&a), "HBA"); // 같은 시각이면 복제본 2가 앞
    }

    #[test]
    fn out_of_order_delivery_is_buffered() {
        let mut a = Rga::new(1);
        let o1 = a.insert_local(0, 'x');
        let o2 = a.insert_local(1, 'y');
        let o3 = a.delete_local(0);
        let mut b = Rga::new(2);
        b.receive(o3.clone());
        b.receive(o2.clone());
        assert_eq!(b.pending(), 2);
        b.receive(o1.clone());
        b.receive(o2); // 중복
        assert_eq!(b.pending(), 0);
        assert_eq!(text(&b), "y");
        assert_eq!(text(&a), "y");
    }

    #[test]
    fn single_replica_matches_vec() {
        let mut rng = XorShift(5);
        let mut r = Rga::new(0);
        let mut v: Vec<u64> = Vec::new();
        for _ in 0..2000 {
            if v.is_empty() || rng.below(3) != 0 {
                let p = rng.below(v.len() as u64 + 1) as usize;
                let x = rng.next_u64();
                r.insert_local(p, x);
                v.insert(p, x);
            } else {
                let p = rng.below(v.len() as u64) as usize;
                r.delete_local(p);
                v.remove(p);
            }
        }
        assert_eq!(r.to_vec(), v);
    }

    #[test]
    fn random_replicas_converge() {
        let mut rng = XorShift(777);
        for _ in 0..40 {
            let n = 3;
            let mut reps: Vec<Rga<u64>> = (0..n).map(Rga::new).collect();
            // 각 복제본으로 가는 우편함(무작위 순서로 꺼낸다).
            let mut inbox: Vec<Vec<Op<u64>>> = vec![Vec::new(); n as usize];
            for step in 0..200u64 {
                let i = rng.below(n as u64) as usize;
                if rng.below(4) == 0 && !inbox[i].is_empty() {
                    let k = rng.below(inbox[i].len() as u64) as usize;
                    let op = inbox[i].swap_remove(k);
                    reps[i].receive(op);
                    continue;
                }
                let len = reps[i].len();
                let op = if len == 0 || rng.below(3) != 0 {
                    let p = rng.below(len as u64 + 1) as usize;
                    reps[i].insert_local(p, step)
                } else {
                    let p = rng.below(len as u64) as usize;
                    reps[i].delete_local(p)
                };
                for (j, b) in inbox.iter_mut().enumerate() {
                    if j != i {
                        b.push(op.clone());
                    }
                }
            }
            for i in 0..n as usize {
                while let Some(op) = inbox[i].pop() {
                    reps[i].receive(op);
                }
                assert_eq!(reps[i].pending(), 0);
            }
            assert_eq!(reps[0].to_vec(), reps[1].to_vec());
            assert_eq!(reps[1].to_vec(), reps[2].to_vec());
        }
    }
}
