//! G-카운터와 PN-카운터.
use crate::{CvRdt, ReplicaId};
use std::collections::BTreeMap;

/// 증가만 하는 카운터. 복제본마다 자기 칸만 올린다.
/// 공간 O(복제본 수), `value`·`merge` O(복제본 수).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GCounter {
    slots: BTreeMap<ReplicaId, u64>,
}

impl GCounter {
    /// 빈 카운터.
    pub fn new() -> Self {
        Self::default()
    }
    /// 복제본 `r`이 `by`만큼 올린다. O(log 복제본 수).
    pub fn increment(&mut self, r: ReplicaId, by: u64) {
        let s = self.slots.entry(r).or_insert(0);
        *s = s.checked_add(by).expect("카운터 넘침");
    }
    /// 전체 값 = 모든 칸의 합.
    pub fn value(&self) -> u64 {
        self.slots.values().sum()
    }
    /// 부분 순서: 모든 칸이 `other` 이하인가.
    pub fn le(&self, other: &Self) -> bool {
        self.slots
            .iter()
            .all(|(r, v)| other.slots.get(r).copied().unwrap_or(0) >= *v)
    }
}

impl CvRdt for GCounter {
    /// 칸별 최댓값. 결합·교환·멱등.
    fn merge(&mut self, other: &Self) {
        for (r, v) in &other.slots {
            let s = self.slots.entry(*r).or_insert(0);
            *s = (*s).max(*v);
        }
    }
}

/// 증가·감소 카운터 = G-카운터 두 개(P, N)의 차.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PnCounter {
    p: GCounter,
    n: GCounter,
}

impl PnCounter {
    /// 빈 카운터.
    pub fn new() -> Self {
        Self::default()
    }
    /// 복제본 `r`에서 `d`만큼 더한다(음수 가능).
    pub fn add(&mut self, r: ReplicaId, d: i64) {
        if d >= 0 {
            self.p.increment(r, d as u64);
        } else {
            self.n.increment(r, d.unsigned_abs());
        }
    }
    /// 현재 값 P − N.
    pub fn value(&self) -> i64 {
        self.p.value() as i64 - self.n.value() as i64
    }
}

impl CvRdt for PnCounter {
    fn merge(&mut self, other: &Self) {
        self.p.merge(&other.p);
        self.n.merge(&other.n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn empty_and_single() {
        let mut c = GCounter::new();
        assert_eq!(c.value(), 0);
        c.increment(1, 5);
        let snapshot = c.clone();
        c.merge(&snapshot); // 멱등
        assert_eq!(c.value(), 5);
    }

    #[test]
    fn laws_hold_on_random_states() {
        let mut rng = XorShift(42);
        for _ in 0..200 {
            let mk = |rng: &mut XorShift| {
                let mut c = PnCounter::new();
                for _ in 0..rng.below(8) {
                    let r = rng.below(4) as u32;
                    c.add(r, rng.below(21) as i64 - 10);
                }
                c
            };
            let (a, b, c) = (mk(&mut rng), mk(&mut rng), mk(&mut rng));
            let mut ab = a.clone();
            ab.merge(&b);
            let mut ba = b.clone();
            ba.merge(&a);
            assert_eq!(ab, ba, "교환 법칙");
            let mut ab_c = ab.clone();
            ab_c.merge(&c);
            let mut bc = b.clone();
            bc.merge(&c);
            let mut a_bc = a.clone();
            a_bc.merge(&bc);
            assert_eq!(ab_c, a_bc, "결합 법칙");
            let mut aa = a.clone();
            aa.merge(&a);
            assert_eq!(aa, a, "멱등 법칙");
        }
    }

    #[test]
    fn replicas_converge_to_sequential_sum() {
        let mut rng = XorShift(7);
        let mut reps = vec![PnCounter::new(); 4];
        let mut naive: i64 = 0;
        for _ in 0..2000 {
            let i = rng.below(4) as usize;
            if rng.below(3) == 0 {
                let j = rng.below(4) as usize;
                let other = reps[j].clone();
                reps[i].merge(&other);
            } else {
                let d = rng.below(11) as i64 - 5;
                reps[i].add(i as u32, d);
                naive += d;
            }
        }
        // 모두에게 퍼뜨린다(가십 두 바퀴).
        for _ in 0..2 {
            for i in 0..4 {
                for j in 0..4 {
                    let o = reps[j].clone();
                    reps[i].merge(&o);
                }
            }
        }
        for r in &reps {
            assert_eq!(r.value(), naive);
        }
        assert!(reps[0].p.le(&reps[1].p));
    }
}
