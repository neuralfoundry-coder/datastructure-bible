//! 쿠쿠 필터(Fan, Andersen, Kaminsky, Mitzenmacher 2014).

use crate::hash::{hash_with_seed, mix64, XorShift};
use std::hash::Hash;
use std::marker::PhantomData;

/// 버킷 하나의 슬롯 수.
pub const SLOTS: usize = 4;
/// 쫓아내기 최대 횟수. 넘으면 가득 찬 것으로 본다.
pub const MAX_KICKS: usize = 500;

/// 16비트 지문을 4슬롯 버킷에 담는 쿠쿠 필터.
///
/// 지문 0 은 빈 칸 표시로 쓰므로 실제 지문은 1..=65535 이다.
/// - `contains`, `remove`: O(1) (버킷 두 개)
/// - `insert`: 기대 O(1), 최악 O(MAX_KICKS)
#[derive(Clone, Debug)]
pub struct CuckooFilter<T: ?Sized> {
    buckets: Vec<[u16; SLOTS]>,
    mask: usize,
    seed: u64,
    len: usize,
    rng: XorShift,
    _t: PhantomData<fn(&T)>,
}

/// 삽입 실패(필터가 가득 참).
#[derive(Debug, PartialEq, Eq)]
pub struct Full;

impl<T: Hash + ?Sized> CuckooFilter<T> {
    /// 최소 `capacity` 개를 담도록 버킷 수를 2의 거듭제곱으로 정한다.
    pub fn new(capacity: usize, seed: u64) -> Self {
        let nb = (capacity.div_ceil(SLOTS)).next_power_of_two().max(2);
        CuckooFilter {
            buckets: vec![[0; SLOTS]; nb],
            mask: nb - 1,
            seed,
            len: 0,
            rng: XorShift(seed | 1),
            _t: PhantomData,
        }
    }

    fn fp_and_index(&self, item: &T) -> (u16, usize) {
        let h = hash_with_seed(item, self.seed);
        let fp = ((h >> 48) as u16).max(1);
        (fp, h as usize & self.mask)
    }

    /// 부분 키 쿠쿠 해싱: i2 = i1 XOR hash(fp). 대칭이다.
    fn alt(&self, i: usize, fp: u16) -> usize {
        (i ^ mix64(fp as u64) as usize) & self.mask
    }

    fn put(&mut self, i: usize, fp: u16) -> bool {
        if let Some(s) = self.buckets[i].iter_mut().find(|s| **s == 0) {
            *s = fp;
            true
        } else {
            false
        }
    }

    /// 넣는다. 가득 차면 `Err(Full)`. 실패 시 마지막으로 쫓겨난
    /// 지문 하나를 잃을 수 있으므로, 실제 구현은 따로 보관한다.
    /// 여기서는 원래 상태로 되돌린다.
    pub fn insert(&mut self, item: &T) -> Result<(), Full> {
        let (fp, i1) = self.fp_and_index(item);
        let i2 = self.alt(i1, fp);
        if self.put(i1, fp) || self.put(i2, fp) {
            self.len += 1;
            return Ok(());
        }
        let mut i = if self.rng.next_u64() & 1 == 0 { i1 } else { i2 };
        let mut fp = fp;
        let mut trail = Vec::new();
        for _ in 0..MAX_KICKS {
            let s = (self.rng.next_u64() % SLOTS as u64) as usize;
            std::mem::swap(&mut fp, &mut self.buckets[i][s]);
            trail.push((i, s));
            i = self.alt(i, fp);
            if self.put(i, fp) {
                self.len += 1;
                return Ok(());
            }
        }
        // 되돌리기: 쫓아낸 순서의 역순으로 지문을 원위치한다.
        while let Some((bi, s)) = trail.pop() {
            std::mem::swap(&mut fp, &mut self.buckets[bi][s]);
        }
        Err(Full)
    }

    /// 아마 있으면 true. O(1).
    pub fn contains(&self, item: &T) -> bool {
        let (fp, i1) = self.fp_and_index(item);
        let i2 = self.alt(i1, fp);
        self.buckets[i1].contains(&fp) || self.buckets[i2].contains(&fp)
    }

    /// 넣은 적 있는 원소 하나를 뺀다. 넣지 않은 원소를 빼면 지문이
    /// 같은 다른 원소가 사라질 수 있다. O(1).
    pub fn remove(&mut self, item: &T) -> bool {
        let (fp, i1) = self.fp_and_index(item);
        let i2 = self.alt(i1, fp);
        for i in [i1, i2] {
            if let Some(s) = self.buckets[i].iter_mut().find(|s| **s == fp)
            {
                *s = 0;
                self.len -= 1;
                return true;
            }
        }
        false
    }

    /// 저장된 지문 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비어 있으면 true.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 적재율(저장 지문 / 전체 슬롯).
    pub fn load_factor(&self) -> f64 {
        self.len as f64 / (self.buckets.len() * SLOTS) as f64
    }
}
