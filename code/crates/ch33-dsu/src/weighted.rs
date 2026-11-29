//! 가중치(퍼텐셜) 유니온–파인드: "b는 a보다 w만큼 크다" 같은
//! 상대 관계를 모으고 모순을 찾는다.

/// `pot[x]`는 부모 기준 `x`의 값 차이다. 경로 압축 때 차이를
/// 누적해 루트 기준으로 바꾼다. 연산당 분할 상환 O(α(n)).
pub struct WeightedDsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    pot: Vec<i64>,
}

impl WeightedDsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            pot: vec![0; n],
        }
    }

    /// (루트, 루트 기준 x의 값)을 돌려준다. 반복형 경로 압축.
    pub fn find(&mut self, x: usize) -> (usize, i64) {
        let mut path = Vec::new();
        let mut r = x;
        while self.parent[r] != r {
            path.push(r);
            r = self.parent[r];
        }
        // 루트에 가까운 것부터 차이를 누적한다.
        for &y in path.iter().rev() {
            let p = self.parent[y];
            if p != r {
                self.pot[y] += self.pot[p];
            }
            self.parent[y] = r;
        }
        (r, if x == r { 0 } else { self.pot[x] })
    }

    /// 관계 `value(b) - value(a) = w`를 추가한다.
    /// 기존 관계와 모순이면 `Err(기존 차이)`를 돌려준다.
    pub fn relate(
        &mut self,
        a: usize,
        b: usize,
        w: i64,
    ) -> Result<(), i64> {
        let (ra, pa) = self.find(a);
        let (rb, pb) = self.find(b);
        if ra == rb {
            return if pb - pa == w { Ok(()) } else { Err(pb - pa) };
        }
        // rb를 ra 밑에 붙일 때: value(rb) - value(ra) = pa + w - pb
        let d = pa + w - pb;
        if self.size[ra] >= self.size[rb] {
            self.parent[rb] = ra;
            self.pot[rb] = d;
            self.size[ra] += self.size[rb];
        } else {
            self.parent[ra] = rb;
            self.pot[ra] = -d;
            self.size[rb] += self.size[ra];
        }
        Ok(())
    }

    /// `value(b) - value(a)`. 같은 집합이 아니면 `None`.
    pub fn diff(&mut self, a: usize, b: usize) -> Option<i64> {
        let (ra, pa) = self.find(a);
        let (rb, pb) = self.find(b);
        (ra == rb).then_some(pb - pa)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn chain_of_relations() {
        let mut w = WeightedDsu::new(4);
        w.relate(0, 1, 5).unwrap(); // v1 = v0 + 5
        w.relate(1, 2, -2).unwrap(); // v2 = v1 - 2
        assert_eq!(w.diff(0, 2), Some(3));
        assert_eq!(w.diff(2, 0), Some(-3));
        assert_eq!(w.diff(0, 3), None);
        assert_eq!(w.relate(0, 2, 4), Err(3));
    }

    #[test]
    fn random_hidden_values() {
        // 숨은 값으로 참인 관계만 넣으면 모순이 없어야 하고,
        // 거짓 관계는 같은 집합일 때 반드시 거부되어야 한다.
        let mut r = Rng(42);
        let n = 200;
        let hidden: Vec<i64> =
            (0..n).map(|_| r.below(1000) as i64).collect();
        let mut w = WeightedDsu::new(n);
        for _ in 0..2000 {
            let (a, b) = (r.below(n), r.below(n));
            let truth = hidden[b] - hidden[a];
            if r.below(5) == 0 {
                let res = w.relate(a, b, truth + 1);
                if let Err(old) = res {
                    assert_eq!(old, truth);
                } else {
                    // 받아들였다면 이전에 연결되지 않았던 것: 되돌릴 수
                    // 없으므로 새 구조로 다시 시작한다.
                    w = WeightedDsu::new(n);
                }
            } else {
                assert!(w.relate(a, b, truth).is_ok());
                assert_eq!(w.diff(a, b), Some(truth));
            }
        }
    }
}
