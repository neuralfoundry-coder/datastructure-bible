//! 표준 블룸 필터.

use crate::hash::double_hash;
use std::hash::Hash;
use std::marker::PhantomData;

/// n 개를 넣고 거짓 양성률 p 를 원할 때의 최적 비트 수 m.
/// m = -n ln p / (ln 2)^2
pub fn optimal_bits(n: usize, p: f64) -> usize {
    assert!(n > 0 && p > 0.0 && p < 1.0);
    let ln2 = std::f64::consts::LN_2;
    ((-(n as f64) * p.ln()) / (ln2 * ln2)).ceil() as usize
}

/// m 비트에 n 개를 넣을 때의 최적 해시 개수 k = (m/n) ln 2.
pub fn optimal_hashes(m: usize, n: usize) -> u32 {
    let k = (m as f64 / n as f64) * std::f64::consts::LN_2;
    k.round().max(1.0) as u32
}

/// 이론 거짓 양성률 (1 - e^{-kn/m})^k.
pub fn false_positive_rate(m: usize, n: usize, k: u32) -> f64 {
    let e = (-(k as f64) * n as f64 / m as f64).exp();
    (1.0 - e).powi(k as i32)
}

/// 비트 배열 하나와 해시 k 개로 이루어진 블룸 필터.
///
/// - `insert`, `contains`: O(k)
/// - 공간: m 비트 (64비트 단어 단위로 올림)
/// - 거짓 음성은 없고, 거짓 양성은 확률적으로 있다.
#[derive(Clone, Debug)]
pub struct BloomFilter<T: ?Sized> {
    words: Vec<u64>,
    m: u64,
    k: u32,
    seed: u64,
    count: usize,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> BloomFilter<T> {
    /// 비트 수 m 과 해시 개수 k 를 직접 정한다.
    pub fn new(m: usize, k: u32, seed: u64) -> Self {
        assert!(m > 0 && k > 0, "m, k 는 양수여야 한다");
        BloomFilter {
            words: vec![0; m.div_ceil(64)],
            m: m as u64,
            k,
            seed,
            count: 0,
            _t: PhantomData,
        }
    }

    /// 예상 원소 수와 목표 거짓 양성률로 크기를 정한다.
    pub fn with_rate(n: usize, p: f64, seed: u64) -> Self {
        let m = optimal_bits(n, p);
        Self::new(m, optimal_hashes(m, n), seed)
    }

    /// i 번째 비트 위치: g_i(x) = h1 + i*h2 (mod m).
    fn positions(&self, item: &T) -> impl Iterator<Item = u64> {
        let (h1, h2) = double_hash(item, self.seed);
        let m = self.m;
        (0..self.k as u64)
            .map(move |i| h1.wrapping_add(i.wrapping_mul(h2)) % m)
    }

    /// 원소를 넣는다. O(k).
    pub fn insert(&mut self, item: &T) {
        let pos: Vec<u64> = self.positions(item).collect();
        for p in pos {
            self.words[(p / 64) as usize] |= 1 << (p % 64);
        }
        self.count += 1;
    }

    /// "아마 있다"(true) 또는 "확실히 없다"(false). O(k).
    pub fn contains(&self, item: &T) -> bool {
        self.positions(item)
            .all(|p| self.words[(p / 64) as usize] >> (p % 64) & 1 == 1)
    }

    /// 켜진 비트 수. O(m/64).
    pub fn ones(&self) -> u64 {
        self.words.iter().map(|w| w.count_ones() as u64).sum()
    }

    /// 켜진 비트 비율로 원소 수를 추정한다(Swamidass–Baldi).
    /// n ≈ -(m/k) ln(1 - X/m)
    pub fn estimate_len(&self) -> f64 {
        let m = self.m as f64;
        let x = self.ones() as f64;
        -(m / self.k as f64) * (1.0 - x / m).ln()
    }

    /// 같은 m, k, seed 인 두 필터의 합집합(비트 OR). O(m/64).
    pub fn union_with(&mut self, other: &Self) {
        assert_eq!(
            (self.m, self.k, self.seed),
            (other.m, other.k, other.seed)
        );
        for (a, b) in self.words.iter_mut().zip(&other.words) {
            *a |= *b;
        }
        self.count += other.count;
    }

    /// 비트 수 m.
    pub fn bits(&self) -> usize {
        self.m as usize
    }

    /// 해시 개수 k.
    pub fn hashes(&self) -> u32 {
        self.k
    }

    /// insert 호출 횟수(중복 포함).
    pub fn inserted(&self) -> usize {
        self.count
    }
}
