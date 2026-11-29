//! 모턴 부호(Morton code, Z-순서 곡선).
//!
//! 좌표의 비트를 번갈아 끼워 넣으면(interleave) 한 정수가 된다.
//! 이 정수로 정렬하면 쿼드트리의 깊이 우선 순서와 같아진다.

/// 32비트 x 의 비트 사이에 0 을 하나씩 끼운다. $O(1)$ 비트 연산.
fn part1by1(x: u32) -> u64 {
    let mut x = x as u64;
    x = (x | (x << 16)) & 0x0000_ffff_0000_ffff;
    x = (x | (x << 8)) & 0x00ff_00ff_00ff_00ff;
    x = (x | (x << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    x = (x | (x << 2)) & 0x3333_3333_3333_3333;
    x = (x | (x << 1)) & 0x5555_5555_5555_5555;
    x
}

fn compact1by1(x: u64) -> u32 {
    let mut x = x & 0x5555_5555_5555_5555;
    x = (x | (x >> 1)) & 0x3333_3333_3333_3333;
    x = (x | (x >> 2)) & 0x0f0f_0f0f_0f0f_0f0f;
    x = (x | (x >> 4)) & 0x00ff_00ff_00ff_00ff;
    x = (x | (x >> 8)) & 0x0000_ffff_0000_ffff;
    x = (x | (x >> 16)) & 0x0000_0000_ffff_ffff;
    x as u32
}

/// 21비트 x 의 비트 사이에 0 을 둘씩 끼운다(3차원용).
fn part1by2(x: u32) -> u64 {
    let mut x = (x as u64) & 0x1f_ffff;
    x = (x | (x << 32)) & 0x001f_0000_0000_ffff;
    x = (x | (x << 16)) & 0x001f_0000_ff00_00ff;
    x = (x | (x << 8)) & 0x100f_00f0_0f00_f00f;
    x = (x | (x << 4)) & 0x10c3_0c30_c30c_30c3;
    x = (x | (x << 2)) & 0x1249_2492_4924_9249;
    x
}

fn compact1by2(x: u64) -> u32 {
    let mut x = x & 0x1249_2492_4924_9249;
    x = (x | (x >> 2)) & 0x10c3_0c30_c30c_30c3;
    x = (x | (x >> 4)) & 0x100f_00f0_0f00_f00f;
    x = (x | (x >> 8)) & 0x001f_0000_ff00_00ff;
    x = (x | (x >> 16)) & 0x001f_0000_0000_ffff;
    x = (x | (x >> 32)) & 0x1f_ffff;
    x as u32
}

/// 2차원 모턴 부호: x 비트가 짝수 자리, y 비트가 홀수 자리.
pub fn encode2(x: u32, y: u32) -> u64 {
    part1by1(x) | (part1by1(y) << 1)
}

/// `encode2` 의 역.
pub fn decode2(m: u64) -> (u32, u32) {
    (compact1by1(m), compact1by1(m >> 1))
}

/// 3차원 모턴 부호. 각 좌표는 21비트(0..2^21)까지.
pub fn encode3(x: u32, y: u32, z: u32) -> u64 {
    part1by2(x) | (part1by2(y) << 1) | (part1by2(z) << 2)
}

/// `encode3` 의 역.
pub fn decode3(m: u64) -> (u32, u32, u32) {
    (compact1by2(m), compact1by2(m >> 1), compact1by2(m >> 2))
}

/// 모턴 부호의 쿼드트리 경로: 깊이 `level` 에서의 사분면(0..4).
/// 위쪽 비트부터 두 비트씩이 루트에서 내려가는 경로다.
pub fn quadrant(m: u64, level: u32, depth: u32) -> u8 {
    ((m >> (2 * (depth - 1 - level))) & 3) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn naive2(x: u32, y: u32) -> u64 {
        let mut m = 0u64;
        for i in 0..32 {
            m |= (((x >> i) & 1) as u64) << (2 * i);
            m |= (((y >> i) & 1) as u64) << (2 * i + 1);
        }
        m
    }

    fn naive3(x: u32, y: u32, z: u32) -> u64 {
        let mut m = 0u64;
        for i in 0..21 {
            m |= (((x >> i) & 1) as u64) << (3 * i);
            m |= (((y >> i) & 1) as u64) << (3 * i + 1);
            m |= (((z >> i) & 1) as u64) << (3 * i + 2);
        }
        m
    }

    #[test]
    fn small_table() {
        // 2x2 격자: (0,0)=0, (1,0)=1, (0,1)=2, (1,1)=3 → Z 모양.
        assert_eq!(encode2(0, 0), 0);
        assert_eq!(encode2(1, 0), 1);
        assert_eq!(encode2(0, 1), 2);
        assert_eq!(encode2(1, 1), 3);
        assert_eq!(encode2(2, 0), 4);
        assert_eq!(encode2(u32::MAX, u32::MAX), u64::MAX);
    }

    #[test]
    fn random_against_naive() {
        let mut r = Rng(31);
        for _ in 0..10_000 {
            let (x, y) = (r.next() as u32, r.next() as u32);
            assert_eq!(encode2(x, y), naive2(x, y));
            assert_eq!(decode2(encode2(x, y)), (x, y));
            let m = 1 << 21;
            let (a, b, c) =
                (r.below(m) as u32, r.below(m) as u32, r.below(m) as u32);
            assert_eq!(encode3(a, b, c), naive3(a, b, c));
            assert_eq!(decode3(encode3(a, b, c)), (a, b, c));
        }
    }

    #[test]
    fn quadrant_path() {
        // 8x8 격자(깊이 3)에서 (5, 2) = x 101, y 010.
        let m = encode2(5, 2);
        let path: Vec<_> = (0..3).map(|l| quadrant(m, l, 3)).collect();
        // 사분면 번호 = x 비트 + 2 * y 비트(위쪽 비트부터).
        assert_eq!(path, vec![1, 2, 1]);
    }
}
