//! 22장: 스킵 리스트(skip list).
//!
//! - `skiplist`: 아레나(Vec) 기반 스킵 리스트. 순위(rank) 질의를
//!   위해 Redis 정렬 집합처럼 링크마다 폭(span)을 저장한다.
//! - `zset`: 점수와 멤버를 함께 다루는 작은 정렬 집합.
//! - `rng`: 레벨 선택용 xorshift 생성기.

pub mod rng;
pub mod skiplist;
pub mod zset;

pub use skiplist::SkipList;
pub use zset::SortedSet;
