//! XOR 필터(Graf, Lemire 2020). 정적 집합 전용.

use crate::hash::{hash_with_seed, mix64};
use std::hash::Hash;

/// 8비트 지문 XOR 필터. 원소당 약 9.84 비트, 거짓 양성률 약 1/256.
///
/// - 구축: 기대 O(n), 조회: O(1)(메모리 접근 3번)
/// - 만든 뒤에는 원소를 더하거나 뺄 수 없다.
#[derive(Clone, Debug)]
pub struct Xor8 {
    seed: u64,
    seg: usize,
    fps: Vec<u8>,
}

fn fingerprint(h: u64) -> u8 {
    (h ^ (h >> 32)) as u8
}

impl Xor8 {
    fn slots(h: u64, seg: usize) -> [usize; 3] {
        let r = |x: u64| ((x as u32 as u64 * seg as u64) >> 32) as usize;
        [
            r(h),
            seg + r(h.rotate_left(21)),
            2 * seg + r(h.rotate_left(42)),
        ]
    }

    /// 서로 다른 키 해시들로 필터를 만든다. 중복은 미리 없앤다.
    pub fn build<T: Hash>(items: &[T]) -> Xor8 {
        let mut seed = 0x1234_5678u64;
        loop {
            let mut keys: Vec<u64> =
                items.iter().map(|x| hash_with_seed(x, seed)).collect();
            keys.sort_unstable();
            keys.dedup();
            if let Some(f) = Self::try_build(&keys, seed) {
                return f;
            }
            seed = mix64(seed);
        }
    }

    fn try_build(keys: &[u64], seed: u64) -> Option<Xor8> {
        let cap = 32 + (1.23 * keys.len() as f64).ceil() as usize;
        let seg = cap.div_ceil(3);
        let size = 3 * seg;
        // 칸마다 걸친 키 수와 키들의 XOR.
        let mut count = vec![0u32; size];
        let mut xmask = vec![0u64; size];
        for &k in keys {
            for s in Self::slots(k, seg) {
                count[s] += 1;
                xmask[s] ^= k;
            }
        }
        // 벗겨내기(peeling): 키가 하나만 걸친 칸부터 떼어 낸다.
        let mut queue: Vec<usize> =
            (0..size).filter(|&i| count[i] == 1).collect();
        let mut stack: Vec<(u64, usize)> = Vec::with_capacity(keys.len());
        while let Some(i) = queue.pop() {
            if count[i] != 1 {
                continue;
            }
            let k = xmask[i];
            stack.push((k, i));
            for s in Self::slots(k, seg) {
                count[s] -= 1;
                xmask[s] ^= k;
                if count[s] == 1 {
                    queue.push(s);
                }
            }
        }
        if stack.len() != keys.len() {
            return None; // 2-코어가 남았다: 시드를 바꿔 다시.
        }
        // 역순으로 지문을 채운다.
        let mut fps = vec![0u8; size];
        while let Some((k, i)) = stack.pop() {
            let [a, b, c] = Self::slots(k, seg);
            let v = fingerprint(k) ^ fps[a] ^ fps[b] ^ fps[c];
            fps[i] = v ^ fps[i]; // fps[i] 자신은 지금 0 이다
        }
        Some(Xor8 { seed, seg, fps })
    }

    /// 아마 있으면 true. O(1).
    pub fn contains<T: Hash + ?Sized>(&self, item: &T) -> bool {
        let h = hash_with_seed(item, self.seed);
        let [a, b, c] = Self::slots(h, self.seg);
        fingerprint(h) == self.fps[a] ^ self.fps[b] ^ self.fps[c]
    }

    /// 사용 바이트 수.
    pub fn size_in_bytes(&self) -> usize {
        self.fps.len()
    }
}
