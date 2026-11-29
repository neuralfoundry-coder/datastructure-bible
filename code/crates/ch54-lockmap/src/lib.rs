//! 54장: 락 기반 동시성 컬렉션.
//!
//! - [`ticket`]: 직접 만든 티켓 락(공정한 스핀 뮤텍스)
//! - [`striped`]: 락 분할(lock striping) 해시 맵

pub mod striped;
pub mod ticket;
