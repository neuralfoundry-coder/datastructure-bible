//! 80장: 무결성과 프라이버시를 지키는 구조.
//! - `sha256`: 해시와 HMAC(교육용)
//! - `merkle`: 추가 전용 로그와 포함 증명
//! - `oram`: Path ORAM 시뮬레이션
//! - `sse`: 검색 가능 암호화 색인
//! - `shred`: 암호 파기로 삭제 보장

pub mod merkle;
pub mod oram;
pub mod sha256;
pub mod shred;
pub mod sse;

#[cfg(test)]
mod tests;
