//! 학습형 블룸 필터: 모델 점수가 문턱 이상이면 "있음", 아니면
//! 모델이 놓친 키만 담은 백업 블룸 필터에 묻는다.
//! 거짓 음성은 생기지 않는다(백업이 모델의 실수를 모두 담는다).
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// 표준 블룸 필터. 삽입·조회 O(k).
#[derive(Debug, Clone)]
pub struct Bloom {
    bits: Vec<u64>,
    m: u64,
    k: u32,
}

impl Bloom {
    /// 원소 `n`개, 목표 거짓 양성률 `fpr`에 맞춘 필터.
    pub fn with_rate(n: usize, fpr: f64) -> Self {
        let n = n.max(1) as f64;
        let ln2 = std::f64::consts::LN_2;
        let m = (-(n * fpr.ln()) / (ln2 * ln2)).ceil().max(64.0) as u64;
        let k = ((m as f64 / n) * ln2).round().max(1.0) as u32;
        Bloom {
            bits: vec![0; m.div_ceil(64) as usize],
            m,
            k,
        }
    }

    fn hashes<T: Hash>(&self, x: &T) -> (u64, u64) {
        let mut h = DefaultHasher::new();
        x.hash(&mut h);
        let a = h.finish();
        0x9E37_79B9u64.hash(&mut h);
        (a, h.finish() | 1)
    }

    pub fn insert<T: Hash>(&mut self, x: &T) {
        let (a, b) = self.hashes(x);
        for i in 0..self.k as u64 {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m;
            self.bits[(p / 64) as usize] |= 1 << (p % 64);
        }
    }

    pub fn contains<T: Hash>(&self, x: &T) -> bool {
        let (a, b) = self.hashes(x);
        (0..self.k as u64).all(|i| {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m;
            self.bits[(p / 64) as usize] >> (p % 64) & 1 == 1
        })
    }

    pub fn bytes(&self) -> usize {
        self.bits.len() * 8
    }
}

/// 키가 집합에 있을 "가능성 점수"를 [0, 1]로 내는 모델.
pub trait Scorer<T> {
    fn score(&self, x: &T) -> f64;
}

/// 학습형 블룸 필터.
pub struct LearnedBloom<T, S> {
    model: S,
    tau: f64,
    backup: Bloom,
    _p: std::marker::PhantomData<T>,
}

impl<T: Hash, S: Scorer<T>> LearnedBloom<T, S> {
    /// 키 집합과 모델, 문턱 `tau`, 백업 목표 거짓 양성률로 만든다.
    pub fn build(keys: &[T], model: S, tau: f64, fpr: f64) -> Self {
        let missed: Vec<&T> =
            keys.iter().filter(|k| model.score(k) < tau).collect();
        let mut backup = Bloom::with_rate(missed.len(), fpr);
        for k in &missed {
            backup.insert(*k);
        }
        LearnedBloom {
            model,
            tau,
            backup,
            _p: Default::default(),
        }
    }

    pub fn contains(&self, x: &T) -> bool {
        self.model.score(x) >= self.tau || self.backup.contains(x)
    }

    pub fn backup_bytes(&self) -> usize {
        self.backup.bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashSet;

    /// 예시 모델: "키의 상위 비트가 특정 범위에 있으면 점수 높음".
    /// 실제로는 URL 문자열에 대한 신경망 같은 분류기가 들어간다.
    struct RangeModel;
    impl Scorer<u64> for RangeModel {
        fn score(&self, x: &u64) -> f64 {
            if (*x >> 32) < 100 {
                0.9
            } else {
                0.1
            }
        }
    }

    fn dataset(r: &mut Rng) -> (Vec<u64>, HashSet<u64>) {
        // 키의 90%는 모델이 잘 맞히는 구역, 10%는 아무 데나.
        let mut keys = Vec::new();
        for i in 0..20_000 {
            let k = if i % 10 == 0 {
                r.next_u64()
            } else {
                (r.below(100) << 32) | r.below(1 << 32)
            };
            keys.push(k);
        }
        let set = keys.iter().copied().collect();
        (keys, set)
    }

    #[test]
    fn plain_bloom_no_false_negative() {
        let mut r = Rng::new(1);
        let mut b = Bloom::with_rate(1000, 0.01);
        let xs: Vec<u64> = (0..1000).map(|_| r.next_u64()).collect();
        for x in &xs {
            b.insert(x);
        }
        assert!(xs.iter().all(|x| b.contains(x)));
    }

    #[test]
    fn learned_bloom_never_misses_a_key() {
        let mut r = Rng::new(2);
        let (keys, set) = dataset(&mut r);
        let lbf = LearnedBloom::build(&keys, RangeModel, 0.5, 0.01);
        assert!(keys.iter().all(|k| lbf.contains(k)));
        // 음성 질의: 모델이 "아니다"라 할 구역의 키만 쓰면 FPR은
        // 백업의 FPR에 가깝다.
        let mut fp = 0;
        let mut total = 0;
        while total < 50_000 {
            let x = (r.below(1 << 30) + 200) << 32 | r.below(1 << 32);
            if set.contains(&x) {
                continue;
            }
            total += 1;
            fp += lbf.contains(&x) as u32;
        }
        let rate = fp as f64 / total as f64;
        assert!(rate < 0.03, "rate={rate}");
        // 백업은 전체 키의 약 10%만 담으므로 일반 필터보다 작다.
        let plain = Bloom::with_rate(keys.len(), 0.01);
        assert!(lbf.backup_bytes() * 5 < plain.bytes());
    }

    /// 모델이 좋아하는 구역의 음성 질의에는 거짓 양성이 몰린다.
    #[test]
    fn adversarial_queries_break_fpr() {
        let mut r = Rng::new(3);
        let (keys, set) = dataset(&mut r);
        let lbf = LearnedBloom::build(&keys, RangeModel, 0.5, 0.01);
        let mut fp = 0;
        let mut total = 0;
        while total < 10_000 {
            let x = (r.below(100) << 32) | r.below(1 << 32);
            if set.contains(&x) {
                continue;
            }
            total += 1;
            fp += lbf.contains(&x) as u32;
        }
        assert_eq!(fp, total);
    }
}
