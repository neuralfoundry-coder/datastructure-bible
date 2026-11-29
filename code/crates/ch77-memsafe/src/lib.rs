//! 77장: 메모리 안전과 자료구조.
//! - arena: 세대 번호로 낡은 핸들을 거부하는 아레나(해제 후 사용 방지)
//! - fixedvec: unsafe 내부를 안전한 API로 감싼 고정 용량 벡터
//! - wire: 길이 필드를 믿지 않는 파서(버퍼 넘침·과다 할당 방지)
//! - cycle: Rust가 막지 못하는 것, 참조 순환 누수
pub mod arena;
pub mod cycle;
pub mod fixedvec;
pub mod wire;
