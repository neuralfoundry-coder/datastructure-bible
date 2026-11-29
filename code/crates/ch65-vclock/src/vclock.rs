//! 벡터 시계(vector clock). 행위자 이름 -> 카운터의 정렬 맵.

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// 두 시계의 인과 관계.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Before,
    After,
    Equal,
    Concurrent,
}

/// 벡터 시계. 없는 항목은 0으로 본다.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VClock {
    map: BTreeMap<String, u64>,
}

impl VClock {
    /// 모든 항목이 0인 시계.
    pub fn new() -> Self {
        Self::default()
    }

    /// 행위자의 카운터 값. O(log n).
    pub fn get(&self, actor: &str) -> u64 {
        self.map.get(actor).copied().unwrap_or(0)
    }

    /// 로컬 사건: 자기 항목을 1 올리고 새 값을 돌려준다.
    pub fn tick(&mut self, actor: &str) -> u64 {
        let c = self.map.entry(actor.to_string()).or_insert(0);
        *c += 1;
        *c
    }

    /// 항목별 최댓값(합류, join). O(n + m).
    pub fn merge(&mut self, other: &VClock) {
        for (a, &c) in &other.map {
            let e = self.map.entry(a.clone()).or_insert(0);
            *e = (*e).max(c);
        }
    }

    /// 메시지 수신: 합류한 뒤 자기 항목을 올린다.
    pub fn receive(&mut self, actor: &str, msg: &VClock) {
        self.merge(msg);
        self.tick(actor);
    }

    /// 모든 항목에서 self <= other 인가. O(n + m).
    pub fn le(&self, other: &VClock) -> bool {
        self.map.iter().all(|(a, &c)| c <= other.get(a))
    }

    /// 인과 비교. O(n + m).
    pub fn compare(&self, other: &VClock) -> Order {
        match (self.le(other), other.le(self)) {
            (true, true) => Order::Equal,
            (true, false) => Order::Before,
            (false, true) => Order::After,
            (false, false) => Order::Concurrent,
        }
    }

    /// 항목 수(0이 아닌 행위자 수).
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

impl PartialOrd for VClock {
    /// 부분 순서. 동시(concurrent)면 None.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.compare(other) {
            Order::Before => Some(Ordering::Less),
            Order::After => Some(Ordering::Greater),
            Order::Equal => Some(Ordering::Equal),
            Order::Concurrent => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_relations() {
        let mut a = VClock::new();
        let b = a.clone();
        assert_eq!(a.compare(&b), Order::Equal);
        a.tick("p");
        assert_eq!(a.compare(&b), Order::After);
        let mut c = b.clone();
        c.tick("q");
        assert_eq!(a.compare(&c), Order::Concurrent);
        assert!(a.partial_cmp(&c).is_none());
        c.receive("q", &a);
        assert_eq!(a.compare(&c), Order::Before);
        assert!(a < c);
    }

    /// 무작위 메시지 전달 실행에서, 벡터 시계 비교가 사건 사이의
    /// 실제 happened-before(전이 폐포로 계산)와 정확히 같은지 본다.
    #[test]
    fn matches_happened_before_closure() {
        let procs = ["a", "b", "c", "d"];
        let mut clocks = vec![VClock::new(); 4];
        // 사건마다 (시계, 직전 사건 번호들)
        let mut events: Vec<VClock> = Vec::new();
        let mut preds: Vec<Vec<usize>> = Vec::new();
        let mut last: Vec<Option<usize>> = vec![None; 4];
        let mut inbox: Vec<(usize, usize, VClock)> = Vec::new();
        let mut s = 12345u64;
        for _ in 0..300 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            let p = (s >> 33) as usize % 4;
            let mut pr: Vec<usize> = last[p].into_iter().collect();
            if (s >> 40) % 3 == 0 && !inbox.is_empty() {
                let i = (s >> 20) as usize % inbox.len();
                let (to, from_ev, vc) = inbox.swap_remove(i);
                let p = to;
                pr = last[p].into_iter().collect();
                pr.push(from_ev);
                clocks[p].receive(procs[p], &vc);
                events.push(clocks[p].clone());
                preds.push(pr);
                last[p] = Some(events.len() - 1);
                continue;
            }
            clocks[p].tick(procs[p]);
            events.push(clocks[p].clone());
            preds.push(pr);
            last[p] = Some(events.len() - 1);
            if (s >> 45) % 2 == 0 {
                let to = (s >> 50) as usize % 4;
                if to != p {
                    inbox.push((to, events.len() - 1, clocks[p].clone()));
                }
            }
        }
        let n = events.len();
        // reach[i][j]: i -> j 경로가 있는가(i 가 j 보다 먼저)
        let mut reach = vec![vec![false; n]; n];
        for j in 0..n {
            for &i in &preds[j] {
                reach[i][j] = true;
                for k in 0..i {
                    if reach[k][i] {
                        reach[k][j] = true;
                    }
                }
            }
        }
        for i in 0..n {
            for j in 0..n {
                let want = if i == j {
                    Order::Equal
                } else if reach[i][j] {
                    Order::Before
                } else if reach[j][i] {
                    Order::After
                } else {
                    Order::Concurrent
                };
                assert_eq!(events[i].compare(&events[j]), want);
            }
        }
    }
}
