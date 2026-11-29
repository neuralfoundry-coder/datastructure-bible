//! 스패너식 TrueTime 모형. 각 노드의 시계는 실제 시각에서 최대
//! epsilon 만큼 어긋나고, `now()` 는 실제 시각을 반드시 포함하는
//! 구간 [earliest, latest] 를 돌려준다.

/// TrueTime 구간.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TTInterval {
    pub earliest: u64,
    pub latest: u64,
}

/// 한 노드의 시계. `skew` 는 실제 시각과의 차(|skew| <= eps).
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub skew: i64,
    pub eps: u64,
}

impl Clock {
    /// 실제 시각 `real` 에서 이 노드가 보는 구간.
    pub fn now(&self, real: u64) -> TTInterval {
        assert!(self.skew.unsigned_abs() <= self.eps);
        let local = (real as i64 + self.skew) as u64;
        TTInterval {
            earliest: local - self.eps,
            latest: local + self.eps,
        }
    }
}

/// 커밋 결과: 타임스탬프와, 클라이언트에게 응답한 실제 시각.
#[derive(Clone, Copy, Debug)]
pub struct Commit {
    pub ts: u64,
    pub reply_at: u64,
}

/// 실제 시각 `start` 에 커밋을 시작한다. s = now().latest 로 정하고,
/// now().earliest > s 가 될 때까지 기다린다(commit wait).
/// 대기 시간은 평균 2 eps 정도다.
pub fn commit(clock: &Clock, start: u64) -> Commit {
    let s = clock.now(start).latest;
    let mut real = start;
    while clock.now(real).earliest <= s {
        real += 1;
    }
    Commit {
        ts: s,
        reply_at: real,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_contains_real_time() {
        let c = Clock { skew: -3, eps: 5 };
        let i = c.now(100);
        assert!(i.earliest <= 100 && 100 <= i.latest);
    }

    /// 외부 일관성: T1 이 응답한 뒤 T2 가 (다른 노드에서) 시작하면
    /// ts1 < ts2. 시계가 서로 어긋나도 성립해야 한다.
    #[test]
    fn external_consistency_random() {
        let mut s = 9u64;
        for _ in 0..5_000 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            let eps = 1 + (s >> 60);
            let sk = |x: u64| (x % (2 * eps + 1)) as i64 - eps as i64;
            let c1 = Clock {
                skew: sk(s >> 10),
                eps,
            };
            let c2 = Clock {
                skew: sk(s >> 20),
                eps,
            };
            let st1 = 1_000 + (s >> 40) % 50;
            let t1 = commit(&c1, st1);
            let start2 = t1.reply_at + (s >> 30) % 3;
            let t2 = commit(&c2, start2);
            assert!(t1.ts < t2.ts, "{t1:?} {t2:?}");
            // 대기는 2 eps + 1 틱을 넘지 않는다.
            assert!(t1.reply_at - st1 <= 2 * eps + 1);
        }
    }
}
