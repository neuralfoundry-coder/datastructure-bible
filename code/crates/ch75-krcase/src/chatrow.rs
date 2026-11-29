//! 라인 메시지 ID 목록 표의 행 키 설계 축소판.
//!
//! HBase는 (행 키, 열, 버전)을 정렬해 둔다. 처음 설계는 대화마다
//! 메시지 ID를 *열*로 하나씩 두었다. 범위를 읽으면 열마다 메모리
//! 스킵 리스트를 다시 탐색해 비용이 커졌다. 바꾼 설계는 두 사용자
//! ID(작은 쪽, 큰 쪽)로 만든 해시를 행 키로, 메시지 ID를 *버전*으로
//! 둔다. 그러면 한 대화의 메시지가 한 행 안에 연속으로 놓여 범위
//! 읽기가 한 번의 탐색과 순차 훑기가 된다.
use std::collections::BTreeMap;

/// 1:1 대화의 행 키. 순서와 무관하게 같은 키가 나온다.
pub fn row_key(a: u64, b: u64) -> u64 {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let mut h = lo.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(31) ^ hi;
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^ (h >> 33)
}

/// 저장 셀 키: (행, 버전 역순). 같은 행 안에서 최신이 앞에 온다.
type CellKey = (u64, std::cmp::Reverse<u64>);

/// 정렬 맵 위에 올린 표. 탐색 횟수를 센다.
#[derive(Debug, Default)]
pub struct MsgTable {
    cells: BTreeMap<CellKey, ()>,
    /// 범위 읽기에서 수행한 정렬 맵 탐색(seek) 횟수.
    pub seeks: u64,
}

impl MsgTable {
    /// 빈 표.
    pub fn new() -> Self {
        Self::default()
    }

    /// 메시지 ID를 기록한다. O(log N).
    pub fn put(&mut self, a: u64, b: u64, msg: u64) {
        self.cells
            .insert((row_key(a, b), std::cmp::Reverse(msg)), ());
    }

    /// (lo, hi] 범위의 메시지 ID를 최신순으로. 탐색 한 번.
    /// O(log N + k).
    pub fn range(&mut self, a: u64, b: u64, lo: u64, hi: u64) -> Vec<u64> {
        use std::cmp::Reverse;
        self.seeks += 1;
        if lo >= hi {
            return Vec::new();
        }
        let r = row_key(a, b);
        self.cells
            .range((r, Reverse(hi))..(r, Reverse(lo)))
            .map(|((_, m), _)| m.0)
            .collect()
    }

    /// 옛 설계 흉내: 메시지 하나마다 열 하나를 따로 찾는다.
    /// 범위 길이 k에 대해 탐색 k번. O(k log N).
    pub fn range_per_column(
        &mut self,
        a: u64,
        b: u64,
        lo: u64,
        hi: u64,
    ) -> Vec<u64> {
        use std::cmp::Reverse;
        let r = row_key(a, b);
        let mut out = Vec::new();
        let mut m = hi;
        while m > lo {
            self.seeks += 1;
            if self.cells.contains_key(&(r, Reverse(m))) {
                out.push(m);
            }
            m -= 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn symmetric_row_key() {
        assert_eq!(row_key(3, 9), row_key(9, 3));
        assert_ne!(row_key(3, 9), row_key(3, 8));
    }

    #[test]
    fn random_vs_naive_and_seek_count() {
        let mut r = Rng::new(2020);
        let mut t = MsgTable::new();
        let mut naive: Vec<(u64, u64, u64)> = Vec::new();
        let mut next = 1u64;
        for _ in 0..20_000 {
            let a = r.below(30);
            let b = r.below(30);
            next += 1 + r.below(3);
            t.put(a, b, next);
            naive.push((a.min(b), a.max(b), next));
        }
        for _ in 0..500 {
            let a = r.below(30);
            let b = r.below(30);
            let hi = r.below(next + 10);
            let lo = hi.saturating_sub(r.below(2000));
            let mut want: Vec<u64> = naive
                .iter()
                .filter(|e| (e.0, e.1) == (a.min(b), a.max(b)))
                .filter(|e| lo < e.2 && e.2 <= hi)
                .map(|e| e.2)
                .collect();
            want.reverse();
            t.seeks = 0;
            assert_eq!(t.range(a, b, lo, hi), want);
            assert_eq!(t.seeks, 1);
            t.seeks = 0;
            assert_eq!(t.range_per_column(a, b, lo, hi), want);
            assert_eq!(t.seeks, hi - lo);
        }
    }
}
