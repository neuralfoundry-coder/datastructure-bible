//! 48장: 빈도 추정 스케치와 헤비 히터.
//!
//! - [`CountMin`]: 과소 추정 없는 빈도 추정(보수적 갱신 지원)
//! - [`CountSketch`]: 불편 추정, 음수 갱신 허용
//! - [`MisraGries`], [`SpaceSaving`]: 결정적 헤비 히터 요약

pub mod countmin;
pub mod countsketch;
pub mod hash;
pub mod heavy;

pub use countmin::CountMin;
pub use countsketch::CountSketch;
pub use heavy::{MisraGries, SpaceSaving};

/// 지프(Zipf) 분포 비슷한 스트림 생성기(테스트·예제용).
/// 원소 i(1..=u)의 확률이 1/i^s 에 비례한다. 역누적 분포 표 사용.
pub fn zipf_stream(u: usize, s: f64, len: usize, seed: u64) -> Vec<u32> {
    let mut cdf = Vec::with_capacity(u);
    let mut acc = 0.0;
    for i in 1..=u {
        acc += 1.0 / (i as f64).powf(s);
        cdf.push(acc);
    }
    let mut r = hash::XorShift(seed | 1);
    (0..len)
        .map(|_| {
            let x = (r.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
            let t = x * acc;
            cdf.partition_point(|&c| c < t) as u32 + 1
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn exact(s: &[u32]) -> HashMap<u32, u64> {
        let mut m = HashMap::new();
        for &x in s {
            *m.entry(x).or_insert(0) += 1;
        }
        m
    }

    #[test]
    fn sizing_from_error() {
        let cm: CountMin<u32> = CountMin::with_error(0.001, 0.01, 0);
        assert_eq!(cm.shape(), (2719, 5));
    }

    /// HashMap 정답과 비교: 과소 추정 없음, εN 초과 오차 비율 ≤ δ.
    #[test]
    fn countmin_guarantee_against_hashmap() {
        let s = zipf_stream(50_000, 1.1, 200_000, 7);
        let ex = exact(&s);
        let eps = 0.001;
        let mut cm = CountMin::with_error(eps, 0.01, 3);
        let mut cu = CountMin::with_error(eps, 0.01, 3).conservative();
        for x in &s {
            cm.add(x, 1);
            cu.add(x, 1);
        }
        let bound = (eps * s.len() as f64) as u64;
        let mut bad = 0;
        for (x, &f) in &ex {
            let (a, b) = (cm.estimate(x), cu.estimate(x));
            assert!(a >= f && b >= f, "과소 추정");
            assert!(b <= a, "보수적 갱신이 더 커졌다");
            if a > f + bound {
                bad += 1;
            }
        }
        assert!((bad as f64) < 0.01 * ex.len() as f64, "bad={bad}");
        // 한 번도 안 나온 원소도 과대 추정만 한다.
        assert!(cm.estimate(&999_999) <= bound * 2);
    }

    #[test]
    fn countmin_merge_equals_single() {
        let s = zipf_stream(1000, 1.0, 20_000, 1);
        let mut all = CountMin::new(256, 4, 9);
        let mut a = CountMin::new(256, 4, 9);
        let mut b = CountMin::new(256, 4, 9);
        for (i, x) in s.iter().enumerate() {
            all.add(x, 1);
            if i % 2 == 0 {
                a.add(x, 1)
            } else {
                b.add(x, 1)
            }
        }
        a.merge(&b);
        for x in 1..=1000u32 {
            assert_eq!(a.estimate(&x), all.estimate(&x));
        }
        assert_eq!(a.total(), 20_000);
    }

    #[test]
    fn countsketch_tracks_heavy_and_deletions() {
        let s = zipf_stream(10_000, 1.2, 100_000, 5);
        let ex = exact(&s);
        let mut cs = CountSketch::new(2048, 5, 11);
        for x in &s {
            cs.add(x, 1);
        }
        let mut top: Vec<_> = ex.iter().collect();
        top.sort_by(|a, b| b.1.cmp(a.1));
        for (x, &f) in top.iter().take(20) {
            let e = cs.estimate(*x);
            let err = (e - f as i64).abs() as f64;
            assert!(err < 0.02 * f as f64 + 50.0, "{x}: {e} vs {f}");
        }
        // 모두 지우면 0 근처로 돌아온다(정확히 0).
        for x in &s {
            cs.add(x, -1);
        }
        assert_eq!(cs.estimate(&1), 0);
    }

    #[test]
    fn misra_gries_finds_all_heavy() {
        let s = zipf_stream(5000, 1.3, 100_000, 2);
        let ex = exact(&s);
        let k = 50;
        let mut mg = MisraGries::new(k);
        for &x in &s {
            mg.add(x);
        }
        let n = s.len() as u64;
        for (x, &f) in &ex {
            let e = mg.estimate(x);
            assert!(e <= f && f - e <= n / k as u64);
            if f > n / k as u64 {
                assert!(e > 0, "헤비 히터 {x} 누락");
            }
        }
    }

    #[test]
    fn space_saving_bounds() {
        let s = zipf_stream(5000, 1.1, 100_000, 4);
        let ex = exact(&s);
        let k = 100;
        let mut ss = SpaceSaving::new(k);
        for &x in &s {
            ss.add(x);
        }
        let n = s.len() as u64;
        for (x, e, err) in ss.top() {
            let f = ex[&x];
            assert!(f <= e && e - err <= f, "{x}: {f} {e} {err}");
            assert!(err <= n / k as u64);
        }
        for (x, &f) in &ex {
            if f > n / k as u64 {
                assert!(ss.estimate(x) >= f, "헤비 히터 {x} 누락");
            }
        }
        let sum: u64 = ss.top().iter().map(|t| t.1).sum();
        assert_eq!(sum, n, "Space-Saving 카운트 합은 N");
    }

    #[test]
    fn edge_cases() {
        let mut mg = MisraGries::new(2);
        for x in [1, 1, 2, 1, 3] {
            mg.add(x);
        }
        assert_eq!(mg.candidates()[0].0, 1);
        let mut ss = SpaceSaving::new(1);
        for x in [5, 6, 5] {
            ss.add(x);
        }
        assert_eq!(ss.top(), vec![(5, 3, 2)]);
        let cm: CountMin<str> = CountMin::new(1, 1, 0);
        assert_eq!(cm.estimate("x"), 0);
    }
}
