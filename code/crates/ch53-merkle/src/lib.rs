//! 53장: 인증 자료구조.
//!
//! - [`sha256`]: 표준 라이브러리만으로 구현한 SHA-256
//! - [`chain`]: 해시 체인(변조 탐지 로그)
//! - [`merkle`]: RFC 6962 방식 머클 트리와 포함 증명

pub mod chain;
pub mod merkle;
pub mod sha256;

/// 32바이트 해시값.
pub type Hash = [u8; 32];

/// 해시를 16진 문자열로 바꾼다.
pub fn hex(h: &Hash) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// 테스트용 xorshift 난수.
#[derive(Clone, Debug)]
pub struct XorShiftLite(pub u64);

impl XorShiftLite {
    /// 다음 값.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}
