//! STR(Sort-Tile-Recursive) 일괄 적재(Leutenegger 외 1997).

use crate::rect::Rect;
use crate::tree::{Node, RTree};

/// 항목 n 개를 한 번에 꽉 찬 트리로 만든다. O(n log n).
pub fn bulk_load<T>(mut items: Vec<(Rect, T)>, max: usize) -> RTree<T> {
    let mut t = RTree::new(max);
    t.len = items.len();
    if items.is_empty() {
        return t;
    }
    let mut level: Vec<Node<T>> = Vec::new();
    for chunk in str_tiles(&mut items, max) {
        level.push(Node::Leaf(chunk));
    }
    while level.len() > 1 {
        let mut ents: Vec<(Rect, Box<Node<T>>)> =
            level.into_iter().map(|n| (n.rect(), Box::new(n))).collect();
        level = str_tiles(&mut ents, max)
            .into_iter()
            .map(Node::Inner)
            .collect();
    }
    t.root = level.pop().unwrap();
    t
}

/// 중심 x 로 정렬해 세로 띠 S 개로 자르고, 띠마다 중심 y 로 정렬해
/// `max` 개씩 묶는다. S = ceil(sqrt(ceil(n / max))).
fn str_tiles<E: HasRect>(v: &mut Vec<E>, max: usize) -> Vec<Vec<E>> {
    let n = v.len();
    let pages = n.div_ceil(max);
    let s = (pages as f64).sqrt().ceil() as usize;
    let per_slice = s * max;
    v.sort_by(|a, b| a.r().center()[0].total_cmp(&b.r().center()[0]));
    let mut out = Vec::new();
    let mut rest = std::mem::take(v);
    while !rest.is_empty() {
        let tail = rest.split_off(per_slice.min(rest.len()));
        let mut slice = std::mem::replace(&mut rest, tail);
        slice.sort_by(|a, b| {
            a.r().center()[1].total_cmp(&b.r().center()[1])
        });
        while !slice.is_empty() {
            let tail = slice.split_off(max.min(slice.len()));
            out.push(std::mem::replace(&mut slice, tail));
        }
    }
    out
}

trait HasRect {
    fn r(&self) -> Rect;
}
impl<T> HasRect for (Rect, T) {
    fn r(&self) -> Rect {
        self.0
    }
}
