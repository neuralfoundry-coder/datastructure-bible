//! ε-오차 조각별 선형 근사(piecewise linear approximation) 색인.
//!
//! 각 조각은 (첫 키, 첫 위치, 기울기)다. 조각 안의 모든 키 k에
//! 대해 |예측(k) - 실제 위치| <= ε 이다. 여기서는 "줄어드는 원뿔"
//! (shrinking cone) 탐욕법으로 조각을 만든다. PGM-인덱스는 볼록
//! 껍질로 조각 수가 최소인 분할을 구하지만, 질의 방식은 같다.
use crate::lower_bound_in;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub key: u64,
    pub pos: usize,
    pub slope: f64,
}

/// 정적 학습형 색인.
#[derive(Debug, Clone)]
pub struct PlaIndex {
    keys: Vec<u64>,
    segs: Vec<Segment>,
    eps: usize,
}

impl PlaIndex {
    /// 정렬·중복 없는 `keys`로 만든다. O(n) 시간.
    pub fn build(keys: Vec<u64>, eps: usize) -> Self {
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "정렬·유일");
        let segs = segment(&keys, eps as f64);
        PlaIndex { keys, segs, eps }
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segs
    }

    /// 키 `x`의 예측 위치(조각 경계로 자름)와 조각 번호.
    fn predict(&self, x: u64) -> usize {
        // 첫 키가 x 이하인 마지막 조각. 조각 수 m에 대해 O(log m).
        let s = self.segs.partition_point(|s| s.key <= x);
        if s == 0 {
            return 0;
        }
        let g = self.segs[s - 1];
        let end = self.segs.get(s).map_or(self.keys.len(), |n| n.pos);
        let p = g.pos as f64 + g.slope * (x - g.key) as f64;
        (p.max(0.0) as usize).clamp(g.pos, end)
    }

    /// `x` 이상인 첫 키의 위치. O(log m + log ε).
    pub fn lower_bound(&self, x: u64) -> usize {
        let n = self.keys.len();
        if n == 0 {
            return 0;
        }
        let p = self.predict(x);
        // 부동소수점 반올림을 감안해 창을 2칸 넓힌다.
        let lo = p.saturating_sub(self.eps + 2);
        let hi = (p + self.eps + 3).min(n);
        lower_bound_in(&self.keys, lo, hi, x)
    }

    pub fn contains(&self, x: u64) -> bool {
        self.keys.get(self.lower_bound(x)) == Some(&x)
    }

    /// 색인 자체의 크기(바이트). 키 배열은 빼고 센다.
    pub fn model_bytes(&self) -> usize {
        self.segs.len() * std::mem::size_of::<Segment>()
    }
}

/// 줄어드는 원뿔 탐욕 분할. 각 점에서 가능한 기울기 구간
/// [lo, hi]를 좁혀 가다가 비면 새 조각을 연다.
pub fn segment(keys: &[u64], eps: f64) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        let (k0, p0) = (keys[i], i);
        let (mut lo, mut hi) = (0.0f64, f64::INFINITY);
        let mut j = i + 1;
        while j < keys.len() {
            let dx = (keys[j] - k0) as f64;
            let dy = (j - p0) as f64;
            let (a, b) = ((dy - eps) / dx, (dy + eps) / dx);
            let (nlo, nhi) = (lo.max(a), hi.min(b));
            if nlo > nhi {
                break;
            }
            lo = nlo;
            hi = nhi;
            j += 1;
        }
        let slope = if hi.is_finite() { (lo + hi) / 2.0 } else { lo };
        out.push(Segment {
            key: k0,
            pos: p0,
            slope,
        });
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeSet;

    fn random_keys(r: &mut Rng, n: usize, span: u64) -> Vec<u64> {
        let s: BTreeSet<u64> = (0..n).map(|_| r.below(span)).collect();
        s.into_iter().collect()
    }

    #[test]
    fn empty_and_single() {
        let ix = PlaIndex::build(vec![], 4);
        assert_eq!(ix.lower_bound(10), 0);
        assert!(!ix.contains(0));
        let ix = PlaIndex::build(vec![7], 0);
        assert_eq!(ix.lower_bound(0), 0);
        assert_eq!(ix.lower_bound(7), 0);
        assert_eq!(ix.lower_bound(8), 1);
        assert_eq!(ix.lower_bound(u64::MAX), 1);
    }

    #[test]
    fn linear_keys_need_one_segment() {
        let keys: Vec<u64> = (0..10_000).map(|i| 1000 + 3 * i).collect();
        let ix = PlaIndex::build(keys, 0);
        assert_eq!(ix.segments().len(), 1);
    }

    #[test]
    fn error_bound_holds_on_keys() {
        let mut r = Rng::new(5);
        for eps in [0usize, 1, 4, 32, 128] {
            let keys = random_keys(&mut r, 20_000, 1 << 40);
            let segs = segment(&keys, eps as f64);
            let mut s = 0;
            for (i, &k) in keys.iter().enumerate() {
                while s + 1 < segs.len() && segs[s + 1].key <= k {
                    s += 1;
                }
                let g = segs[s];
                let p = g.pos as f64 + g.slope * (k - g.key) as f64;
                assert!((p - i as f64).abs() <= eps as f64 + 1e-6);
            }
        }
    }

    #[test]
    fn random_against_partition_point() {
        let mut r = Rng::new(17);
        for round in 0..100 {
            let n = r.below(3000) as usize + round;
            let span = 1 + r.below(1 << (10 + round % 40));
            let keys = random_keys(&mut r, n, span);
            let eps = [0, 2, 16, 64][round % 4];
            let ix = PlaIndex::build(keys.clone(), eps);
            for _ in 0..200 {
                let x = r.below(span + 10);
                let want = keys.partition_point(|&k| k < x);
                assert_eq!(ix.lower_bound(x), want);
                assert_eq!(ix.contains(x), keys.binary_search(&x).is_ok());
            }
        }
    }

    #[test]
    fn segments_shrink_as_eps_grows() {
        let mut r = Rng::new(99);
        let keys = random_keys(&mut r, 100_000, 1 << 48);
        let mut prev = usize::MAX;
        for eps in [4, 16, 64, 256] {
            let m = segment(&keys, eps as f64).len();
            println!("eps={eps:>3} segments={m}");
            assert!(m <= prev);
            prev = m;
        }
    }
}
