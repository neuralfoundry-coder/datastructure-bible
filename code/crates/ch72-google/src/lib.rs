//! 72장: 구글 시스템의 핵심 자료구조를 작게 다시 만든다.
//!
//! - [`lsm`]: 빅테이블식 멤테이블 + SSTable + 블룸 필터 + 압축.
//! - [`truetime`]: 시간 구간 API와 커밋 대기(commit wait).
//! - [`postings`]: 차분 + 가변 길이 정수로 압축한 게시 목록.
//! - [`s2cell`]: 힐베르트 곡선 셀 번호(S2 셀 ID의 축소판).

pub mod lsm;
pub mod postings;
pub mod s2cell;
pub mod truetime;
