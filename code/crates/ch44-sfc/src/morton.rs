//! Z-순서(모턴 부호): 두 좌표의 비트를 번갈아 끼운다.

/// 32비트 x 의 비트 사이에 0 을 하나씩 끼운다(비트 펼치기).
/// 매직 상수 다섯 번으로 O(1).
pub fn spread(x: u32) -> u64 {
    let mut v = x as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    v = (v | (v << 1)) & 0x5555_5555_5555_5555;
    v
}

/// `spread` 의 역연산(짝수 자리 비트만 모은다).
pub fn compact(v: u64) -> u32 {
    let mut v = v & 0x5555_5555_5555_5555;
    v = (v | (v >> 1)) & 0x3333_3333_3333_3333;
    v = (v | (v >> 2)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v >> 4)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v >> 8)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v >> 16)) & 0x0000_0000_FFFF_FFFF;
    v as u32
}

/// (x, y) -> 모턴 부호. x 가 짝수 자리, y 가 홀수 자리. O(1).
pub fn encode(x: u32, y: u32) -> u64 {
    spread(x) | (spread(y) << 1)
}

/// 모턴 부호 -> (x, y). O(1).
pub fn decode(z: u64) -> (u32, u32) {
    (compact(z), compact(z >> 1))
}

/// 비트를 하나씩 끼우는 느린 기준 구현(테스트용). O(32).
pub fn encode_naive(x: u32, y: u32) -> u64 {
    let mut z = 0u64;
    for i in 0..32 {
        z |= (((x >> i) & 1) as u64) << (2 * i);
        z |= (((y >> i) & 1) as u64) << (2 * i + 1);
    }
    z
}
