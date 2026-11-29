//! 43장: R-트리 계열. R*-트리와 STR 일괄 적재.

pub mod bulk;
pub mod rect;
pub mod split;
pub mod tree;

pub use bulk::bulk_load;
pub use rect::Rect;
pub use tree::RTree;

#[cfg(test)]
mod tests;
