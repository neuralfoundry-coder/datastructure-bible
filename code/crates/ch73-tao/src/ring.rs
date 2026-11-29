//! 다이나모식 일관 해싱 링.
//!
//! 물리 노드마다 가상 노드(토큰) `v`개를 링에 뿌린다. 키는
//! 해시값 이상인 첫 토큰부터 시계 방향으로 걸으며 서로 다른
//! 물리 노드 `n`개를 모아 선호 목록(preference list)을 만든다.
use std::collections::BTreeMap;

/// 64비트 FNV-1a 뒤에 섞기(splitmix 마무리)를 더한 해시.
pub fn hash64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

/// 일관 해싱 링. 토큰 → 물리 노드 번호.
#[derive(Debug, Default, Clone)]
pub struct Ring {
    tokens: BTreeMap<u64, u32>,
    vnodes: u32,
}

impl Ring {
    /// 물리 노드마다 가상 노드 `vnodes`개를 쓰는 빈 링.
    pub fn new(vnodes: u32) -> Self {
        Ring {
            tokens: BTreeMap::new(),
            vnodes: vnodes.max(1),
        }
    }

    fn token(node: u32, i: u32) -> u64 {
        let mut b = [0u8; 8];
        b[..4].copy_from_slice(&node.to_le_bytes());
        b[4..].copy_from_slice(&i.to_le_bytes());
        hash64(&b)
    }

    /// 노드를 넣는다. O(v log T), T는 전체 토큰 수.
    pub fn add_node(&mut self, node: u32) {
        for i in 0..self.vnodes {
            self.tokens.insert(Self::token(node, i), node);
        }
    }

    /// 노드를 뺀다. O(v log T).
    pub fn remove_node(&mut self, node: u32) {
        for i in 0..self.vnodes {
            let t = Self::token(node, i);
            if self.tokens.get(&t) == Some(&node) {
                self.tokens.remove(&t);
            }
        }
    }

    /// 키를 맡는 첫 노드(코디네이터). O(log T).
    pub fn owner(&self, key: &[u8]) -> Option<u32> {
        self.preference(key, 1).first().copied()
    }

    /// 서로 다른 물리 노드 `n`개의 선호 목록.
    /// 최악 O(T), 보통 O(log T + n·v).
    pub fn preference(&self, key: &[u8], n: usize) -> Vec<u32> {
        let h = hash64(key);
        let mut out: Vec<u32> = Vec::with_capacity(n);
        let walk = self.tokens.range(h..).chain(self.tokens.range(..h));
        for (_, &node) in walk {
            if out.len() == n {
                break;
            }
            if !out.contains(&node) {
                out.push(node);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_ring() {
        let r = Ring::new(8);
        assert_eq!(r.owner(b"x"), None);
    }

    /// 링 순회를 정렬된 Vec 선형 탐색과 비교한다.
    #[test]
    fn preference_vs_naive() {
        let mut ring = Ring::new(16);
        for n in 0..6 {
            ring.add_node(n);
        }
        let mut toks: Vec<(u64, u32)> = Vec::new();
        for n in 0..6u32 {
            for i in 0..16 {
                toks.push((Ring::token(n, i), n));
            }
        }
        toks.sort();
        let mut rng = Rng::new(7);
        for _ in 0..2000 {
            let k = rng.next().to_le_bytes();
            let h = hash64(&k);
            let start = toks.iter().position(|t| t.0 >= h).unwrap_or(0);
            let mut want = Vec::new();
            for j in 0..toks.len() {
                let nd = toks[(start + j) % toks.len()].1;
                if !want.contains(&nd) && want.len() < 3 {
                    want.push(nd);
                }
            }
            assert_eq!(ring.preference(&k, 3), want);
        }
    }

    /// 노드 하나를 더하면 대략 1/(N+1)의 키만 옮겨 간다.
    #[test]
    fn minimal_movement() {
        let mut ring = Ring::new(128);
        for n in 0..9 {
            ring.add_node(n);
        }
        let keys: Vec<[u8; 8]> =
            (0..20_000u64).map(|i| i.to_le_bytes()).collect();
        let before: Vec<_> = keys.iter().map(|k| ring.owner(k)).collect();
        ring.add_node(9);
        let mut moved = 0;
        for (k, b) in keys.iter().zip(&before) {
            let a = ring.owner(k);
            if a != *b {
                assert_eq!(a, Some(9), "옮긴 키는 새 노드로만 간다");
                moved += 1;
            }
        }
        let frac = moved as f64 / keys.len() as f64;
        assert!(frac > 0.05 && frac < 0.16, "frac = {frac}");
        ring.remove_node(9);
        let after: Vec<_> = keys.iter().map(|k| ring.owner(k)).collect();
        assert_eq!(before, after);
    }
}
