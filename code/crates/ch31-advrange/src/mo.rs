//! 모의 알고리즘(Mo's algorithm): 오프라인 구간 질의를 재배열한다.

/// 창 `[l, r)`를 한 칸씩 늘리고 줄일 수 있는 상태.
pub trait MoState {
    type Out;
    /// 위치 `i`를 창에 넣는다.
    fn add(&mut self, i: usize);
    /// 위치 `i`를 창에서 뺀다.
    fn remove(&mut self, i: usize);
    /// 현재 창의 답.
    fn answer(&self) -> Self::Out;
}

/// 질의 `[l, r)` 목록을 받아 입력 순서대로 답을 돌려준다.
///
/// 블록 크기 `B = max(1, n / √q)`로 왼쪽 끝을 묶고, 블록 안에서는
/// 오른쪽 끝을 홀짝 번갈아 정렬한다. 포인터 이동 총량은
/// O(n √q + q B)이고, 상태 연산이 O(1)이면 전체 O(n √q)다.
pub fn run<S: MoState>(
    n: usize,
    qs: &[(usize, usize)],
    s: &mut S,
) -> Vec<S::Out>
where
    S::Out: Clone,
{
    let q = qs.len();
    if q == 0 {
        return Vec::new();
    }
    let mut root = 1;
    while root * root < q {
        root += 1;
    }
    let b = (n / root).max(1);
    let mut order: Vec<usize> = (0..q).collect();
    order.sort_by_key(|&i| {
        let (l, r) = qs[i];
        let blk = l / b;
        // 홀수 블록은 r을 내림차순으로: 오른쪽 포인터가 왕복하지 않는다
        let key = if blk % 2 == 0 { r } else { usize::MAX - r };
        (blk, key)
    });
    let mut ans: Vec<Option<S::Out>> = vec![None; q];
    let (mut cl, mut cr) = (0, 0);
    for i in order {
        let (l, r) = qs[i];
        assert!(l <= r && r <= n, "bad query");
        // 먼저 넓히고 나중에 좁혀 창이 음수 길이가 되지 않게 한다.
        while cr < r {
            s.add(cr);
            cr += 1;
        }
        while cl > l {
            cl -= 1;
            s.add(cl);
        }
        while cr > r {
            cr -= 1;
            s.remove(cr);
        }
        while cl < l {
            s.remove(cl);
            cl += 1;
        }
        ans[i] = Some(s.answer());
    }
    ans.into_iter().map(Option::unwrap).collect()
}

/// 구간 안 서로 다른 값의 개수를 세는 상태. 값은 미리 0..m으로
/// 압축해 둔다.
pub struct Distinct {
    vals: Vec<usize>,
    cnt: Vec<u32>,
    distinct: usize,
    /// 상태 연산 호출 수(포인터 이동량 측정용).
    pub moves: u64,
}

impl Distinct {
    pub fn new<T: Ord + Clone>(a: &[T]) -> Self {
        let mut s = a.to_vec();
        s.sort();
        s.dedup();
        let vals: Vec<usize> =
            a.iter().map(|x| s.binary_search(x).unwrap()).collect();
        Self {
            vals,
            cnt: vec![0; s.len()],
            distinct: 0,
            moves: 0,
        }
    }
}

impl MoState for Distinct {
    type Out = usize;
    fn add(&mut self, i: usize) {
        self.moves += 1;
        let c = &mut self.cnt[self.vals[i]];
        if *c == 0 {
            self.distinct += 1;
        }
        *c += 1;
    }
    fn remove(&mut self, i: usize) {
        self.moves += 1;
        let c = &mut self.cnt[self.vals[i]];
        *c -= 1;
        if *c == 0 {
            self.distinct -= 1;
        }
    }
    fn answer(&self) -> usize {
        self.distinct
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashSet;

    #[test]
    fn example() {
        let a = [1, 2, 1, 3, 2, 2, 4];
        let qs = [(0, 3), (2, 7), (0, 7), (4, 6), (3, 3)];
        let mut s = Distinct::new(&a);
        assert_eq!(run(a.len(), &qs, &mut s), vec![2, 4, 4, 1, 0]);
    }

    #[test]
    fn random_against_hashset() {
        let mut rng = Rng::new(5);
        for n in [1usize, 7, 50, 300] {
            let a: Vec<u8> = (0..n).map(|_| rng.below(12) as u8).collect();
            let qs: Vec<(usize, usize)> = (0..200)
                .map(|_| {
                    let l = rng.below(n + 1);
                    (l, l + rng.below(n + 1 - l))
                })
                .collect();
            let mut s = Distinct::new(&a);
            let got = run(n, &qs, &mut s);
            for (k, &(l, r)) in qs.iter().enumerate() {
                let set: HashSet<_> = a[l..r].iter().collect();
                assert_eq!(got[k], set.len());
            }
        }
    }

    #[test]
    fn moves_are_bounded() {
        let mut rng = Rng::new(11);
        let n = 4096;
        let a: Vec<u32> = (0..n).map(|_| rng.below(100) as u32).collect();
        let qs: Vec<(usize, usize)> = (0..4096)
            .map(|_| {
                let x = rng.below(n + 1);
                let y = rng.below(n + 1);
                (x.min(y), x.max(y))
            })
            .collect();
        let mut s = Distinct::new(&a);
        run(n, &qs, &mut s);
        // 이론 한계 대략 3 n √q 보다 훨씬 작아야 한다.
        assert!(s.moves < 3 * 4096 * 64, "moves = {}", s.moves);
    }
}
