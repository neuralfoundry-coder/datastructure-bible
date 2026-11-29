//! 일관 해싱 맛보기: 해시 링과 점프 해시.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// 고정 시드 64비트 해시(노드 배치가 실행마다 같아야 한다).
fn h64<T: Hash + ?Sized>(x: &T) -> u64 {
    let mut s = DefaultHasher::new();
    x.hash(&mut s);
    s.finish()
}

/// 가상 노드를 쓰는 해시 링(Karger 외, 1997).
///
/// 조회 O(log(nv)), 노드 추가·삭제 O(nv log(nv))
/// (n = 노드 수, v = 노드당 가상 노드 수).
pub struct Ring {
    /// (링 위 위치, 노드 번호), 위치순 정렬.
    points: Vec<(u64, u32)>,
    vnodes: u32,
}

impl Ring {
    /// 노드당 가상 노드 수를 정해 빈 링을 만든다.
    pub fn new(vnodes: u32) -> Self {
        Ring {
            points: Vec::new(),
            vnodes: vnodes.max(1),
        }
    }

    /// 노드를 링에 올린다.
    pub fn add(&mut self, node: u32) {
        for v in 0..self.vnodes {
            self.points.push((h64(&(node, v)), node));
        }
        self.points.sort_unstable();
    }

    /// 노드를 링에서 내린다.
    pub fn remove(&mut self, node: u32) {
        self.points.retain(|&(_, n)| n != node);
    }

    /// 키의 위치에서 시계 방향으로 처음 만나는 노드.
    pub fn node_for<K: Hash + ?Sized>(&self, key: &K) -> Option<u32> {
        if self.points.is_empty() {
            return None;
        }
        let h = h64(key);
        let i = self.points.partition_point(|&(p, _)| p < h);
        Some(self.points[i % self.points.len()].1)
    }
}

/// 점프 일관 해시(Lamping & Veach, 2014). 키를 0..n 버킷에
/// 배정한다. 메모리 O(1), 시간 기대 O(log n).
pub fn jump_hash(mut key: u64, n: u32) -> u32 {
    assert!(n > 0, "버킷이 하나 이상 있어야 한다");
    let (mut b, mut j): (i64, i64) = (-1, 0);
    while j < n as i64 {
        b = j;
        key = key.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(1);
        let r = ((key >> 33) + 1) as f64;
        j = ((b + 1) as f64 * ((1u64 << 31) as f64 / r)) as i64;
    }
    b as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// 나이브 구현: 모든 점을 훑어 시계 방향 최소 거리.
    fn naive(r: &Ring, key: u64) -> u32 {
        let h = h64(&key);
        r.points
            .iter()
            .min_by_key(|&&(p, _)| p.wrapping_sub(h))
            .unwrap()
            .1
    }

    #[test]
    fn ring_matches_naive() {
        let mut ring = Ring::new(50);
        for n in 0..10 {
            ring.add(n);
        }
        let mut r = Rng(17);
        for _ in 0..2000 {
            let k = r.next();
            assert_eq!(ring.node_for(&k), Some(naive(&ring, k)));
        }
    }

    #[test]
    fn ring_moves_few_keys() {
        let mut ring = Ring::new(100);
        for n in 0..10 {
            ring.add(n);
        }
        let keys: Vec<u64> = (0..10_000).collect();
        let before: Vec<_> =
            keys.iter().map(|k| ring.node_for(k)).collect();
        ring.add(10);
        let mut moved = 0;
        for (k, b) in keys.iter().zip(&before) {
            let a = ring.node_for(k);
            if a != *b {
                // 움직인 키는 반드시 새 노드로 간다.
                assert_eq!(a, Some(10));
                moved += 1;
            }
        }
        // 기대값은 1/11 ≈ 909개. 넉넉한 범위로 검사한다.
        assert!(moved > 400 && moved < 1600, "moved = {moved}");
        assert_eq!(Ring::new(3).node_for(&1u8), None);
    }

    #[test]
    fn jump_is_monotone_and_balanced() {
        let mut r = Rng(23);
        let mut hist = [0u32; 10];
        for _ in 0..20_000 {
            let k = r.next();
            let a = jump_hash(k, 10);
            let b = jump_hash(k, 11);
            assert!(a < 10 && (b == a || b == 10));
            hist[a as usize] += 1;
        }
        assert!(hist.iter().all(|&c| c > 1700 && c < 2300));
        assert_eq!(jump_hash(12345, 1), 0);
    }
}
