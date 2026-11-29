//! 71장: AI 시스템의 자료구조.
//!
//! - [`tensor`]: 모양·보폭(stride)·오프셋으로 표현한 텐서 뷰.
//! - [`paged`]: 페이지드 KV 캐시(블록 할당기 + 블록 테이블 + CoW).
//! - [`radix`]: 토큰 접두사를 공유하는 래딕스 트리 캐시(LRU 축출).
//! - [`quant`]: 임베딩 int8 양자화와 정확·근사 top-k.

pub mod paged;
pub mod quant;
pub mod radix;
pub mod tensor;
