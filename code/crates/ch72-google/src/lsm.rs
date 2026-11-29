//! 로그 구조 병합(LSM) 저장소. 쓰기는 멤테이블(정렬 맵)에 모으고,
//! 차면 불변 SSTable로 내린다. 읽기는 새것부터 찾는다.
//!
//! - put/delete: $O(log m)$ (m = 멤테이블 크기)
//! - get: 멤테이블 + SSTable마다 블룸 필터 확인 후 이진 탐색
//! - compact: 모든 SSTable을 k-way 병합, 묘비 제거

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

type Val = Option<Vec<u8>>; // None = 묘비(삭제 표시)

/// 비트 배열 블룸 필터. 해시 두 개로 k개를 흉내 낸다.
pub struct Bloom {
    bits: Vec<u64>,
    k: u32,
}

fn hash2(key: &[u8]) -> (u64, u64) {
    // DefaultHasher::new()는 고정 키라 결과가 재현된다.
    // 파일 형식에 쓰려면 버전이 바뀌어도 같은 해시를 써야 한다.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    let a = h.finish();
    let b = a.rotate_left(29).wrapping_mul(0x9e3779b97f4a7c15) | 1;
    (a, b)
}

impl Bloom {
    /// 키 n개, 키당 비트 수 `bpk`. 거짓 양성률 약 0.6185^bpk.
    pub fn new(n: usize, bpk: usize) -> Self {
        let m = (n * bpk).max(64);
        let k = ((bpk as f64) * std::f64::consts::LN_2).round().max(1.0);
        Bloom {
            bits: vec![0; m.div_ceil(64)],
            k: k as u32,
        }
    }

    fn m(&self) -> u64 {
        self.bits.len() as u64 * 64
    }

    pub fn insert(&mut self, key: &[u8]) {
        let (a, b) = hash2(key);
        for i in 0..self.k as u64 {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m();
            self.bits[(p / 64) as usize] |= 1 << (p % 64);
        }
    }

    pub fn may_contain(&self, key: &[u8]) -> bool {
        let (a, b) = hash2(key);
        (0..self.k as u64).all(|i| {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m();
            self.bits[(p / 64) as usize] >> (p % 64) & 1 == 1
        })
    }
}

/// 불변 정렬 테이블. 키 순으로 정렬된 (키, 값) 배열.
pub struct SsTable {
    entries: Vec<(Vec<u8>, Val)>,
    bloom: Bloom,
}

impl SsTable {
    fn from_sorted(entries: Vec<(Vec<u8>, Val)>) -> Self {
        let mut bloom = Bloom::new(entries.len(), 10);
        for (k, _) in &entries {
            bloom.insert(k);
        }
        SsTable { entries, bloom }
    }

    /// Some(값 또는 묘비) / None(이 테이블에 없음).
    fn get(&self, key: &[u8]) -> Option<&Val> {
        if !self.bloom.may_contain(key) {
            return None;
        }
        let i = self
            .entries
            .binary_search_by(|(k, _)| k.as_slice().cmp(key))
            .ok()?;
        Some(&self.entries[i].1)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Default)]
pub struct Stats {
    pub bloom_skips: usize,
    pub table_probes: usize,
}

pub struct Lsm {
    mem: BTreeMap<Vec<u8>, Val>,
    mem_limit: usize,
    /// 오래된 것부터. 읽기는 뒤(새것)부터 본다.
    tables: Vec<SsTable>,
    pub stats: Stats,
}

impl Lsm {
    pub fn new(mem_limit: usize) -> Self {
        Lsm {
            mem: BTreeMap::new(),
            mem_limit,
            tables: vec![],
            stats: Stats::default(),
        }
    }

    pub fn put(&mut self, k: &[u8], v: &[u8]) {
        self.mem.insert(k.to_vec(), Some(v.to_vec()));
        self.maybe_flush();
    }

    pub fn delete(&mut self, k: &[u8]) {
        self.mem.insert(k.to_vec(), None);
        self.maybe_flush();
    }

    fn maybe_flush(&mut self) {
        if self.mem.len() >= self.mem_limit {
            self.flush();
        }
    }

    /// 마이너 압축: 멤테이블을 SSTable로 내린다(이미 정렬됨).
    pub fn flush(&mut self) {
        if self.mem.is_empty() {
            return;
        }
        let e: Vec<_> = std::mem::take(&mut self.mem).into_iter().collect();
        self.tables.push(SsTable::from_sorted(e));
    }

    pub fn get(&mut self, k: &[u8]) -> Option<Vec<u8>> {
        if let Some(v) = self.mem.get(k) {
            return v.clone();
        }
        for t in self.tables.iter().rev() {
            if !t.bloom.may_contain(k) {
                self.stats.bloom_skips += 1;
                continue;
            }
            self.stats.table_probes += 1;
            if let Some(v) = t.get(k) {
                return v.clone();
            }
        }
        None
    }

    pub fn table_count(&self) -> usize {
        self.tables.len()
    }

    /// 메이저 압축: 모든 테이블을 병합해 하나로. 같은 키는
    /// 가장 새 값만 남기고, 묘비는 맨 아래층이므로 버린다.
    pub fn compact(&mut self) {
        let tables = std::mem::take(&mut self.tables);
        // 반복자 k개를 (키, 테이블 번호) 최소 힙으로 병합한다.
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let mut pos = vec![0usize; tables.len()];
        let mut heap = BinaryHeap::new();
        for (i, t) in tables.iter().enumerate() {
            if let Some((k, _)) = t.entries.first() {
                heap.push(Reverse((k.clone(), Reverse(i))));
            }
        }
        let mut out: Vec<(Vec<u8>, Val)> = vec![];
        let mut last: Option<Vec<u8>> = None;
        while let Some(Reverse((k, Reverse(i)))) = heap.pop() {
            // 같은 키는 새 테이블(번호 큼)이 먼저 나온다.
            if last.as_ref() != Some(&k) {
                if let Some(v) = &tables[i].entries[pos[i]].1 {
                    out.push((k.clone(), Some(v.clone())));
                }
                last = Some(k);
            }
            pos[i] += 1;
            if let Some((nk, _)) = tables[i].entries.get(pos[i]) {
                heap.push(Reverse((nk.clone(), Reverse(i))));
            }
        }
        if !out.is_empty() {
            self.tables.push(SsTable::from_sorted(out));
        }
    }

    /// 범위 스캔 [lo, hi): 모든 층을 합친 최신 뷰. $O(전체)$ 교육용.
    pub fn scan(&self, lo: &[u8], hi: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut view: BTreeMap<Vec<u8>, Val> = BTreeMap::new();
        for t in &self.tables {
            for (k, v) in &t.entries {
                if k.as_slice() >= lo && k.as_slice() < hi {
                    view.insert(k.clone(), v.clone());
                }
            }
        }
        for (k, v) in self.mem.range(lo.to_vec()..hi.to_vec()) {
            view.insert(k.clone(), v.clone());
        }
        view.into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_ops_match_btreemap() {
        let mut db = Lsm::new(32);
        let mut oracle: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
        let mut x: u64 = 2024;
        for step in 0..30_000u32 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = format!("row{:04}", (x >> 33) % 500).into_bytes();
            match (x >> 20) % 10 {
                0..=4 => {
                    let v = step.to_be_bytes().to_vec();
                    db.put(&key, &v);
                    oracle.insert(key, v);
                }
                5 | 6 => {
                    db.delete(&key);
                    oracle.remove(&key);
                }
                7 if step % 1000 == 7 => db.compact(),
                _ => assert_eq!(db.get(&key), oracle.get(&key).cloned()),
            }
        }
        let all: Vec<_> = oracle.into_iter().collect();
        assert_eq!(db.scan(b"", b"\xff"), all);
        db.flush();
        db.compact();
        assert_eq!(db.table_count(), 1);
        assert_eq!(db.scan(b"", b"\xff"), all);
    }

    #[test]
    fn bloom_has_no_false_negatives_and_few_positives() {
        let n = 10_000;
        let mut b = Bloom::new(n, 10);
        for i in 0..n {
            b.insert(format!("k{i}").as_bytes());
        }
        assert!((0..n).all(|i| b.may_contain(format!("k{i}").as_bytes())));
        let fp = (0..n)
            .filter(|i| b.may_contain(format!("x{i}").as_bytes()))
            .count();
        assert!(fp < n / 50, "거짓 양성 {fp}");
    }

    #[test]
    fn bloom_skips_tables() {
        let mut db = Lsm::new(100);
        for i in 0..1000 {
            db.put(format!("{i:05}").as_bytes(), b"v");
        }
        assert_eq!(db.table_count(), 10);
        for i in 0..100 {
            assert_eq!(db.get(format!("miss{i}").as_bytes()), None);
        }
        assert!(db.stats.bloom_skips > 900);
    }
}
