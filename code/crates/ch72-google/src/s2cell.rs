//! 힐베르트 곡선 셀 번호. S2는 구를 정육면체 6면에 투영하고
//! 각 면을 사분 트리로 나눠 힐베르트 순서로 번호를 매긴다.
//! 여기서는 면 하나의 [0, 2^L)^2 격자만 다룬다.
//! 셀 ID = 힐베르트 위치를 왼쪽 정렬하고 끝에 표지 비트 1을 붙인 값.
//! 부모·자식·포함 판정이 모두 비트 연산 $O(1)$.

pub const MAX_LEVEL: u32 = 30;

/// (x, y) -> 힐베르트 순서 d. 격자 한 변 2^order. $O(order)$.
pub fn xy_to_d(order: u32, mut x: u64, mut y: u64) -> u64 {
    let mut d = 0u64;
    let mut s = 1u64 << (order - 1);
    while s > 0 {
        let rx = (x & s > 0) as u64;
        let ry = (y & s > 0) as u64;
        d += s * s * ((3 * rx) ^ ry);
        // 사분면을 회전·반사해 표준 방향으로 맞춘다.
        if ry == 0 {
            if rx == 1 {
                x = s - 1 - (x & (s - 1));
                y = s - 1 - (y & (s - 1));
            }
            std::mem::swap(&mut x, &mut y);
        }
        x &= s - 1;
        y &= s - 1;
        s >>= 1;
    }
    d
}

/// 역변환: d -> (x, y).
pub fn d_to_xy(order: u32, d: u64) -> (u64, u64) {
    let (mut x, mut y, mut t) = (0u64, 0u64, d);
    let mut s = 1u64;
    while s < (1u64 << order) {
        let rx = 1 & (t / 2);
        let ry = 1 & (t ^ rx);
        if ry == 0 {
            if rx == 1 {
                x = s - 1 - x;
                y = s - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        x += s * rx;
        y += s * ry;
        t /= 4;
        s <<= 1;
    }
    (x, y)
}

/// 레벨 `level` 셀 ID. 위치 d(2*level비트)를 상위로 올리고 표지 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CellId(pub u64);

impl CellId {
    pub fn from_xy(level: u32, x: u64, y: u64) -> Self {
        assert!((1..=MAX_LEVEL).contains(&level));
        let d = xy_to_d(level, x, y);
        let shift = 2 * (MAX_LEVEL - level) + 1;
        CellId((d << shift) | (1 << (shift - 1)))
    }

    fn lsb(self) -> u64 {
        self.0 & self.0.wrapping_neg()
    }

    pub fn level(self) -> u32 {
        MAX_LEVEL - self.0.trailing_zeros() / 2
    }

    /// 부모: 표지 비트를 두 칸 올리고 그 아래를 지운다.
    pub fn parent(self) -> Self {
        let nl = self.lsb() << 2;
        CellId((self.0 & nl.wrapping_neg()) | nl)
    }

    /// 이 셀이 덮는 가장 높은 레벨 잎 셀 구간 [min, max].
    pub fn range(self) -> (u64, u64) {
        (self.0 - (self.lsb() - 1), self.0 + (self.lsb() - 1))
    }

    /// 포함 판정은 구간 비교 두 번. 그래서 셀 ID로 정렬한
    /// 테이블에서 한 셀 아래의 모든 점이 연속 구간을 이룬다.
    pub fn contains(self, other: CellId) -> bool {
        let (lo, hi) = self.range();
        lo <= other.0 && other.0 <= hi
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hilbert_is_bijective_and_continuous() {
        for order in 1..=6u32 {
            let n = 1u64 << order;
            let mut seen = vec![false; (n * n) as usize];
            let mut prev: Option<(u64, u64)> = None;
            for d in 0..n * n {
                let (x, y) = d_to_xy(order, d);
                assert_eq!(xy_to_d(order, x, y), d);
                assert!(!seen[d as usize]);
                seen[d as usize] = true;
                if let Some((px, py)) = prev {
                    // 연속한 번호는 이웃 칸(맨해튼 거리 1)이다.
                    assert_eq!(px.abs_diff(x) + py.abs_diff(y), 1);
                }
                prev = Some((x, y));
            }
        }
    }

    #[test]
    fn parent_and_contains_match_naive_quadtree() {
        let mut s: u64 = 77;
        for _ in 0..2000 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            let lv = 2 + (s >> 59) as u32 % 10; // 2..=11
            let (x, y) = ((s >> 20) % (1 << lv), (s >> 40) % (1 << lv));
            let c = CellId::from_xy(lv, x, y);
            assert_eq!(c.level(), lv);
            let p = c.parent();
            // 나이브: 좌표를 반으로 줄인 사분 트리 부모.
            assert_eq!(p, CellId::from_xy(lv - 1, x / 2, y / 2));
            assert!(p.contains(c) && !c.contains(p));
            let other = CellId::from_xy(lv, x ^ 1, y);
            assert!(p.contains(other));
            let far =
                CellId::from_xy(lv, (x + (1 << (lv - 1))) % (1 << lv), y);
            assert!(!p.contains(far));
        }
    }
}
