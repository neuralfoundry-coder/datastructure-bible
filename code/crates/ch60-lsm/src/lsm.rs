//! LSM 트리: 쓰기는 멤테이블로, 가득 차면 SSTable로 내리고,
//! 배경에서 런들을 병합(컴팩션)한다.
use crate::merge::merge;
use crate::sstable::{Entry, SsTable};
use std::collections::BTreeMap;
use std::hash::Hash;

#[derive(Clone, Copy, Debug)]
pub enum Policy {
    /// 레벨형: L1부터 레벨마다 런 하나, 용량이 `ratio`배씩 커진다.
    Leveled { ratio: usize, l0_limit: usize },
    /// 계층형(티어형): 레벨마다 런이 `t`개 모이면 합쳐 아래로 보낸다.
    Tiered { t: usize },
}

/// 통계. 쓰기 증폭 = `written / user_writes`.
#[derive(Default, Debug)]
pub struct Stats {
    pub user_writes: u64,
    pub written: u64,
    pub block_reads: u64,
}

pub struct Lsm<K, V> {
    mem: BTreeMap<K, Option<V>>,
    mem_limit: usize,
    /// `levels[i]`의 런들. 각 레벨 안에서 앞쪽이 최신이다.
    pub levels: Vec<Vec<SsTable<K, V>>>,
    pub policy: Policy,
    pub stats: Stats,
    block: usize,
}

impl<K: Ord + Clone + Hash, V: Clone> Lsm<K, V> {
    pub fn new(mem_limit: usize, policy: Policy) -> Self {
        Lsm {
            mem: BTreeMap::new(),
            mem_limit,
            levels: vec![],
            policy,
            stats: Stats::default(),
            block: 16,
        }
    }

    /// 쓰기: 멤테이블에만 넣는다. 분할 상환 $O(log M)$ + 컴팩션 몫.
    /// (실제 엔진은 그 전에 WAL에 먼저 적는다. 58장 참고.)
    pub fn put(&mut self, k: K, v: V) {
        self.write(k, Some(v));
    }

    /// 삭제는 묘비를 쓰는 *쓰기*다.
    pub fn delete(&mut self, k: K) {
        self.write(k, None);
    }

    fn write(&mut self, k: K, v: Option<V>) {
        self.stats.user_writes += 1;
        self.mem.insert(k, v);
        if self.mem.len() >= self.mem_limit {
            self.flush();
        }
    }

    /// 멤테이블을 L0의 새 SSTable로 내린다.
    pub fn flush(&mut self) {
        if self.mem.is_empty() {
            return;
        }
        let e: Vec<Entry<K, V>> =
            std::mem::take(&mut self.mem).into_iter().collect();
        self.stats.written += e.len() as u64;
        if self.levels.is_empty() {
            self.levels.push(vec![]);
        }
        self.levels[0].insert(0, SsTable::build(e, self.block));
        self.compact();
    }

    fn cap(&self, lvl: usize, ratio: usize) -> usize {
        self.mem_limit * ratio.pow(lvl as u32)
    }

    fn merge_into_next(&mut self, lvl: usize, with_next: bool) {
        if self.levels.len() <= lvl + 1 {
            self.levels.push(vec![]);
        }
        let mut runs = std::mem::take(&mut self.levels[lvl]);
        if with_next {
            runs.extend(std::mem::take(&mut self.levels[lvl + 1]));
        }
        // 맨 아래 레벨로 갈 때만 묘비를 버릴 수 있다. 더 아래에 옛
        // 값이 남아 있으면 묘비가 그것을 가려야 하기 때문이다.
        let bottom = self.levels[lvl + 2..].iter().all(|l| l.is_empty());
        let slices: Vec<&[Entry<K, V>]> =
            runs.iter().map(|r| &r.entries[..]).collect();
        let out = merge(&slices, bottom && with_next);
        self.stats.written += out.len() as u64;
        let t = SsTable::build(out, self.block);
        self.levels[lvl + 1].insert(0, t);
    }

    fn compact(&mut self) {
        match self.policy {
            Policy::Leveled { ratio, l0_limit } => {
                if self.levels[0].len() > l0_limit {
                    self.merge_into_next(0, true);
                }
                let mut i = 1;
                while i < self.levels.len() {
                    let n: usize =
                        self.levels[i].iter().map(|r| r.len()).sum();
                    if n > self.cap(i, ratio) {
                        self.merge_into_next(i, true);
                    }
                    i += 1;
                }
            }
            Policy::Tiered { t } => {
                let mut i = 0;
                while i < self.levels.len() {
                    if self.levels[i].len() >= t {
                        self.merge_into_next(i, false);
                    }
                    i += 1;
                }
            }
        }
    }

    /// 점 조회: 멤테이블 → L0(최신부터) → L1 → ... 처음 찾은 판본이
    /// 답이다. 묘비를 찾으면 없다.
    pub fn get(&mut self, k: &K) -> Option<V> {
        if let Some(v) = self.mem.get(k) {
            return v.clone();
        }
        for lvl in &self.levels {
            for run in lvl {
                if let Some(v) = run.get(k, &mut self.stats.block_reads) {
                    return v;
                }
            }
        }
        None
    }

    /// `lo..hi` 범위 검색: 모든 런을 병합해 최신 판본만 남긴다.
    pub fn scan(&self, lo: &K, hi: &K) -> Vec<(K, V)> {
        let m: Vec<Entry<K, V>> = self
            .mem
            .range(lo.clone()..hi.clone())
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut runs: Vec<&[Entry<K, V>]> = vec![&m];
        for lvl in &self.levels {
            for r in lvl {
                let a = r.entries.partition_point(|e| &e.0 < lo);
                let b = r.entries.partition_point(|e| &e.0 < hi);
                runs.push(&r.entries[a..b]);
            }
        }
        merge(&runs, true)
            .into_iter()
            .map(|(k, v)| (k, v.unwrap()))
            .collect()
    }

    /// 모든 런 수(읽기 증폭의 상한을 정한다).
    pub fn run_count(&self) -> usize {
        self.levels.iter().map(|l| l.len()).sum()
    }

    /// 공간 증폭 = 저장된 항목 수 / 살아 있는 키 수.
    pub fn stored(&self) -> usize {
        self.mem.len()
            + self.levels.iter().flatten().map(|r| r.len()).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn random(policy: Policy) -> Lsm<u64, u64> {
        let mut rng = Rng::new(60);
        let mut t = Lsm::new(64, policy);
        let mut m = BTreeMap::new();
        for step in 0..40_000u64 {
            let k = rng.below(3000);
            match rng.below(10) {
                0..=4 => {
                    t.put(k, step);
                    m.insert(k, step);
                }
                5 | 6 => {
                    t.delete(k);
                    m.remove(&k);
                }
                7 | 8 => assert_eq!(t.get(&k), m.get(&k).copied()),
                _ => {
                    let hi = k + rng.below(100);
                    let want: Vec<_> =
                        m.range(k..hi).map(|(a, b)| (*a, *b)).collect();
                    assert_eq!(t.scan(&k, &hi), want);
                }
            }
        }
        t
    }

    #[test]
    fn leveled_vs_btreemap() {
        let t = random(Policy::Leveled {
            ratio: 4,
            l0_limit: 4,
        });
        assert!(t.levels.len() >= 3);
    }

    #[test]
    fn tiered_vs_btreemap() {
        random(Policy::Tiered { t: 4 });
    }

    /// 같은 부하에서 레벨형은 쓰기 증폭이 크고 런 수가 적다.
    #[test]
    fn amplification_tradeoff() {
        let run = |p| {
            let mut t = Lsm::new(64, p);
            let mut rng = Rng::new(1);
            for i in 0..100_000u64 {
                t.put(rng.below(1 << 40), i);
            }
            let wa = t.stats.written as f64 / t.stats.user_writes as f64;
            (wa, t.run_count())
        };
        let (wl, rl) = run(Policy::Leveled {
            ratio: 4,
            l0_limit: 4,
        });
        let (wt, rt) = run(Policy::Tiered { t: 4 });
        assert!(wl > wt, "쓰기 증폭 레벨형 {wl:.2} 계층형 {wt:.2}");
        assert!(rl < rt, "런 수 레벨형 {rl} 계층형 {rt}");
        println!("leveled wa={wl:.2} runs={rl}");
        println!("tiered  wa={wt:.2} runs={rt}");
    }

    /// 지운 키가 컴팩션 뒤에 되살아나지 않는다(묘비 부활 방지).
    #[test]
    fn no_resurrection() {
        let mut t = Lsm::new(
            4,
            Policy::Leveled {
                ratio: 2,
                l0_limit: 1,
            },
        );
        t.put(7, 1);
        for i in 100..200 {
            t.put(i, i);
        }
        t.delete(7);
        for i in 200..400 {
            t.put(i, i);
        }
        assert_eq!(t.get(&7), None);
    }
}
