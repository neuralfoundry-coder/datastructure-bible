//! 70장: 해시 기반 서명의 자료구조와 작은 상태 벡터 시뮬레이터.
//!
//! - [`sha256`]: 표준 라이브러리만으로 만든 SHA-256.
//! - [`lamport`]: 램포트 일회용 서명(OTS).
//! - [`wots`]: 빈터니츠 일회용 서명(해시 사슬).
//! - [`merkle`]: 머클 트리와 인증 경로, 다회 서명(MSS).
//! - [`statevec`]: 큐비트 상태 벡터와 그로버 탐색.

pub mod lamport;
pub mod merkle;
pub mod sha256;
pub mod statevec;
pub mod wots;

/// 32바이트 해시 값.
pub type Digest = [u8; 32];

/// 도메인 구분 태그를 앞에 붙여 해시한다.
/// 태그가 다르면 같은 입력이라도 다른 함수처럼 동작한다.
pub fn h_tagged(tag: u8, parts: &[&[u8]]) -> Digest {
    let mut s = sha256::Sha256::new();
    s.update(&[tag]);
    for p in parts {
        s.update(p);
    }
    s.finish()
}
