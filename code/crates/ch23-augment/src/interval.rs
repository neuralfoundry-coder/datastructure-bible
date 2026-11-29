//! 구간 트리(interval tree): 왼쪽 끝으로 정렬한 증강 트립에
//! "부분 트리 안 오른쪽 끝의 최댓값(max_hi)"을 증강한다.
//! 닫힌 구간 [lo, hi]를 다룬다.

use crate::treap::{AugTreap, Link, Measure};

/// 닫힌 구간. 같은 구간을 여러 번 넣을 수 있도록 id를 둔다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval {
    pub lo: i64,
    pub hi: i64,
    pub id: u32,
}

impl Interval {
    /// lo > hi이면 None.
    pub fn new(lo: i64, hi: i64, id: u32) -> Option<Self> {
        (lo <= hi).then_some(Interval { lo, hi, id })
    }

    /// 두 닫힌 구간이 겹치는지. O(1).
    pub fn overlaps(&self, lo: i64, hi: i64) -> bool {
        self.lo <= hi && lo <= self.hi
    }
}

/// 증강 규칙: 부분 트리의 hi 최댓값.
pub struct MaxHi;

impl Measure<Interval> for MaxHi {
    type Agg = i64;
    fn identity() -> i64 {
        i64::MIN
    }
    fn measure(k: &Interval) -> i64 {
        k.hi
    }
    fn combine(a: &i64, b: &i64) -> i64 {
        *a.max(b)
    }
}

/// 구간 트리.
pub struct IntervalTree {
    t: AugTreap<Interval, MaxHi>,
}

impl IntervalTree {
    /// 빈 트리.
    pub fn new(seed: u64) -> Self {
        IntervalTree {
            t: AugTreap::new(seed),
        }
    }

    /// 구간 수. O(1).
    pub fn len(&self) -> usize {
        self.t.len()
    }

    /// 비었는지. O(1).
    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// 삽입. 기대 O(log n).
    pub fn insert(&mut self, iv: Interval) -> bool {
        self.t.insert(iv)
    }

    /// 삭제. 기대 O(log n).
    pub fn remove(&mut self, iv: &Interval) -> bool {
        self.t.remove(iv)
    }

    /// [lo, hi]와 겹치는 구간 하나(CLRS INTERVAL-SEARCH).
    /// 기대 O(log n).
    pub fn find_any(&self, lo: i64, hi: i64) -> Option<Interval> {
        let mut cur = &self.t.root;
        while let Some(n) = cur {
            if n.key.overlaps(lo, hi) {
                return Some(n.key);
            }
            // 왼쪽에 lo 이상까지 뻗는 구간이 있으면 왼쪽으로 간다.
            // 그런데도 왼쪽에 답이 없으면 오른쪽에도 없다(본문 정리).
            let left_max = n.left.as_ref().map_or(i64::MIN, |l| l.agg);
            cur = if left_max >= lo { &n.left } else { &n.right };
        }
        None
    }

    /// [lo, hi]와 겹치는 모든 구간을 lo 순서로. O(min(n, k log n)).
    pub fn find_all(&self, lo: i64, hi: i64) -> Vec<Interval> {
        fn go(
            t: &Link<Interval, i64>,
            lo: i64,
            hi: i64,
            out: &mut Vec<Interval>,
        ) {
            let Some(n) = t else { return };
            if n.agg < lo {
                return; // 이 부분 트리 어떤 구간도 lo까지 오지 못한다.
            }
            go(&n.left, lo, hi, out);
            if n.key.lo > hi {
                return; // 여기부터 오른쪽은 모두 hi 뒤에서 시작한다.
            }
            if n.key.overlaps(lo, hi) {
                out.push(n.key);
            }
            go(&n.right, lo, hi, out);
        }
        let mut out = Vec::new();
        go(&self.t.root, lo, hi, &mut out);
        out
    }

    /// 점 x를 포함하는 구간들(찌르기 질의, stabbing query).
    pub fn stab(&self, x: i64) -> Vec<Interval> {
        self.find_all(x, x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 =
                self.0.wrapping_mul(6364136223846793005).wrapping_add(7);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn rejects_bad_interval() {
        assert!(Interval::new(5, 4, 0).is_none());
        assert!(Interval::new(5, 5, 0).is_some());
    }

    #[test]
    fn clrs_example() {
        let mut t = IntervalTree::new(1);
        let data = [
            (16, 21),
            (8, 9),
            (25, 30),
            (5, 8),
            (15, 23),
            (17, 19),
            (26, 26),
            (0, 3),
            (6, 10),
            (19, 20),
        ];
        for (i, &(a, b)) in data.iter().enumerate() {
            t.insert(Interval::new(a, b, i as u32).unwrap());
        }
        let hit = t.find_any(22, 25).unwrap();
        assert!(hit.overlaps(22, 25));
        assert_eq!(t.find_any(11, 14), None);
        let s: Vec<_> = t.stab(8).iter().map(|v| (v.lo, v.hi)).collect();
        assert_eq!(s, vec![(5, 8), (6, 10), (8, 9)]);
    }

    #[test]
    fn random_ops_match_naive() {
        let mut g = Lcg(31);
        let mut t = IntervalTree::new(9);
        let mut naive: Vec<Interval> = Vec::new();
        for step in 0..6000u32 {
            let a = g.next(1000) as i64;
            let b = a + g.next(60) as i64;
            match g.next(4) {
                0 | 1 => {
                    let iv = Interval::new(a, b, step).unwrap();
                    t.insert(iv);
                    naive.push(iv);
                }
                2 if !naive.is_empty() => {
                    let i = g.next(naive.len() as u64) as usize;
                    let iv = naive.swap_remove(i);
                    assert!(t.remove(&iv));
                }
                _ => {
                    let mut want: Vec<_> = naive
                        .iter()
                        .copied()
                        .filter(|v| v.overlaps(a, b))
                        .collect();
                    want.sort();
                    assert_eq!(t.find_all(a, b), want);
                    match t.find_any(a, b) {
                        Some(v) => assert!(v.overlaps(a, b)),
                        None => assert!(want.is_empty()),
                    }
                }
            }
            assert_eq!(t.len(), naive.len());
        }
    }
}
