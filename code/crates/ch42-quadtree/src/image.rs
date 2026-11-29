//! 영역 쿼드트리(region quadtree)로 정사각 이미지를 압축한다.
//!
//! 한 영역의 모든 화소가 같은 색이면 잎 하나로, 아니면 네 사분면으로
//! 나눈다(Klinger 1971, Samet 1984). 큰 단색 영역이 많을수록 작아진다.

/// 영역 쿼드트리 노드. 자식 순서: 왼위, 오른위, 왼아래, 오른아래.
#[derive(Debug, Clone, PartialEq)]
pub enum Region {
    Leaf(u8),
    Split(Box<[Region; 4]>),
}

/// 한 변이 `side`(2 의 거듭제곱)인 이미지(행 우선)에서 만든다.
/// 시간 $O(n^2)$ (화소 수에 선형), 상향식으로 같은 색 네 칸을 합친다.
pub fn build(img: &[u8], side: usize) -> Region {
    assert!(side.is_power_of_two() && img.len() == side * side);
    build_rec(img, side, 0, 0, side)
}

fn build_rec(
    img: &[u8],
    side: usize,
    x: usize,
    y: usize,
    s: usize,
) -> Region {
    if s == 1 {
        return Region::Leaf(img[y * side + x]);
    }
    let h = s / 2;
    let kids = [
        build_rec(img, side, x, y, h),
        build_rec(img, side, x + h, y, h),
        build_rec(img, side, x, y + h, h),
        build_rec(img, side, x + h, y + h, h),
    ];
    // 네 자식이 모두 같은 색 잎이면 합친다.
    if let Region::Leaf(c) = kids[0] {
        if kids.iter().all(|k| *k == Region::Leaf(c)) {
            return Region::Leaf(c);
        }
    }
    Region::Split(Box::new(kids))
}

impl Region {
    /// 노드 수(잎 + 내부).
    pub fn node_count(&self) -> usize {
        match self {
            Region::Leaf(_) => 1,
            Region::Split(k) => {
                1 + k.iter().map(|c| c.node_count()).sum::<usize>()
            }
        }
    }

    /// 잎 수.
    pub fn leaf_count(&self) -> usize {
        match self {
            Region::Leaf(_) => 1,
            Region::Split(k) => k.iter().map(|c| c.leaf_count()).sum(),
        }
    }

    /// 화소 하나 읽기. $O(log "side")$.
    pub fn get(&self, side: usize, mut x: usize, mut y: usize) -> u8 {
        let mut n = self;
        let mut s = side;
        loop {
            match n {
                Region::Leaf(c) => return *c,
                Region::Split(k) => {
                    s /= 2;
                    let q = (x >= s) as usize + 2 * (y >= s) as usize;
                    x %= s;
                    y %= s;
                    n = &k[q];
                }
            }
        }
    }

    /// 이미지로 되돌린다.
    pub fn render(&self, side: usize) -> Vec<u8> {
        let mut out = vec![0; side * side];
        self.paint(&mut out, side, 0, 0, side);
        out
    }

    fn paint(
        &self,
        out: &mut [u8],
        side: usize,
        x: usize,
        y: usize,
        s: usize,
    ) {
        match self {
            Region::Leaf(c) => {
                for row in y..y + s {
                    out[row * side + x..row * side + x + s].fill(*c);
                }
            }
            Region::Split(k) => {
                let h = s / 2;
                k[0].paint(out, side, x, y, h);
                k[1].paint(out, side, x + h, y, h);
                k[2].paint(out, side, x, y + h, h);
                k[3].paint(out, side, x + h, y + h, h);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn uniform_image_is_one_leaf() {
        let t = build(&[7; 64], 8);
        assert_eq!(t, Region::Leaf(7));
        assert_eq!(t.get(8, 5, 6), 7);
    }

    #[test]
    fn checkerboard_is_worst_case() {
        let side = 8;
        let img: Vec<u8> = (0..side * side)
            .map(|i| ((i % side + i / side) % 2) as u8)
            .collect();
        let t = build(&img, side);
        assert_eq!(t.leaf_count(), side * side);
        // 완전 4진 트리: 노드 수 = (4^(k+1) - 1) / 3, k = 3.
        assert_eq!(t.node_count(), 85);
    }

    #[test]
    fn random_blocky_roundtrip() {
        let mut r = Rng(42);
        for _ in 0..50 {
            let side = 1 << r.below(6);
            let block = 1 << r.below(4);
            let img: Vec<u8> = (0..side * side)
                .map(|i| {
                    let (x, y) = ((i % side) / block, (i / side) / block);
                    ((x * 7 + y * 13 + (r.next() % 2) as usize * (x % 3))
                        % 3) as u8
                })
                .collect();
            let t = build(&img, side);
            assert_eq!(t.render(side), img);
            for _ in 0..20 {
                let (x, y) = (
                    r.below(side as u64) as usize,
                    r.below(side as u64) as usize,
                );
                assert_eq!(t.get(side, x, y), img[y * side + x]);
            }
            assert!(t.leaf_count() <= side * side);
        }
    }
}
