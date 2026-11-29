//! 65장: 벡터 시계, 버전 벡터와 형제 값, 머클 트리 안티 엔트로피.

pub mod merkle;
pub mod store;
pub mod vclock;

pub use merkle::MerkleRange;
pub use store::{Dot, VersionedStore};
pub use vclock::{Order, VClock};
