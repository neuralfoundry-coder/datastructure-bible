//! 카운트 스케치(Charikar, Chen, Farach-Colton 2002).

use crate::hash::{hash_with_seed, mix64};
use std::hash::Hash;
use std::marker::PhantomData;

/// 행마다 ±1 부호 해시를 곱해 더하고, 행별 추정의 중앙값을 쓴다.
/// 불편 추정량이며 오차는 L2 노름에 비례한다(감소도 허용).
/// - `add`, `estimate`: O(d) (중앙값 계산 포함 O(d log d))
#[derive(Clone, Debug)]
pub struct CountSketch<T: ?Sized> {
    table: Vec<i64>,
    w: usize,
    d: usize,
    seed: u64,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> CountSketch<T> {
    /// 너비 w, 깊이 d(홀수 권장).
    pub fn new(w: usize, d: usize, seed: u64) -> Self {
        assert!(w > 0 && d > 0);
        CountSketch {
            table: vec![0; w * d],
            w,
            d,
            seed,
            _t: PhantomData,
        }
    }

    fn cells(&self, item: &T) -> Vec<(usize, i64)> {
        let mut h = hash_with_seed(item, self.seed);
        (0..self.d)
            .map(|r| {
                h = mix64(h);
                let c = ((h as u32 as u64 * self.w as u64) >> 32) as usize;
                let sign = if h >> 63 == 0 { 1 } else { -1 };
                (r * self.w + c, sign)
            })
            .collect()
    }

    /// x 의 빈도를 c 만큼 바꾼다(음수 허용).
    pub fn add(&mut self, item: &T, c: i64) {
        for (i, s) in self.cells(item) {
            self.table[i] += s * c;
        }
    }

    /// 행별 추정 s·C[r][h_r(x)] 의 중앙값.
    pub fn estimate(&self, item: &T) -> i64 {
        let mut v: Vec<i64> = self
            .cells(item)
            .into_iter()
            .map(|(i, s)| s * self.table[i])
            .collect();
        v.sort_unstable();
        let n = v.len();
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2
        }
    }
}
