//! SwissTable 스타일 해시 집합(u64 키). 제어 바이트 8개를 u64
//! 하나로 읽어 "h2와 같은 칸"을 비트 연산 몇 번으로 모두 찾는다.
//!
//! 제어 바이트: EMPTY=0x80, DELETED=0xFE, 가득 참=0x00..0x7F(h2).
use crate::mix64;

const EMPTY: u8 = 0x80;
const DELETED: u8 = 0xFE;
const GROUP: usize = 8;
const LO: u64 = 0x0101_0101_0101_0101;
const HI: u64 = 0x8080_8080_8080_8080;

/// 그룹 안에서 바이트가 `b`인 칸의 비트마스크(각 바이트 최상위
/// 비트). 거짓 양성이 날 수 있으나 호출자가 키를 다시 비교한다.
#[inline]
pub fn match_byte(group: u64, b: u8) -> u64 {
    let x = group ^ (LO * b as u64);
    x.wrapping_sub(LO) & !x & HI
}

/// EMPTY(0x80)인 칸: 최상위 비트가 1이고 그다음 비트도 1이 아님.
#[inline]
pub fn match_empty(group: u64) -> u64 {
    group & !(group << 1) & HI
}

/// EMPTY 또는 DELETED인 칸(최상위 비트가 1).
#[inline]
pub fn match_empty_or_deleted(group: u64) -> u64 {
    group & HI
}

/// 열린 주소법 + 그룹 단위 이차 탐사 해시 집합.
#[derive(Debug, Clone)]
pub struct SwissSet {
    ctrl: Vec<u8>, // 길이 cap + GROUP(앞 GROUP칸을 뒤에 복제)
    keys: Vec<u64>,
    cap: usize, // 2의 거듭제곱, GROUP 이상
    len: usize,
    tombs: usize,
}

impl Default for SwissSet {
    fn default() -> Self {
        Self::with_capacity(0)
    }
}

impl SwissSet {
    pub fn with_capacity(n: usize) -> Self {
        let cap = (n * 8 / 7 + 1).next_power_of_two().max(GROUP);
        SwissSet {
            ctrl: vec![EMPTY; cap + GROUP],
            keys: vec![0; cap],
            cap,
            len: 0,
            tombs: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn split(k: u64) -> (usize, u8) {
        let h = mix64(k);
        ((h >> 7) as usize, (h & 0x7F) as u8)
    }

    fn group(&self, pos: usize) -> u64 {
        let b: [u8; 8] = self.ctrl[pos..pos + GROUP].try_into().unwrap();
        u64::from_le_bytes(b)
    }

    fn set_ctrl(&mut self, i: usize, c: u8) {
        self.ctrl[i] = c;
        // 앞 GROUP칸은 끝에 복제해 둔다(그룹 읽기가 경계를 넘도록).
        if i < GROUP {
            self.ctrl[self.cap + i] = c;
        }
    }

    /// 키가 있는 칸 번호. 기대 O(1): 그룹 하나에 비교 몇 번.
    fn find(&self, k: u64) -> Option<usize> {
        let (h1, h2) = Self::split(k);
        let mask = self.cap - 1;
        let (mut pos, mut stride) = (h1 & mask, 0);
        loop {
            let g = self.group(pos);
            let mut m = match_byte(g, h2);
            while m != 0 {
                let i = (pos + m.trailing_zeros() as usize / 8) & mask;
                if self.ctrl[i] == h2 && self.keys[i] == k {
                    return Some(i);
                }
                m &= m - 1;
            }
            if match_empty(g) != 0 {
                return None;
            }
            stride += GROUP;
            pos = (pos + stride) & mask;
        }
    }

    pub fn contains(&self, k: u64) -> bool {
        self.find(k).is_some()
    }

    /// 새로 넣었으면 `true`. 분할 상환 기대 O(1).
    pub fn insert(&mut self, k: u64) -> bool {
        if self.find(k).is_some() {
            return false;
        }
        if (self.len + self.tombs + 1) * 8 > self.cap * 7 {
            self.resize();
        }
        let (h1, h2) = Self::split(k);
        let mask = self.cap - 1;
        let (mut pos, mut stride) = (h1 & mask, 0);
        loop {
            let m = match_empty_or_deleted(self.group(pos));
            if m != 0 {
                let i = (pos + m.trailing_zeros() as usize / 8) & mask;
                if self.ctrl[i] == DELETED {
                    self.tombs -= 1;
                }
                self.set_ctrl(i, h2);
                self.keys[i] = k;
                self.len += 1;
                return true;
            }
            stride += GROUP;
            pos = (pos + stride) & mask;
        }
    }

    /// 지웠으면 `true`. 묘비(DELETED)를 남긴다.
    pub fn remove(&mut self, k: u64) -> bool {
        match self.find(k) {
            Some(i) => {
                self.set_ctrl(i, DELETED);
                self.len -= 1;
                self.tombs += 1;
                true
            }
            None => false,
        }
    }

    fn resize(&mut self) {
        let old: Vec<u64> = (0..self.cap)
            .filter(|&i| self.ctrl[i] & 0x80 == 0)
            .map(|i| self.keys[i])
            .collect();
        *self = Self::with_capacity((old.len() + 1) * 2);
        for k in old {
            self.insert(k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashSet;

    #[test]
    fn match_byte_finds_all_equal_bytes() {
        let g = u64::from_le_bytes([5, 9, 5, 0x80, 0xFE, 5, 1, 2]);
        let m = match_byte(g, 5);
        let idx: Vec<u32> = (0..8)
            .filter(|i| m >> (i * 8 + 7) & 1 == 1)
            .map(|i| i as u32)
            .collect();
        // 거짓 양성은 "맞는 바이트 바로 위"에서만 생길 수 있다.
        assert!(idx.contains(&0) && idx.contains(&2) && idx.contains(&5));
        assert_eq!(match_empty(g), 0x80 << 24);
        assert_eq!(match_empty_or_deleted(g), 0x80 << 24 | 0x80 << 32);
    }

    #[test]
    fn match_byte_against_naive() {
        let mut r = Rng::new(4);
        for _ in 0..10_000 {
            let g = r.next_u64();
            let b = (r.below(128)) as u8;
            let m = match_byte(g, b);
            let bytes = g.to_le_bytes();
            for (i, &x) in bytes.iter().enumerate() {
                if x == b {
                    assert!(m >> (i * 8 + 7) & 1 == 1);
                }
            }
        }
    }

    #[test]
    fn random_ops_against_hashset() {
        let mut r = Rng::new(8);
        let mut a = SwissSet::default();
        let mut b = HashSet::new();
        for _ in 0..200_000 {
            let k = r.below(5000);
            match r.below(3) {
                0 | 1 => assert_eq!(a.insert(k), b.insert(k)),
                _ => assert_eq!(a.remove(k), b.remove(&k)),
            }
            assert_eq!(a.len(), b.len());
        }
        for k in 0..5000 {
            assert_eq!(a.contains(k), b.contains(&k));
        }
    }

    #[test]
    fn edge_keys() {
        let mut s = SwissSet::with_capacity(1);
        for k in [0, u64::MAX, 1 << 63] {
            assert!(s.insert(k));
            assert!(!s.insert(k));
        }
        assert_eq!(s.len(), 3);
        assert!(s.remove(0) && !s.contains(0) && s.contains(u64::MAX));
    }
}
