//! 23장: 순서 통계 트리와 증강 트리.
//!
//! - `treap`: 크기와 사용자 요약값을 증강한 트립,
//!   순서 통계 트리(`OrderStatTree`)와 합 증강(`SumAgg`).
//! - `interval`: max_hi를 증강한 구간 트리.

pub mod interval;
pub mod treap;

pub use interval::{Interval, IntervalTree};
pub use treap::{AugTreap, Measure, OrderStatTree};
