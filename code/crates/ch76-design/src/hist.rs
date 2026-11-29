//! 로그–선형 지연 히스토그램(HDR 히스토그램의 축소판).
//!
//! 값 v 를 "2의 거듭제곱 구간 × 구간 안 SUB 칸"으로 나눠 센다.
//! 기록 O(1), 분위수 O(칸 수), 상대 오차 1/SUB 이하.

const SUB_BITS: u32 = 4;
const SUB: u64 = 1 << SUB_BITS; // 구간마다 16칸 → 상대 오차 6.25% 이하

/// 0..=u64::MAX 범위 값을 담는 고정 크기 히스토그램.
#[derive(Clone, Debug)]
pub struct Histogram {
    counts: Vec<u64>,
    total: u64,
    max: u64,
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

fn index_of(v: u64) -> usize {
    if v < SUB {
        return v as usize;
    }
    let msb = 63 - v.leading_zeros(); // v의 최상위 비트 위치
    let shift = msb - SUB_BITS;
    let sub = (v >> shift) & (SUB - 1);
    ((shift as u64 + 1) * SUB + sub) as usize
}

/// 칸 i가 담는 값의 하한.
fn lower_of(i: usize) -> u64 {
    let i = i as u64;
    if i < SUB {
        return i;
    }
    let shift = i / SUB - 1;
    let sub = i % SUB;
    (SUB | sub) << shift
}

impl Histogram {
    pub fn new() -> Self {
        let n = index_of(u64::MAX) + 1;
        Histogram {
            counts: vec![0; n],
            total: 0,
            max: 0,
        }
    }
    /// O(1).
    pub fn record(&mut self, v: u64) {
        self.counts[index_of(v)] += 1;
        self.total += 1;
        self.max = self.max.max(v);
    }
    pub fn len(&self) -> u64 {
        self.total
    }
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
    pub fn max(&self) -> u64 {
        self.max
    }
    /// q(0..=1) 분위수의 근삿값(그 칸의 하한). 비었으면 None.
    pub fn quantile(&self, q: f64) -> Option<u64> {
        if self.total == 0 {
            return None;
        }
        let rank = ((q * self.total as f64).ceil() as u64).max(1);
        let mut seen = 0;
        for (i, &c) in self.counts.iter().enumerate() {
            seen += c;
            if seen >= rank {
                return Some(lower_of(i).min(self.max));
            }
        }
        Some(self.max)
    }
    /// 두 히스토그램을 합친다. 서버 여러 대의 결과를 모을 때 쓴다.
    /// 평균끼리는 합칠 수 있어도 p99끼리는 합칠 수 없다는 점이 핵심이다.
    pub fn merge(&mut self, other: &Histogram) {
        for (a, b) in self.counts.iter_mut().zip(&other.counts) {
            *a += b;
        }
        self.total += other.total;
        self.max = self.max.max(other.max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zipf::Rng;

    fn exact(sorted: &[u64], q: f64) -> u64 {
        let rank = ((q * sorted.len() as f64).ceil() as usize).max(1);
        sorted[rank - 1]
    }

    #[test]
    fn index_roundtrip_bounds() {
        for v in [0u64, 1, 15, 16, 17, 31, 32, 1000, 1 << 40, u64::MAX] {
            let i = index_of(v);
            assert!(lower_of(i) <= v, "{v}");
            if i + 1 < index_of(u64::MAX) + 1 {
                assert!(v < lower_of(i + 1), "{v}");
            }
        }
    }

    #[test]
    fn quantiles_close_to_exact() {
        let mut rng = Rng::new(3);
        let mut h = Histogram::new();
        let mut xs = Vec::new();
        for _ in 0..50_000 {
            // 긴 꼬리: 대부분 작고 가끔 매우 크다
            let v = if rng.below(100) == 0 {
                rng.below(1_000_000)
            } else {
                rng.below(500)
            };
            h.record(v);
            xs.push(v);
        }
        xs.sort_unstable();
        for q in [0.5, 0.9, 0.99, 0.999, 1.0] {
            let e = exact(&xs, q) as f64;
            let g = h.quantile(q).unwrap() as f64;
            assert!(g <= e && e - g <= e / SUB as f64 + 1.0, "{q}");
        }
    }

    #[test]
    fn merge_equals_single() {
        let mut rng = Rng::new(9);
        let (mut a, mut b, mut all) =
            (Histogram::new(), Histogram::new(), Histogram::new());
        for i in 0..10_000 {
            let v = rng.below(1 << 20);
            if i % 3 == 0 {
                a.record(v)
            } else {
                b.record(v)
            }
            all.record(v);
        }
        a.merge(&b);
        for q in [0.5, 0.99] {
            assert_eq!(a.quantile(q), all.quantile(q));
        }
        assert!(Histogram::new().quantile(0.5).is_none());
    }
}
