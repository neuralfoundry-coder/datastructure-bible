//! 거리 함수, 난수, 정확한(전수) 최근접 이웃.

use std::cmp::Ordering;

/// 유클리드 거리의 제곱. O(d).
pub fn l2(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

/// 의존성 없는 xorshift64* 난수(재현 가능한 실험용).
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [0, 1) 균등.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

/// (거리, id) 쌍. 거리로 비교한다(NaN 은 total_cmp 규칙).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cand(pub f32, pub u32);
impl Eq for Cand {}
impl PartialOrd for Cand {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Cand {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(self.1.cmp(&o.1))
    }
}

/// 전수 탐색(Flat). 정답 기준. O(n d + n log k).
pub fn brute_knn(data: &[Vec<f32>], q: &[f32], k: usize) -> Vec<Cand> {
    let mut all: Vec<Cand> = data
        .iter()
        .enumerate()
        .map(|(i, v)| Cand(l2(v, q), i as u32))
        .collect();
    all.sort();
    all.truncate(k);
    all
}

/// 재현율@k: 근사 결과 중 정답 k 개에 든 비율.
pub fn recall(approx: &[Cand], exact: &[Cand]) -> f64 {
    let hit = approx
        .iter()
        .filter(|a| exact.iter().any(|e| e.1 == a.1))
        .count();
    hit as f64 / exact.len() as f64
}
