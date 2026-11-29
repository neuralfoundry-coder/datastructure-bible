//! 분할형 블룸 필터와 블록형 블룸 필터.

use crate::hash::{double_hash, mix64};
use std::hash::Hash;
use std::marker::PhantomData;

/// 비트 배열을 k 조각으로 나누고, i 번째 해시는 i 번째 조각에만
/// 비트를 켠다. 한 원소의 k 비트가 서로 겹치지 않는다.
/// - `insert`, `contains`: O(k)
#[derive(Clone, Debug)]
pub struct PartitionedBloom<T: ?Sized> {
    bits: Vec<u64>,
    part: u64,
    k: u32,
    seed: u64,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> PartitionedBloom<T> {
    /// 조각 하나의 비트 수 `part`, 조각 수 k. 전체 m = k·part.
    pub fn new(part: usize, k: u32, seed: u64) -> Self {
        assert!(part > 0 && k > 0);
        let m = part * k as usize;
        PartitionedBloom {
            bits: vec![0; m.div_ceil(64)],
            part: part as u64,
            k,
            seed,
            _t: PhantomData,
        }
    }

    fn positions(&self, item: &T) -> impl Iterator<Item = u64> {
        let (h1, h2) = double_hash(item, self.seed);
        let part = self.part;
        (0..self.k as u64).map(move |i| {
            let off = h1.wrapping_add(i.wrapping_mul(h2)) % part;
            i * part + off
        })
    }

    /// 넣는다. O(k).
    pub fn insert(&mut self, item: &T) {
        let pos: Vec<u64> = self.positions(item).collect();
        for p in pos {
            self.bits[(p / 64) as usize] |= 1 << (p % 64);
        }
    }

    /// 아마 있으면 true. O(k).
    pub fn contains(&self, item: &T) -> bool {
        self.positions(item)
            .all(|p| self.bits[(p / 64) as usize] >> (p % 64) & 1 == 1)
    }
}

/// 512비트(캐시 라인 하나) 블록을 해시로 고른 뒤, 그 안에서만
/// k 비트를 켜는 블록형 블룸 필터. 조회 한 번에 캐시 미스가
/// 최대 한 번이다.
/// - `insert`, `contains`: O(k), 메모리 접근 1 블록
#[derive(Clone, Debug)]
pub struct BlockedBloom<T: ?Sized> {
    blocks: Vec<[u64; 8]>,
    k: u32,
    seed: u64,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> BlockedBloom<T> {
    /// 블록 수와 해시 개수.
    pub fn new(blocks: usize, k: u32, seed: u64) -> Self {
        assert!(blocks > 0 && k > 0);
        BlockedBloom {
            blocks: vec![[0; 8]; blocks],
            k,
            seed,
            _t: PhantomData,
        }
    }

    fn locate(&self, item: &T) -> (usize, u64) {
        let (h1, h2) = double_hash(item, self.seed);
        let b = ((h1 as u128 * self.blocks.len() as u128) >> 64) as usize;
        (b, h2)
    }

    /// 블록 안 비트 위치 k 개(0..512).
    fn bits_in_block(k: u32, mut h: u64) -> impl Iterator<Item = u64> {
        (0..k).map(move |_| {
            h = mix64(h);
            h & 511
        })
    }

    /// 넣는다. O(k).
    pub fn insert(&mut self, item: &T) {
        let (b, h) = self.locate(item);
        for p in Self::bits_in_block(self.k, h) {
            self.blocks[b][(p / 64) as usize] |= 1 << (p % 64);
        }
    }

    /// 아마 있으면 true. O(k).
    pub fn contains(&self, item: &T) -> bool {
        let (b, h) = self.locate(item);
        let blk = &self.blocks[b];
        Self::bits_in_block(self.k, h)
            .all(|p| blk[(p / 64) as usize] >> (p % 64) & 1 == 1)
    }
}
