//! 11장: 해시 함수. 고전 정수 해시, 유니버설 해싱, FNV-1a,
//! SipHash-2-4를 표준 라이브러리 없이 구현한다.
pub mod fnv;
pub mod int_hash;
pub mod siphash;
pub mod universal;

pub use fnv::{Fnv1a, FnvBuild};
pub use siphash::SipHash24;
pub use universal::CarterWegman;

/// 테스트용 결정적 의사난수(xorshift64*).
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 값. O(1).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}
