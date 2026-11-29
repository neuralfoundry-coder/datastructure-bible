//! 2단계 재귀 모델 색인(RMI, recursive model index).
//!
//! 1단계 선형 모델이 키를 2단계 모델 하나로 보내고, 2단계 선형
//! 회귀가 위치를 예측한다. 2단계 모델마다 학습 키에서 잰 최소·
//! 최대 오차를 저장해 그 범위만 이진 탐색한다. 학습에 없던 키는
//! 범위 밖일 수 있으므로 지수 탐색으로 보정한다.
use crate::lower_bound_in;

#[derive(Clone, Copy, Debug, Default)]
struct Linear {
    a: f64, // 기울기
    b: f64, // 절편
}

impl Linear {
    fn eval(&self, x: f64) -> f64 {
        self.a * x + self.b
    }
    /// 최소제곱 직선. 점이 하나 이하이거나 x가 모두 같으면 수평선.
    fn fit(pts: &[(f64, f64)]) -> Self {
        let n = pts.len() as f64;
        if pts.is_empty() {
            return Linear::default();
        }
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let (mut sxy, mut sxx) = (0.0, 0.0);
        for &(x, y) in pts {
            sxy += (x - mx) * (y - my);
            sxx += (x - mx) * (x - mx);
        }
        let a = if sxx > 0.0 { sxy / sxx } else { 0.0 };
        Linear { a, b: my - a * mx }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Leaf {
    model: Linear,
    lo_err: i64, // 실제 - 예측의 최솟값
    hi_err: i64, // 실제 - 예측의 최댓값
}

/// 정적 2단계 RMI.
#[derive(Debug, Clone)]
pub struct Rmi {
    keys: Vec<u64>,
    root: Linear,
    leaves: Vec<Leaf>,
    /// 지수 탐색 보정이 일어난 횟수(관찰용)
    pub fixups: std::cell::Cell<u64>,
}

impl Rmi {
    /// 정렬된 키와 2단계 모델 수로 학습한다. O(n).
    pub fn build(keys: Vec<u64>, n_leaves: usize) -> Self {
        assert!(n_leaves > 0);
        assert!(keys.windows(2).all(|w| w[0] <= w[1]), "정렬");
        let n = keys.len();
        let pts: Vec<(f64, f64)> = keys
            .iter()
            .enumerate()
            .map(|(i, &k)| (k as f64, i as f64))
            .collect();
        // 1단계: 위치를 [0, n_leaves)로 늘려 잡는 직선.
        let mut root = Linear::fit(&pts);
        let scale = n_leaves as f64 / n.max(1) as f64;
        root.a *= scale;
        root.b *= scale;
        let mut buckets = vec![Vec::new(); n_leaves];
        for &(x, y) in &pts {
            let l = route(&root, x, n_leaves);
            buckets[l].push((x, y));
        }
        let leaves = buckets
            .iter()
            .map(|b| {
                let m = Linear::fit(b);
                let (mut lo, mut hi) = (0i64, 0i64);
                for &(x, y) in b {
                    let e = y as i64 - m.eval(x).round() as i64;
                    lo = lo.min(e);
                    hi = hi.max(e);
                }
                Leaf {
                    model: m,
                    lo_err: lo,
                    hi_err: hi,
                }
            })
            .collect();
        Rmi {
            keys,
            root,
            leaves,
            fixups: Default::default(),
        }
    }

    /// `x` 이상 첫 위치. 학습 키는 O(log 오차폭), 그 밖은 보정.
    pub fn lower_bound(&self, x: u64) -> usize {
        let n = self.keys.len() as i64;
        if n == 0 {
            return 0;
        }
        let xf = x as f64;
        let leaf = &self.leaves[route(&self.root, xf, self.leaves.len())];
        let p = leaf.model.eval(xf).round() as i64;
        let lo = (p + leaf.lo_err).clamp(0, n) as usize;
        let hi = (p + leaf.hi_err + 1).clamp(0, n) as usize;
        let mut i = lower_bound_in(&self.keys, lo, hi.max(lo), x);
        // 검증: keys[i-1] < x <= keys[i] 이어야 한다.
        let ok_left = i == 0 || self.keys[i - 1] < x;
        let ok_right = i == self.keys.len() || self.keys[i] >= x;
        if !(ok_left && ok_right) {
            self.fixups.set(self.fixups.get() + 1);
            i = self.gallop(i, x);
        }
        i
    }

    /// i 근처에서 2배씩 넓혀 정답 구간을 찾는 지수 탐색.
    fn gallop(&self, i: usize, x: u64) -> usize {
        let k = &self.keys;
        let (mut lo, mut hi);
        if i < k.len() && k[i] < x {
            let mut step = 1;
            lo = i;
            hi = i + 1;
            while hi < k.len() && k[hi] < x {
                lo = hi;
                hi = (hi + step).min(k.len());
                step *= 2;
            }
        } else {
            let mut step = 1;
            hi = i;
            lo = i.saturating_sub(1);
            while lo > 0 && k[lo] >= x {
                hi = lo;
                lo = lo.saturating_sub(step);
                step *= 2;
            }
        }
        lower_bound_in(k, lo, hi.min(k.len()), x)
    }

    /// 2단계 모델들의 평균 오차 폭(hi - lo).
    pub fn mean_error_width(&self) -> f64 {
        let s: i64 = self.leaves.iter().map(|l| l.hi_err - l.lo_err).sum();
        s as f64 / self.leaves.len() as f64
    }
}

fn route(root: &Linear, x: f64, m: usize) -> usize {
    let r = root.eval(x);
    if r.is_nan() || r < 0.0 {
        0
    } else {
        (r as usize).min(m - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_and_tiny() {
        let r = Rmi::build(vec![], 4);
        assert_eq!(r.lower_bound(3), 0);
        let r = Rmi::build(vec![5, 5, 5], 2);
        assert_eq!(r.lower_bound(5), 0);
        assert_eq!(r.lower_bound(6), 3);
        assert_eq!(r.lower_bound(0), 0);
    }

    #[test]
    fn random_with_duplicates_and_skew() {
        let mut rng = Rng::new(23);
        for round in 0..60 {
            let n = 1 + rng.below(5000) as usize;
            let mut keys: Vec<u64> = (0..n)
                .map(|_| {
                    // 절반은 좁은 구간에 몰린 키(치우친 분포)
                    if rng.below(2) == 0 {
                        rng.below(1000)
                    } else {
                        rng.below(1 << 40)
                    }
                })
                .collect();
            keys.sort();
            let m = 1 + (round % 7) * 30;
            let rmi = Rmi::build(keys.clone(), m);
            for _ in 0..300 {
                let x = match rng.below(3) {
                    0 => keys[rng.below(n as u64) as usize],
                    1 => rng.below(2000),
                    _ => rng.below(1 << 41),
                };
                let want = keys.partition_point(|&k| k < x);
                assert_eq!(rmi.lower_bound(x), want, "x={x}");
            }
        }
    }

    #[test]
    fn uniform_keys_have_small_error() {
        let keys: Vec<u64> =
            (0..100_000u64).map(|i| i * 1000 + 7).collect();
        let rmi = Rmi::build(keys, 100);
        assert!(rmi.mean_error_width() <= 2.0);
    }
}
