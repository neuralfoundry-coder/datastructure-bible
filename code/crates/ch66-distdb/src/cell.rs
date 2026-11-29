//! 카산드라식 셀: 마지막 쓰기 승리(LWW)와 톰스톤.

/// 셀 하나. `value == None` 이면 톰스톤(삭제 표시).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ts: u64,
    pub value: Option<String>,
}

impl Cell {
    /// 값 쓰기.
    pub fn live(ts: u64, v: &str) -> Self {
        Cell {
            ts,
            value: Some(v.to_string()),
        }
    }

    /// 삭제 쓰기.
    pub fn tombstone(ts: u64) -> Self {
        Cell { ts, value: None }
    }

    /// 두 셀을 합친다. 시각이 큰 쪽, 같으면 톰스톤, 그래도 같으면
    /// 값이 큰 쪽이 이긴다. 교환·결합·멱등. O(값 길이).
    pub fn reconcile(&self, other: &Cell) -> Cell {
        use std::cmp::Ordering::*;
        match self.ts.cmp(&other.ts) {
            Greater => self.clone(),
            Less => other.clone(),
            Equal => match (&self.value, &other.value) {
                (None, _) => self.clone(),
                (_, None) => other.clone(),
                (Some(a), Some(b)) => {
                    if a >= b {
                        self.clone()
                    } else {
                        other.clone()
                    }
                }
            },
        }
    }

    /// gc_grace 가 지난 톰스톤인가(압축 때 지워도 되는가).
    pub fn purgeable(&self, now: u64, gc_grace: u64) -> bool {
        self.value.is_none() && self.ts + gc_grace <= now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crdt_laws_random() {
        let mut s = 5u64;
        let mut gen = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(13);
            let ts = (s >> 60) % 4;
            if (s >> 40) % 3 == 0 {
                Cell::tombstone(ts)
            } else {
                Cell::live(ts, &format!("{}", (s >> 50) % 3))
            }
        };
        for _ in 0..2000 {
            let (a, b, c) = (gen(), gen(), gen());
            assert_eq!(a.reconcile(&b), b.reconcile(&a));
            assert_eq!(
                a.reconcile(&b).reconcile(&c),
                a.reconcile(&b.reconcile(&c))
            );
            assert_eq!(a.reconcile(&a), a);
        }
    }

    #[test]
    fn tombstone_wins_tie_and_purges() {
        let a = Cell::live(7, "x");
        let d = Cell::tombstone(7);
        assert_eq!(a.reconcile(&d), d);
        assert!(!d.purgeable(10, 5));
        assert!(d.purgeable(12, 5));
        assert!(!a.purgeable(100, 5));
    }
}
