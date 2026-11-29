//! 시계열 저장소: 시리즈마다 시간 구간별 고릴라 블록을 둔다.
//! 열린(head) 구간은 메모리 버퍼, 닫힌 구간은 압축 블록이다.
use crate::gorilla::{Block, Encoder};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Default)]
struct Series {
    /// 구간 시작 시각 → 압축 블록.
    sealed: BTreeMap<i64, Block>,
    head_start: i64,
    head: Vec<(i64, f64)>,
}

/// 여러 시리즈의 시계열 DB(메모리판).
#[derive(Debug)]
pub struct Tsdb {
    span: i64,
    series: HashMap<String, Series>,
    /// 너무 늦게 온 점을 버린 횟수.
    pub dropped_late: u64,
}

impl Tsdb {
    /// `span`초마다 블록을 봉인한다(프로메테우스는 2시간).
    pub fn new(span: i64) -> Self {
        assert!(span > 0);
        Tsdb {
            span,
            series: HashMap::new(),
            dropped_late: 0,
        }
    }

    /// 점 추가. 열린 구간보다 이른 점은 버린다. 분할 상환 O(1).
    pub fn insert(&mut self, name: &str, t: i64, v: f64) {
        let span = self.span;
        let s = self.series.entry(name.to_string()).or_default();
        let bucket = t.div_euclid(span) * span;
        if s.head.is_empty() && s.sealed.is_empty() {
            s.head_start = bucket;
        }
        if bucket < s.head_start {
            self.dropped_late += 1;
            return;
        }
        if bucket > s.head_start {
            seal(s);
            s.head_start = bucket;
        }
        // 구간 안에서는 정렬해 둔다(늦게 온 점 허용).
        let i = s.head.partition_point(|p| p.0 <= t);
        s.head.insert(i, (t, v));
    }

    /// `[from, to)` 구간의 점들. 봉인 블록은 범위가 겹치는 것만 푼다.
    pub fn range(&self, name: &str, from: i64, to: i64) -> Vec<(i64, f64)> {
        let Some(s) = self.series.get(name) else {
            return Vec::new();
        };
        let lo = from.div_euclid(self.span) * self.span;
        let mut out = Vec::new();
        for (_, b) in s.sealed.range(lo..to) {
            let pts = b.decode().expect("내부 블록 손상");
            out.extend(pts.into_iter().filter(|p| from <= p.0 && p.0 < to));
        }
        out.extend(s.head.iter().filter(|p| from <= p.0 && p.0 < to));
        out
    }

    /// 압축된 바이트 수(봉인 블록만).
    pub fn sealed_bytes(&self) -> usize {
        self.series
            .values()
            .flat_map(|s| s.sealed.values())
            .map(|b| b.size_bytes())
            .sum()
    }
}

fn seal(s: &mut Series) {
    if s.head.is_empty() {
        return;
    }
    let mut e = Encoder::new();
    for &(t, v) in &s.head {
        e.push(t, v);
    }
    s.sealed.insert(s.head_start, e.finish());
    s.head.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn random_against_btreemap() {
        let mut r = Rng(1);
        let mut db = Tsdb::new(3600);
        let mut model: BTreeMap<(String, i64, u64), f64> = BTreeMap::new();
        let mut seq = 0u64;
        let mut now = 1_700_000_000i64;
        for _ in 0..20_000 {
            now += r.below(30) as i64;
            let name = format!("cpu{}", r.below(4));
            // 가끔 조금 늦게 도착한 점.
            let t = now - r.below(120) as i64;
            let v = (r.below(1000) as f64) / 8.0;
            let before = db.dropped_late;
            db.insert(&name, t, v);
            if db.dropped_late == before {
                model.insert((name, t, seq), v);
                seq += 1;
            }
        }
        for name in ["cpu0", "cpu1", "cpu2", "cpu3"] {
            let from = 1_700_000_000 + r.below(200_000) as i64;
            let to = from + r.below(100_000) as i64;
            let mut got = db.range(name, from, to);
            let mut want: Vec<(i64, f64)> = model
                .iter()
                .filter(|((n, t, _), _)| n == name && from <= *t && *t < to)
                .map(|((_, t, _), v)| (*t, *v))
                .collect();
            got.sort_by(|a, b| a.partial_cmp(b).unwrap());
            want.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(got, want);
        }
        // 고릴라 압축: 점당 16바이트보다 훨씬 작다.
        assert!(db.sealed_bytes() * 2 < 20_000 * 16);
    }

    #[test]
    fn late_points_dropped() {
        let mut db = Tsdb::new(10);
        db.insert("x", 25, 1.0);
        db.insert("x", 31, 2.0);
        db.insert("x", 5, 3.0); // 봉인된 구간보다 이르다.
        assert_eq!(db.dropped_late, 1);
        assert_eq!(db.range("x", 0, 100), vec![(25, 1.0), (31, 2.0)]);
        assert!(db.range("y", 0, 100).is_empty());
    }
}
