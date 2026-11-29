//! 위계 격자 칸 집합과 압축.
//!
//! 해상도 `r`의 칸은 (r, x, y), 0 ≤ x, y < 2^r 이다. 부모는
//! (r-1, x/2, y/2), 자식은 넷이다. 구역은 가장 고운 해상도
//! `fine`의 칸 집합으로 정의하지만, 저장할 때는 네 형제가 모두
//! 있으면 부모 하나로 바꾸는 *압축*을 되풀이해 크기를 줄인다.
use std::collections::HashSet;

/// 격자 칸.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    /// 해상도(0이 가장 거칢).
    pub res: u8,
    /// 가로 번호.
    pub x: u32,
    /// 세로 번호.
    pub y: u32,
}

impl Cell {
    /// 부모 칸. 해상도 0이면 `None`.
    pub fn parent(self) -> Option<Cell> {
        (self.res > 0).then(|| Cell {
            res: self.res - 1,
            x: self.x / 2,
            y: self.y / 2,
        })
    }

    /// 자식 네 칸.
    pub fn children(self) -> [Cell; 4] {
        let (r, x, y) = (self.res + 1, self.x * 2, self.y * 2);
        [
            Cell { res: r, x, y },
            Cell {
                res: r,
                x: x + 1,
                y,
            },
            Cell {
                res: r,
                x,
                y: y + 1,
            },
            Cell {
                res: r,
                x: x + 1,
                y: y + 1,
            },
        ]
    }

    /// 단위 정사각형 [0,1)² 안의 점을 해상도 `res` 칸으로.
    pub fn from_point(px: f64, py: f64, res: u8) -> Cell {
        let n = 1u64 << res;
        let f = |v: f64| ((v.clamp(0.0, 1.0 - 1e-12)) * n as f64) as u32;
        Cell {
            res,
            x: f(px),
            y: f(py),
        }
    }
}

/// 압축된 구역. 서로 겹치지 않는 여러 해상도의 칸 집합.
#[derive(Debug, Clone, Default)]
pub struct Area {
    cells: HashSet<Cell>,
    fine: u8,
}

impl Area {
    /// 고운 칸 목록으로 만들고 압축한다.
    /// O(m · fine), m은 고운 칸 수.
    pub fn from_fine(fine: u8, input: &[Cell]) -> Area {
        let mut level: HashSet<Cell> = input.iter().copied().collect();
        let mut done: HashSet<Cell> = HashSet::new();
        for _ in 0..fine {
            let mut parents: HashSet<Cell> = HashSet::new();
            for c in &level {
                if let Some(p) = c.parent() {
                    parents.insert(p);
                }
            }
            let mut next = HashSet::new();
            for p in parents {
                let ch = p.children();
                if ch.iter().all(|c| level.contains(c)) {
                    next.insert(p);
                } else {
                    for c in ch {
                        if level.contains(&c) {
                            done.insert(c);
                        }
                    }
                }
            }
            level = next;
            if level.is_empty() {
                break;
            }
        }
        done.extend(level);
        Area { cells: done, fine }
    }

    /// 저장된 칸 수(압축 후).
    pub fn stored(&self) -> usize {
        self.cells.len()
    }

    /// 고운 칸 `c`가 구역 안인가? 조상을 따라 올라가며
    /// 해시 표를 본다. O(fine).
    pub fn contains(&self, c: Cell) -> bool {
        debug_assert_eq!(c.res, self.fine);
        let mut cur = Some(c);
        while let Some(k) = cur {
            if self.cells.contains(&k) {
                return true;
            }
            cur = k.parent();
        }
        false
    }

    /// 점이 구역 안인가.
    pub fn contains_point(&self, px: f64, py: f64) -> bool {
        self.contains(Cell::from_point(px, py, self.fine))
    }

    /// 압축을 풀어 고운 칸 전부를 돌려준다.
    pub fn uncompact(&self) -> Vec<Cell> {
        let mut out = Vec::new();
        let mut stack: Vec<Cell> = self.cells.iter().copied().collect();
        while let Some(c) = stack.pop() {
            if c.res == self.fine {
                out.push(c);
            } else {
                stack.extend(c.children());
            }
        }
        out.sort();
        out
    }
}

/// 사각형 [x0,x1)×[y0,y1)(고운 칸 번호)을 채운 칸 목록.
pub fn rect(fine: u8, x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<Cell> {
    let mut v = Vec::new();
    for x in x0..x1 {
        for y in y0..y1 {
            v.push(Cell { res: fine, x, y });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn full_square_compacts_to_root() {
        let a = Area::from_fine(4, &rect(4, 0, 16, 0, 16));
        assert_eq!(a.stored(), 1);
        assert!(a.contains_point(0.99, 0.01));
    }

    #[test]
    fn empty_area() {
        let a = Area::from_fine(5, &[]);
        assert_eq!(a.stored(), 0);
        assert!(!a.contains_point(0.5, 0.5));
    }

    #[test]
    fn aligned_rect_shrinks() {
        let fine = 10;
        let v = rect(fine, 128, 384, 256, 512);
        let a = Area::from_fine(fine, &v);
        assert!(a.stored() < v.len() / 100);
        let mut want = v.clone();
        want.sort();
        assert_eq!(a.uncompact(), want);
    }

    /// 무작위 구역을 HashSet(압축 없음)과 비교한다.
    #[test]
    fn random_vs_hashset() {
        let mut r = Rng::new(6961);
        let fine = 6;
        for _ in 0..50 {
            let mut v = Vec::new();
            for _ in 0..r.below(6) {
                let x0 = r.below(64) as u32;
                let y0 = r.below(64) as u32;
                let x1 = (x0 + r.below(30) as u32).min(64);
                let y1 = (y0 + r.below(30) as u32).min(64);
                v.extend(rect(fine, x0, x1, y0, y1));
            }
            let set: HashSet<Cell> = v.iter().copied().collect();
            let a = Area::from_fine(fine, &v);
            assert!(a.stored() <= set.len());
            for x in 0..64 {
                for y in 0..64 {
                    let c = Cell { res: fine, x, y };
                    assert_eq!(a.contains(c), set.contains(&c));
                }
            }
            let mut want: Vec<_> = set.into_iter().collect();
            want.sort();
            assert_eq!(a.uncompact(), want);
        }
    }
}
