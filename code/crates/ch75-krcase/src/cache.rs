//! 캐시 어사이드와 세 가지 방어.
//!
//! 1. 만료 지터: TTL에 [0, jitter) 무작위 지연을 더해 동시 만료를
//!    흩는다(캐시 쇄도 완화).
//! 2. 없음 캐시: 원본에 없는 키도 `Absent` 표지로 캐시해 같은
//!    키 반복 조회가 원본을 두드리지 못하게 한다(관통 방지).
//! 3. 단일 적재: 키별 적재 표지로 한 키의 동시 미스 중 한 번만
//!    원본을 읽게 한다. 여기서는 단일 스레드 모형이라 "적재 중"
//!    상태를 명시적 단계로 흉내 낸다.
use crate::Rng;
use std::collections::HashMap;

/// 캐시 칸.
#[derive(Debug, Clone, PartialEq)]
pub enum Slot<V> {
    /// 값이 있다.
    Hit(V),
    /// 원본에 없다는 사실 자체를 캐시했다.
    Absent,
}

#[derive(Debug, Clone)]
struct Entry<V> {
    slot: Slot<V>,
    expire: u64,
}

/// 원본 저장소(데이터베이스) 흉내. 읽기 횟수를 센다.
#[derive(Debug, Default)]
pub struct Db {
    /// 실제 자료.
    pub data: HashMap<u64, u64>,
    /// 읽기 횟수.
    pub reads: u64,
}

impl Db {
    fn load(&mut self, k: u64) -> Option<u64> {
        self.reads += 1;
        self.data.get(&k).copied()
    }
}

/// 설정.
#[derive(Debug, Clone, Copy)]
pub struct Config {
    /// 기본 TTL(틱).
    pub ttl: u64,
    /// 지터 상한(틱). 0이면 지터 없음.
    pub jitter: u64,
    /// 없음 표지를 캐시할지.
    pub negative: bool,
}

/// 캐시 어사이드 계층.
#[derive(Debug)]
pub struct Cache {
    map: HashMap<u64, Entry<u64>>,
    loading: HashMap<u64, u64>,
    cfg: Config,
    rng: Rng,
}

impl Cache {
    /// 빈 캐시.
    pub fn new(cfg: Config, seed: u64) -> Self {
        Cache {
            map: HashMap::new(),
            loading: HashMap::new(),
            cfg,
            rng: Rng::new(seed),
        }
    }

    fn expire_at(&mut self, now: u64) -> u64 {
        let j = if self.cfg.jitter == 0 {
            0
        } else {
            self.rng.below(self.cfg.jitter)
        };
        now + self.cfg.ttl + j
    }

    /// 값을 채운다(미리 데우기·쓰기 후 갱신).
    pub fn fill(&mut self, k: u64, v: Option<u64>, now: u64) {
        let slot = match v {
            Some(v) => Slot::Hit(v),
            None if self.cfg.negative => Slot::Absent,
            None => return,
        };
        let expire = self.expire_at(now);
        self.map.insert(k, Entry { slot, expire });
    }

    /// 쓰기 경로: 원본을 먼저 고치고 캐시를 지운다.
    pub fn invalidate(&mut self, k: u64) {
        self.map.remove(&k);
    }

    /// 읽기. 미스면 원본에서 적재한다. O(1) 기대.
    pub fn get(&mut self, db: &mut Db, k: u64, now: u64) -> Option<u64> {
        if let Some(e) = self.map.get(&k) {
            if e.expire > now {
                return match &e.slot {
                    Slot::Hit(v) => Some(*v),
                    Slot::Absent => None,
                };
            }
        }
        let v = db.load(k);
        self.fill(k, v, now);
        v
    }

    /// 동시 요청 `n`개가 같은 틱에 같은 키로 들어오는 상황.
    /// 단일 적재를 켜면 첫 요청만 원본을 읽고 나머지는
    /// 적재 결과를 기다려 받는다. 원본 읽기 횟수를 돌려준다.
    pub fn burst(
        &mut self,
        db: &mut Db,
        k: u64,
        n: usize,
        now: u64,
        single_flight: bool,
    ) -> u64 {
        let before = db.reads;
        let fresh = self.map.get(&k).is_some_and(|e| e.expire > now);
        if fresh {
            return 0;
        }
        if !single_flight {
            // 모두 미스를 보고 각자 원본을 읽는다.
            let mut last = None;
            for _ in 0..n {
                last = db.load(k);
            }
            self.fill(k, last, now);
        } else {
            // 첫 요청이 표지를 꽂는다. 나머지는 표지를 보고 기다린다.
            self.loading.insert(k, now);
            let v = db.load(k);
            self.fill(k, v, now);
            self.loading.remove(&k);
        }
        db.reads - before
    }

    /// 시각 `t`에 만료되는 키 수(쇄도 크기 측정).
    pub fn expiring_at(&self, t: u64) -> usize {
        self.map.values().filter(|e| e.expire == t).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        let mut d = Db::default();
        for k in 0..100 {
            d.data.insert(k, k * 10);
        }
        d
    }

    #[test]
    fn negative_cache_blocks_penetration() {
        let cfg = Config {
            ttl: 100,
            jitter: 0,
            negative: true,
        };
        let mut c = Cache::new(cfg, 1);
        let mut d = db();
        for t in 0..50 {
            assert_eq!(c.get(&mut d, 9999, t), None);
        }
        assert_eq!(d.reads, 1);
        let cfg = Config {
            negative: false,
            ..cfg
        };
        let mut c = Cache::new(cfg, 1);
        let mut d = db();
        for t in 0..50 {
            c.get(&mut d, 9999, t);
        }
        assert_eq!(d.reads, 50);
    }

    #[test]
    fn jitter_spreads_expiry() {
        let mut flat = Cache::new(
            Config {
                ttl: 60,
                jitter: 0,
                negative: false,
            },
            3,
        );
        let mut jit = Cache::new(
            Config {
                ttl: 60,
                jitter: 10,
                negative: false,
            },
            3,
        );
        for k in 0..1000 {
            flat.fill(k, Some(k), 0);
            jit.fill(k, Some(k), 0);
        }
        assert_eq!(flat.expiring_at(60), 1000);
        let peak = (60..70).map(|t| jit.expiring_at(t)).max().unwrap();
        assert!(peak < 200, "peak = {peak}");
    }

    #[test]
    fn single_flight_one_read() {
        let cfg = Config {
            ttl: 10,
            jitter: 0,
            negative: true,
        };
        let mut c = Cache::new(cfg, 5);
        let mut d = db();
        assert_eq!(c.burst(&mut d, 7, 500, 0, false), 500);
        assert_eq!(c.burst(&mut d, 8, 500, 0, true), 1);
        assert_eq!(c.burst(&mut d, 8, 500, 1, true), 0);
    }

    /// 무작위 읽기·쓰기에서 캐시 결과가 원본과 늘 같다.
    #[test]
    fn random_consistency() {
        let cfg = Config {
            ttl: 20,
            jitter: 5,
            negative: true,
        };
        let mut c = Cache::new(cfg, 9);
        let mut d = db();
        let mut r = Rng::new(42);
        for t in 0..20_000 {
            let k = r.below(150);
            if r.below(4) == 0 {
                if r.below(2) == 0 {
                    d.data.insert(k, r.next());
                } else {
                    d.data.remove(&k);
                }
                c.invalidate(k);
            } else {
                let want = d.data.get(&k).copied();
                assert_eq!(c.get(&mut d, k, t), want);
            }
        }
        assert!(d.reads < 15_000);
    }
}
