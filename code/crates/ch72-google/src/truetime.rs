//! 트루타임(TrueTime) 흉내. 시계는 참시각 t를 직접 모르고
//! 구간 [earliest, latest]만 안다(t는 그 안에 있음이 보장).
//! 커밋 대기: 타임스탬프 s = now().latest를 고른 뒤
//! after(s)가 참이 될 때까지(평균 2 * epsilon) 기다린다.

/// 시각 단위: 마이크로초.
pub type Micros = u64;

#[derive(Clone, Copy, Debug)]
pub struct TtInterval {
    pub earliest: Micros,
    pub latest: Micros,
}

/// 시뮬레이션 시계: 참시각과 오차 한계 epsilon, 서버별 치우침.
pub struct SimClock {
    pub true_now: Micros,
    pub epsilon: Micros,
}

impl SimClock {
    /// 서버의 로컬 시계는 참시각에서 `skew`(|skew| <= epsilon)만큼
    /// 어긋나 있다. 구간은 로컬 시각 +- epsilon.
    pub fn now(&self, skew: i64) -> TtInterval {
        assert!(skew.unsigned_abs() <= self.epsilon);
        let local = (self.true_now as i64 + skew) as Micros;
        TtInterval {
            earliest: local.saturating_sub(self.epsilon),
            latest: local + self.epsilon,
        }
    }

    pub fn after(&self, t: Micros, skew: i64) -> bool {
        self.now(skew).earliest > t
    }

    pub fn advance(&mut self, d: Micros) {
        self.true_now += d;
    }
}

/// 트랜잭션 커밋: 타임스탬프를 고르고 커밋 대기 후 반환.
/// 반환: (타임스탬프, 기다린 참시간).
pub fn commit(clock: &mut SimClock, skew: i64) -> (Micros, Micros) {
    let s = clock.now(skew).latest;
    let start = clock.true_now;
    while !clock.after(s, skew) {
        clock.advance(1);
    }
    (s, clock.true_now - start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_contains_true_time() {
        let c = SimClock {
            true_now: 1_000_000,
            epsilon: 4000,
        };
        for skew in [-4000, -1, 0, 1, 4000] {
            let i = c.now(skew);
            assert!(i.earliest <= c.true_now && c.true_now <= i.latest);
        }
    }

    /// 외부 일관성: T1이 (참시각으로) 끝난 뒤 T2가 시작하면
    /// 서버 시계가 어떻게 어긋나 있든 s1 < s2.
    #[test]
    fn external_consistency_with_skewed_servers() {
        let eps = 3000;
        let mut c = SimClock {
            true_now: 10_000_000,
            epsilon: eps,
        };
        let mut x: u64 = 1;
        let mut prev: Option<Micros> = None;
        let mut waits = 0;
        for _ in 0..500 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let skew = (x >> 33) as i64 % (eps as i64 + 1)
                * if x & 1 == 0 { 1 } else { -1 };
            let (s, w) = commit(&mut c, skew);
            // 커밋 시점에 s는 이미 참시각보다 과거다.
            assert!(s < c.true_now);
            if let Some(p) = prev {
                assert!(p < s, "순서 위반");
            }
            prev = Some(s);
            waits += w;
            c.advance((x >> 50) % 50);
        }
        let avg = waits / 500;
        assert!(avg <= 2 * eps + 2 && avg >= eps, "평균 대기 {avg}");
    }

    /// 커밋 대기를 빼면 시계가 앞선 서버 다음의 트랜잭션이
    /// 더 작은 타임스탬프를 받을 수 있다.
    #[test]
    fn without_commit_wait_order_can_break() {
        let c = SimClock {
            true_now: 5_000_000,
            epsilon: 3000,
        };
        let s1 = c.now(3000).latest; // 시계가 빠른 서버
        let s2 = c.now(-3000).latest; // 직후, 시계가 느린 서버
        assert!(s2 < s1);
    }
}
