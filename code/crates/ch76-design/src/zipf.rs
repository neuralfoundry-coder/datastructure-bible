//! 재현 가능한 작업 부하 생성기.

/// xorshift64* 의사난수. 시드가 같으면 같은 수열을 낸다.
/// 벤치마크를 재현하려면 시드를 결과와 함께 기록해야 한다.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    /// O(1).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [0, 1) 균등 실수.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// [0, n) 균등 정수(작은 편향은 벤치마크 용도로 무시한다).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// 순위 k(0부터)가 1/(k+1)^s 에 비례하는 확률로 뽑히는 지프 분포.
/// 준비 O(n), 표본 하나 O(log n)(누적 분포 이진 탐색).
pub struct Zipf {
    cdf: Vec<f64>,
}

impl Zipf {
    pub fn new(n: usize, s: f64) -> Self {
        assert!(n > 0, "n은 1 이상");
        let mut cdf = Vec::with_capacity(n);
        let mut acc = 0.0;
        for k in 0..n {
            acc += 1.0 / ((k + 1) as f64).powf(s);
            cdf.push(acc);
        }
        for c in &mut cdf {
            *c /= acc;
        }
        Zipf { cdf }
    }
    pub fn sample(&self, rng: &mut Rng) -> usize {
        let u = rng.next_f64();
        let i = self.cdf.partition_point(|&c| c <= u);
        i.min(self.cdf.len() - 1)
    }
    /// 상위 k개 키가 차지하는 확률 질량.
    pub fn top_mass(&self, k: usize) -> f64 {
        if k == 0 {
            0.0
        } else {
            self.cdf[k.min(self.cdf.len()) - 1]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn zipf_matches_theory() {
        let z = Zipf::new(1000, 1.0);
        let mut rng = Rng::new(42);
        let mut top10 = 0;
        let n = 200_000;
        for _ in 0..n {
            if z.sample(&mut rng) < 10 {
                top10 += 1;
            }
        }
        let got = top10 as f64 / n as f64;
        assert!((got - z.top_mass(10)).abs() < 0.01, "{got}");
    }

    #[test]
    fn uniform_when_s_zero() {
        let z = Zipf::new(4, 0.0);
        assert!((z.top_mass(2) - 0.5).abs() < 1e-12);
        let mut rng = Rng::new(1);
        for _ in 0..1000 {
            assert!(z.sample(&mut rng) < 4);
        }
    }
}
