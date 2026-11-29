//! 카터–웨그먼 유니버설 해시족 h(x) = ((a x + b) mod p) mod m.

/// 메르센 소수 2^61 - 1. 나머지 연산을 시프트로 할 수 있다.
pub const P61: u64 = (1 << 61) - 1;

/// (x mod 2^122 범위) 를 2^61 - 1 로 나눈 나머지.
fn mod_p61(x: u128) -> u64 {
    let lo = (x as u64) & P61;
    let hi = (x >> 61) as u64;
    let mut r = (lo & P61) + (hi & P61) + ((x >> 122) as u64);
    while r >= P61 {
        r -= P61;
    }
    r
}

/// 족에서 뽑은 함수 하나. 키는 `0..P61` 범위여야 한다.
#[derive(Clone, Copy, Debug)]
pub struct CarterWegman {
    a: u64,
    b: u64,
    m: u64,
}

impl CarterWegman {
    /// 무작위 값 두 개로 함수를 고른다. a는 1..p, b는 0..p.
    pub fn new(r1: u64, r2: u64, m: u64) -> Self {
        assert!(m > 0);
        let a = 1 + r1 % (P61 - 1);
        let b = r2 % P61;
        CarterWegman { a, b, m }
    }

    /// 해시값(0..m). O(1).
    pub fn hash(&self, x: u64) -> u64 {
        assert!(x < P61, "키가 소수 이상");
        let ax = self.a as u128 * x as u128 + self.b as u128;
        mod_p61(ax) % self.m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn mod_matches_naive() {
        let mut r = XorShift(3);
        for _ in 0..10_000 {
            let x = (r.next_u64() as u128) * (r.next_u64() >> 3) as u128;
            assert_eq!(mod_p61(x) as u128, x % P61 as u128);
        }
        assert_eq!(mod_p61(P61 as u128), 0);
        assert_eq!(mod_p61(0), 0);
    }

    #[test]
    fn pair_collision_probability_is_about_1_over_m() {
        // 고정된 두 키 x != y 에 대해 무작위 함수가 충돌할 확률.
        let mut r = XorShift(2024);
        let (x, y, m) = (12345u64, 67890u64, 16u64);
        let trials = 40_000;
        let mut coll = 0;
        for _ in 0..trials {
            let h = CarterWegman::new(r.next_u64(), r.next_u64(), m);
            if h.hash(x) == h.hash(y) {
                coll += 1;
            }
        }
        let p = coll as f64 / trials as f64;
        assert!(p < 1.0 / m as f64 * 1.25, "충돌 확률 {p}");
    }
}
