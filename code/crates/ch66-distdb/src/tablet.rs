//! 빅테이블식 태블릿 지도. (행, 열, 시각) -> 값 의 정렬 맵을
//! 행 범위로 잘라 태블릿에 나눠 담고, 커지면 쪼갠다.

use std::collections::BTreeMap;
use std::ops::Bound;

/// 셀 주소. 시각은 내림차순으로 정렬되도록 `Reverse` 처럼 쓴다.
pub type CellKey = (String, String, std::cmp::Reverse<u64>);

/// 한 태블릿: [start, 다음 태블릿 start) 범위의 셀들.
#[derive(Clone, Debug, Default)]
pub struct Tablet {
    pub cells: BTreeMap<CellKey, String>,
}

impl Tablet {
    fn rows(&self) -> usize {
        let mut n = 0;
        let mut last: Option<&String> = None;
        for (r, _, _) in self.cells.keys() {
            if last != Some(r) {
                n += 1;
                last = Some(r);
            }
        }
        n
    }
}

/// 태블릿 지도. 시작 행 -> 태블릿. 첫 태블릿의 시작은 "".
///
/// - `locate`: O(log T)
/// - `put`/`get`: O(log T + log C)
#[derive(Clone, Debug)]
pub struct TabletMap {
    tablets: BTreeMap<String, Tablet>,
    max_rows: usize,
    versions: usize,
}

impl TabletMap {
    /// 태블릿당 최대 행 수와, 셀당 남길 버전 수.
    pub fn new(max_rows: usize, versions: usize) -> Self {
        assert!(max_rows >= 2 && versions >= 1);
        let mut tablets = BTreeMap::new();
        tablets.insert(String::new(), Tablet::default());
        TabletMap {
            tablets,
            max_rows,
            versions,
        }
    }

    /// 행을 담당하는 태블릿의 시작 행. start <= row 인 최대 start.
    pub fn locate(&self, row: &str) -> &String {
        self.tablets
            .range::<str, _>((Bound::Unbounded, Bound::Included(row)))
            .next_back()
            .map(|(k, _)| k)
            .expect("\"\" 태블릿이 늘 있다")
    }

    /// 태블릿 수.
    pub fn tablet_count(&self) -> usize {
        self.tablets.len()
    }

    /// 셀 쓰기. 오래된 버전은 `versions` 개만 남긴다(GC).
    pub fn put(&mut self, row: &str, col: &str, ts: u64, v: &str) {
        let start = self.locate(row).clone();
        let t = self.tablets.get_mut(&start).unwrap();
        let k = (row.to_string(), col.to_string(), std::cmp::Reverse(ts));
        t.cells.insert(k, v.to_string());
        // 같은 (행, 열)의 버전은 최신순으로 붙어 있다.
        let lo = (row.to_string(), col.to_string(), {
            std::cmp::Reverse(u64::MAX)
        });
        let hi = (row.to_string(), col.to_string(), std::cmp::Reverse(0));
        let old: Vec<CellKey> = t
            .cells
            .range(lo..=hi)
            .skip(self.versions)
            .map(|(k, _)| k.clone())
            .collect();
        for k in old {
            t.cells.remove(&k);
        }
        if t.rows() > self.max_rows {
            self.split(&start);
        }
    }

    /// 태블릿을 가운데 행에서 둘로 쪼갠다. O(C).
    fn split(&mut self, start: &String) {
        let t = self.tablets.get_mut(start).unwrap();
        let mut rows: Vec<String> =
            t.cells.keys().map(|(r, _, _)| r.clone()).collect();
        rows.dedup();
        let mid = rows[rows.len() / 2].clone();
        let lo = (mid.clone(), String::new(), std::cmp::Reverse(u64::MAX));
        let right = t.cells.split_off(&lo);
        self.tablets.insert(mid, Tablet { cells: right });
    }

    /// 시각 `ts` 시점의 스냅숏 읽기: ts 이하인 가장 최근 버전.
    pub fn get(&self, row: &str, col: &str, ts: u64) -> Option<&String> {
        let t = &self.tablets[self.locate(row)];
        let lo = (row.to_string(), col.to_string(), std::cmp::Reverse(ts));
        t.cells
            .range(lo..)
            .next()
            .filter(|((r, c, _), _)| r == row && c == col)
            .map(|(_, v)| v)
    }

    /// 행 범위 [from, to) 를 정렬 순서로 훑는다(최신 버전만).
    pub fn scan(&self, from: &str, to: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let first = self.locate(from).clone();
        for (_, t) in self.tablets.range(first..) {
            for ((r, c, _), v) in &t.cells {
                if r.as_str() >= to {
                    return out;
                }
                if r.as_str() >= from
                    && out.last().map(|(k, _): &(String, String)| k)
                        != Some(&format!("{r}/{c}"))
                {
                    out.push((format!("{r}/{c}"), v.clone()));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_keeps_ranges_disjoint() {
        let mut m = TabletMap::new(4, 2);
        for i in 0..100 {
            m.put(&format!("row{i:03}"), "c", 1, "v");
        }
        assert!(m.tablet_count() >= 25);
        for i in 0..100 {
            let r = format!("row{i:03}");
            assert_eq!(m.get(&r, "c", 5).map(|s| s.as_str()), Some("v"));
        }
        assert_eq!(m.locate(""), "");
    }

    #[test]
    fn versions_and_snapshot_reads() {
        let mut m = TabletMap::new(8, 2);
        m.put("r", "c", 10, "a");
        m.put("r", "c", 20, "b");
        m.put("r", "c", 30, "c");
        assert_eq!(m.get("r", "c", 25).unwrap(), "b");
        assert_eq!(m.get("r", "c", 99).unwrap(), "c");
        // 버전 2개만 남으므로 ts=10 은 GC 되었다.
        assert_eq!(m.get("r", "c", 15), None);
        assert_eq!(m.get("r", "x", 99), None);
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut m = TabletMap::new(5, 1);
        let mut model: BTreeMap<(String, String), String> = BTreeMap::new();
        let mut s = 3u64;
        for ts in 1..3_000u64 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(11);
            let r = format!("u{:04}", (s >> 33) % 500);
            let c = format!("f{}", (s >> 20) % 3);
            let v = format!("{}", s % 1000);
            m.put(&r, &c, ts, &v);
            model.insert((r, c), v);
        }
        for ((r, c), v) in &model {
            assert_eq!(m.get(r, c, u64::MAX), Some(v));
        }
        let got = m.scan("u0100", "u0200");
        let want: Vec<(String, String)> = model
            .range(("u0100".to_string(), String::new())..)
            .take_while(|((r, _), _)| r.as_str() < "u0200")
            .map(|((r, c), v)| (format!("{r}/{c}"), v.clone()))
            .collect();
        assert_eq!(got, want);
    }
}
