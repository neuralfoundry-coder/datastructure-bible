//! RocksDB 쓰기 경로의 축소판(LSM).
//!
//! 쓰기는 정렬된 메모리 표(memtable)로 간다. 표가 `limit`개를
//! 넘으면 불변 정렬 배열(SSTable)로 얼려 층 0에 쌓는다. 읽기는
//! 메모리 표 → 최신 SSTable → 오래된 SSTable 순으로 찾는다.
//! 삭제는 값 대신 톰스톤(`None`)을 쓴다.
use std::collections::BTreeMap;

/// 불변 정렬 런. 키 오름차순, 키 중복 없음.
#[derive(Debug, Clone)]
pub struct SsTable {
    entries: Vec<(u64, Option<u64>)>,
}

impl SsTable {
    /// 이분 탐색. O(log m).
    pub fn get(&self, k: u64) -> Option<Option<u64>> {
        self.entries
            .binary_search_by_key(&k, |e| e.0)
            .ok()
            .map(|i| self.entries[i].1)
    }

    /// 항목 수.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 작은 LSM 저장소.
#[derive(Debug)]
pub struct Lsm {
    mem: BTreeMap<u64, Option<u64>>,
    runs: Vec<SsTable>,
    limit: usize,
    /// 읽기 한 번에 들여다본 런 수의 누계(읽기 증폭 측정용).
    pub probes: u64,
}

impl Lsm {
    /// 메모리 표 한도가 `limit`인 빈 저장소.
    pub fn new(limit: usize) -> Self {
        Lsm {
            mem: BTreeMap::new(),
            runs: Vec::new(),
            limit: limit.max(1),
            probes: 0,
        }
    }

    fn maybe_flush(&mut self) {
        if self.mem.len() >= self.limit {
            let entries =
                std::mem::take(&mut self.mem).into_iter().collect();
            self.runs.push(SsTable { entries });
        }
    }

    /// 쓰기. 메모리 표에 O(log limit).
    pub fn put(&mut self, k: u64, v: u64) {
        self.mem.insert(k, Some(v));
        self.maybe_flush();
    }

    /// 삭제(톰스톤 쓰기).
    pub fn delete(&mut self, k: u64) {
        self.mem.insert(k, None);
        self.maybe_flush();
    }

    /// 읽기. 최악 O(r log m), r은 런 수.
    pub fn get(&mut self, k: u64) -> Option<u64> {
        if let Some(v) = self.mem.get(&k) {
            return *v;
        }
        for run in self.runs.iter().rev() {
            self.probes += 1;
            if let Some(v) = run.get(k) {
                return v;
            }
        }
        None
    }

    /// 모든 런을 하나로 병합(최신 우선)하고 톰스톤을 버린다.
    /// O(N log r)이 정석이지만 여기서는 BTreeMap으로 O(N log N).
    pub fn compact(&mut self) {
        let mut merged: BTreeMap<u64, Option<u64>> = BTreeMap::new();
        for run in &self.runs {
            for &(k, v) in &run.entries {
                merged.insert(k, v);
            }
        }
        let entries: Vec<_> =
            merged.into_iter().filter(|e| e.1.is_some()).collect();
        self.runs.clear();
        if !entries.is_empty() {
            self.runs.push(SsTable { entries });
        }
    }

    /// 런 수.
    pub fn run_count(&self) -> usize {
        self.runs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;

    #[test]
    fn tombstone_hides_old_value() {
        let mut db = Lsm::new(2);
        db.put(1, 10);
        db.put(2, 20); // 플러시
        db.delete(1);
        db.put(3, 30); // 플러시
        assert_eq!(db.get(1), None);
        assert_eq!(db.get(2), Some(20));
        assert_eq!(db.run_count(), 2);
        db.compact();
        assert_eq!(db.run_count(), 1);
        assert_eq!(db.get(1), None);
    }

    #[test]
    fn random_vs_hashmap() {
        let mut r = Rng::new(2012);
        let mut db = Lsm::new(64);
        let mut m: HashMap<u64, u64> = HashMap::new();
        for i in 0..50_000 {
            let k = r.below(500);
            match r.below(10) {
                0..=4 => {
                    let v = r.next();
                    db.put(k, v);
                    m.insert(k, v);
                }
                5 => {
                    db.delete(k);
                    m.remove(&k);
                }
                _ => assert_eq!(db.get(k), m.get(&k).copied()),
            }
            if i % 7_000 == 0 {
                db.compact();
            }
        }
    }
}
