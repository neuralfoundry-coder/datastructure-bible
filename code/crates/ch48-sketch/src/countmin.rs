//! 카운트–민 스케치(Cormode, Muthukrishnan 2005).

use crate::hash::hash_with_seed;
use std::hash::Hash;
use std::marker::PhantomData;

/// d 행 × w 열 카운터 표.
///
/// 오차 보장: 확률 1-δ 이상으로 f(x) ≤ f̂(x) ≤ f(x) + εN,
/// 여기서 w = ⌈e/ε⌉, d = ⌈ln(1/δ)⌉, N = 전체 증가량.
/// - `add`, `estimate`: O(d)
/// - 공간: O(d·w) = O((1/ε) ln(1/δ))
#[derive(Clone, Debug)]
pub struct CountMin<T: ?Sized> {
    table: Vec<u64>,
    w: usize,
    d: usize,
    seed: u64,
    total: u64,
    conservative: bool,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> CountMin<T> {
    /// 너비 w, 깊이 d.
    pub fn new(w: usize, d: usize, seed: u64) -> Self {
        assert!(w > 0 && d > 0);
        CountMin {
            table: vec![0; w * d],
            w,
            d,
            seed,
            total: 0,
            conservative: false,
            _t: PhantomData,
        }
    }

    /// 오차 ε 과 실패 확률 δ 로 크기를 정한다.
    pub fn with_error(eps: f64, delta: f64, seed: u64) -> Self {
        let w = (std::f64::consts::E / eps).ceil() as usize;
        let d = (1.0 / delta).ln().ceil().max(1.0) as usize;
        Self::new(w, d, seed)
    }

    /// 보수적 갱신(conservative update)을 켠다. 과대 추정이 줄지만
    /// 감소 연산과 병합을 쓸 수 없게 된다.
    pub fn conservative(mut self) -> Self {
        self.conservative = true;
        self
    }

    fn cols(&self, item: &T) -> impl Iterator<Item = usize> + '_ {
        let h = hash_with_seed(item, self.seed);
        let (h1, h2) = (h as u32 as u64, (h >> 32) | 1);
        let w = self.w as u64;
        (0..self.d).map(move |r| {
            let c = h1.wrapping_add((r as u64).wrapping_mul(h2)) % w;
            r * self.w + c as usize
        })
    }

    /// x 의 빈도를 c 만큼 늘린다. O(d).
    pub fn add(&mut self, item: &T, c: u64) {
        let idx: Vec<usize> = self.cols(item).collect();
        self.total += c;
        if self.conservative {
            let cur = idx.iter().map(|&i| self.table[i]).min().unwrap();
            let target = cur + c;
            for i in idx {
                if self.table[i] < target {
                    self.table[i] = target;
                }
            }
        } else {
            for i in idx {
                self.table[i] += c;
            }
        }
    }

    /// 빈도 추정(행별 최솟값). 과소 추정은 없다. O(d).
    pub fn estimate(&self, item: &T) -> u64 {
        self.cols(item).map(|i| self.table[i]).min().unwrap()
    }

    /// 지금까지 더한 총량 N.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// 같은 크기·시드의 스케치를 더한다(분산 집계). O(d·w).
    pub fn merge(&mut self, other: &Self) {
        assert!(!self.conservative && !other.conservative);
        assert_eq!(
            (self.w, self.d, self.seed),
            (other.w, other.d, other.seed)
        );
        for (a, b) in self.table.iter_mut().zip(&other.table) {
            *a += *b;
        }
        self.total += other.total;
    }

    /// (너비, 깊이).
    pub fn shape(&self) -> (usize, usize) {
        (self.w, self.d)
    }
}
