//! 표준 리본 필터(Dillinger, Walzer 2021)의 단순화 판.
//!
//! 각 키는 시작 열 s 와 64비트 계수 c 를 받는다. 키마다
//! "S[s..s+64] 중 c 가 고른 열들의 XOR = 지문" 이라는 GF(2)
//! 일차방정식 하나가 생기고, 띠(band) 모양 행렬을 즉석 가우스
//! 소거로 풀어 해 S 를 저장한다.

use crate::hash::{hash_with_seed, mix64};
use std::hash::Hash;

/// 띠 너비.
pub const W: usize = 64;

/// 8비트 지문 리본 필터. 정적 집합 전용.
/// - 구축: 기대 O(n·W/64), 조회: O(1)(연속 64열 읽기)
#[derive(Clone, Debug)]
pub struct Ribbon8 {
    seed: u64,
    m: usize,
    sol: Vec<u8>,
}

fn key_params(h: u64, m: usize) -> (usize, u64, u8) {
    let starts = (m - W + 1) as u64;
    let s = ((h as u128 * starts as u128) >> 64) as usize;
    let c = mix64(h ^ 0xa076_1d64_78bd_642f) | 1; // 첫 열은 항상 1
    let fp = (mix64(h) >> 56) as u8;
    (s, c, fp)
}

impl Ribbon8 {
    /// 키들로 필터를 만든다. 슬롯 여유는 `overhead`(예: 0.08 = 8%).
    pub fn build<T: Hash>(items: &[T], overhead: f64) -> Ribbon8 {
        let mut seed = 0xfeed_u64;
        loop {
            let mut ks: Vec<u64> =
                items.iter().map(|x| hash_with_seed(x, seed)).collect();
            ks.sort_unstable();
            ks.dedup();
            let m = W + ((1.0 + overhead) * ks.len() as f64) as usize;
            if let Some(sol) = Self::solve(&ks, m) {
                return Ribbon8 { seed, m, sol };
            }
            seed = mix64(seed);
        }
    }

    fn solve(keys: &[u64], m: usize) -> Option<Vec<u8>> {
        let mut coef = vec![0u64; m];
        let mut res = vec![0u8; m];
        'keys: for &h in keys {
            let (mut i, mut c, mut r) = key_params(h, m);
            loop {
                if coef[i] == 0 {
                    coef[i] = c; // 피벗 열 i 를 가진 새 행
                    res[i] = r;
                    continue 'keys;
                }
                c ^= coef[i];
                r ^= res[i];
                if c == 0 {
                    if r == 0 {
                        continue 'keys; // 중복 방정식
                    }
                    return None; // 모순: 시드를 바꾼다
                }
                let z = c.trailing_zeros() as usize;
                i += z;
                c >>= z;
            }
        }
        // 뒤에서부터 대입(back substitution). 빈 행은 0 으로 둔다.
        let mut sol = vec![0u8; m];
        for i in (0..m).rev() {
            let c = coef[i];
            if c == 0 {
                continue;
            }
            let mut v = res[i];
            let mut rest = c >> 1;
            let mut j = 1;
            while rest != 0 {
                let z = rest.trailing_zeros() as usize;
                j += z;
                v ^= sol[i + j];
                rest >>= z + 1;
                j += 1;
            }
            sol[i] = v;
        }
        Some(sol)
    }

    /// 아마 있으면 true. O(1).
    pub fn contains<T: Hash + ?Sized>(&self, item: &T) -> bool {
        let h = hash_with_seed(item, self.seed);
        let (s, c, fp) = key_params(h, self.m);
        let mut acc = 0u8;
        let mut rest = c;
        let mut j = 0;
        while rest != 0 {
            let z = rest.trailing_zeros() as usize;
            j += z;
            acc ^= self.sol[s + j];
            rest >>= z + 1;
            j += 1;
        }
        acc == fp
    }

    /// 사용 바이트 수.
    pub fn size_in_bytes(&self) -> usize {
        self.sol.len()
    }
}
