//! 66장: 분산 데이터베이스의 자료구조 축소 모형.
//! - `tablet`: 빅테이블식 행 범위 태블릿과 다중 버전 셀
//! - `cell`: 카산드라식 LWW 셀과 톰스톤
//! - `quorum`: 다이나모식 N/R/W 정족수와 힌트 전달
//! - `truetime`: 스패너식 TrueTime 구간과 커밋 대기

pub mod cell;
pub mod quorum;
pub mod tablet;
pub mod truetime;
