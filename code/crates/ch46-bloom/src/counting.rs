//! 계수형 블룸 필터(counting Bloom filter).

use crate::hash::double_hash;
use std::hash::Hash;
use std::marker::PhantomData;

/// 비트 대신 4비트 카운터를 쓰는 블룸 필터. 삭제를 지원한다.
///
/// 카운터 두 개를 바이트 하나에 담는다. 15 에서 포화하며,
/// 포화된 카운터는 다시 줄이지 않는다(거짓 음성 방지).
/// - `insert`, `remove`, `contains`: O(k)
/// - 공간: 4m 비트
#[derive(Clone, Debug)]
pub struct CountingBloom<T: ?Sized> {
    nibbles: Vec<u8>,
    m: u64,
    k: u32,
    seed: u64,
    _t: PhantomData<fn(&T)>,
}

const MAX: u8 = 15;

impl<T: Hash + ?Sized> CountingBloom<T> {
    /// 카운터 m 개, 해시 k 개.
    pub fn new(m: usize, k: u32, seed: u64) -> Self {
        assert!(m > 0 && k > 0);
        CountingBloom {
            nibbles: vec![0; m.div_ceil(2)],
            m: m as u64,
            k,
            seed,
            _t: PhantomData,
        }
    }

    fn get(&self, i: u64) -> u8 {
        let b = self.nibbles[(i / 2) as usize];
        if i % 2 == 0 {
            b & 0x0f
        } else {
            b >> 4
        }
    }

    fn set(&mut self, i: u64, v: u8) {
        let b = &mut self.nibbles[(i / 2) as usize];
        if i % 2 == 0 {
            *b = (*b & 0xf0) | v;
        } else {
            *b = (*b & 0x0f) | (v << 4);
        }
    }

    /// 서로 다른 위치만 돌려준다(같은 칸을 두 번 세지 않도록).
    fn positions(&self, item: &T) -> Vec<u64> {
        let (h1, h2) = double_hash(item, self.seed);
        let mut v: Vec<u64> = (0..self.k as u64)
            .map(|i| h1.wrapping_add(i.wrapping_mul(h2)) % self.m)
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// 넣는다. O(k).
    pub fn insert(&mut self, item: &T) {
        for p in self.positions(item) {
            let c = self.get(p);
            if c < MAX {
                self.set(p, c + 1);
            }
        }
    }

    /// 넣은 적 있는 원소를 뺀다. 넣은 적 없는 원소를 빼면
    /// 다른 원소에 거짓 음성이 생길 수 있으므로, 아마 있음을
    /// 먼저 확인하고 아니면 false 를 돌려준다. O(k).
    pub fn remove(&mut self, item: &T) -> bool {
        let pos = self.positions(item);
        if pos.iter().any(|&p| self.get(p) == 0) {
            return false;
        }
        for p in pos {
            let c = self.get(p);
            if c < MAX {
                self.set(p, c - 1);
            }
        }
        true
    }

    /// 아마 있으면 true. O(k).
    pub fn contains(&self, item: &T) -> bool {
        self.positions(item).iter().all(|&p| self.get(p) > 0)
    }

    /// 원소의 최대 중복 횟수 추정(최솟값 카운터). O(k).
    pub fn estimate_count(&self, item: &T) -> u8 {
        self.positions(item)
            .iter()
            .map(|&p| self.get(p))
            .min()
            .unwrap_or(0)
    }
}
