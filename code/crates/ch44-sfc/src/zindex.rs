//! 모턴 부호로 정렬한 배열 위의 격자 색인(1차원 B-트리 흉내).

use crate::morton;

/// 좌표는 0..2^16 정수 격자. 키는 32비트 모턴 부호.
pub struct ZIndex<T> {
    items: Vec<(u64, (u32, u32), T)>,
}

/// 질의 통계: 훑은 항목 수와 결과 수의 차이가 거짓 양성이다.
#[derive(Debug, Default, PartialEq)]
pub struct Stats {
    pub ranges: usize,
    pub scanned: usize,
    pub hits: usize,
}

pub const BITS: u32 = 16;

impl<T> ZIndex<T> {
    /// 정렬 한 번으로 만든다. O(n log n).
    pub fn build(pts: Vec<((u32, u32), T)>) -> Self {
        let mut items: Vec<_> = pts
            .into_iter()
            .map(|(p, t)| {
                assert!(p.0 < 1 << BITS && p.1 < 1 << BITS);
                (morton::encode(p.0, p.1), p, t)
            })
            .collect();
        items.sort_by_key(|e| e.0);
        ZIndex { items }
    }

    /// 방법 1: [z(최소 모서리), z(최대 모서리)] 한 구간을 통째로
    /// 훑는다. 구간 안에 상자 밖 점이 많이 섞일 수 있다.
    pub fn query_one_range(
        &self,
        lo: (u32, u32),
        hi: (u32, u32),
    ) -> (Vec<&T>, Stats) {
        let zr = [(morton::encode(lo.0, lo.1), morton::encode(hi.0, hi.1))];
        self.scan(&zr, lo, hi)
    }

    /// 방법 2: 상자를 사분 트리 칸으로 쪼개 Z-구간 여러 개로 덮는다.
    /// `max_ranges` 를 넘지 않게 덜 쪼갠다(훑기는 늘고 탐색은 준다).
    pub fn query(
        &self,
        lo: (u32, u32),
        hi: (u32, u32),
        max_ranges: usize,
    ) -> (Vec<&T>, Stats) {
        let zr = cover(lo, hi, max_ranges);
        self.scan(&zr, lo, hi)
    }

    fn scan(
        &self,
        zr: &[(u64, u64)],
        lo: (u32, u32),
        hi: (u32, u32),
    ) -> (Vec<&T>, Stats) {
        let mut st = Stats {
            ranges: zr.len(),
            ..Stats::default()
        };
        let mut out = Vec::new();
        for &(a, b) in zr {
            // 이분 탐색으로 구간 시작을 찾고 b 까지 훑는다.
            let s = self.items.partition_point(|e| e.0 < a);
            for (z, p, t) in &self.items[s..] {
                if *z > b {
                    break;
                }
                st.scanned += 1;
                if lo.0 <= p.0 && p.0 <= hi.0 && lo.1 <= p.1 && p.1 <= hi.1
                {
                    out.push(t);
                }
            }
        }
        st.hits = out.len();
        (out, st)
    }
}

/// 상자 [lo, hi] 를 덮는 Z-구간 목록(정렬, 인접 구간 병합).
pub fn cover(
    lo: (u32, u32),
    hi: (u32, u32),
    max_ranges: usize,
) -> Vec<(u64, u64)> {
    // 너비 우선으로 칸을 쪼갠다: (칸 x0, y0, 한 변 비트 수).
    let mut frontier = vec![(0u32, 0u32, BITS)];
    let mut done: Vec<(u64, u64)> = Vec::new();
    while let Some(_) = frontier.first() {
        let mut next = Vec::new();
        for &(x0, y0, b) in &frontier {
            let side = 1u32 << b;
            let (x1, y1) = (x0 + side - 1, y0 + side - 1);
            if x1 < lo.0 || x0 > hi.0 || y1 < lo.1 || y0 > hi.1 {
                continue; // 상자 밖
            }
            let z0 = morton::encode(x0, y0);
            let inside =
                lo.0 <= x0 && x1 <= hi.0 && lo.1 <= y0 && y1 <= hi.1;
            if inside || b == 0 {
                done.push((z0, z0 + (1u64 << (2 * b)) - 1));
            } else {
                let h = side / 2;
                for (dx, dy) in [(0, 0), (h, 0), (0, h), (h, h)] {
                    next.push((x0 + dx, y0 + dy, b - 1));
                }
            }
        }
        if done.len() + next.len() > max_ranges {
            // 더 쪼개면 한도를 넘는다: 남은 칸을 통째로 넣고 멈춘다.
            for &(x0, y0, b) in &frontier {
                let side = 1u32 << b;
                let (x1, y1) = (x0 + side - 1, y0 + side - 1);
                let out = x1 < lo.0 || x0 > hi.0 || y1 < lo.1 || y0 > hi.1;
                let inside =
                    lo.0 <= x0 && x1 <= hi.0 && lo.1 <= y0 && y1 <= hi.1;
                if !out && !inside && b > 0 {
                    let z0 = morton::encode(x0, y0);
                    done.push((z0, z0 + (1u64 << (2 * b)) - 1));
                }
            }
            break;
        }
        frontier = next;
    }
    done.sort();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (a, b) in done {
        match merged.last_mut() {
            Some(l) if l.1 + 1 >= a => l.1 = l.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}
