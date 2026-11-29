//! `Vec<u64>` 위의 고정 우주 비트 집합.

/// 원소가 `0..universe` 인 집합. 원소 하나에 1비트를 쓴다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitSet {
    words: Vec<u64>,
    universe: usize,
}

impl BitSet {
    /// 빈 집합을 만든다. O(universe / 64).
    pub fn new(universe: usize) -> Self {
        BitSet {
            words: vec![0; universe.div_ceil(64)],
            universe,
        }
    }

    /// 우주 크기.
    pub fn universe(&self) -> usize {
        self.universe
    }

    fn locate(&self, i: usize) -> (usize, u64) {
        assert!(i < self.universe, "원소 {i}가 우주 밖");
        (i / 64, 1u64 << (i % 64))
    }

    /// 원소를 넣는다. 새로 들어갔으면 true. O(1).
    pub fn insert(&mut self, i: usize) -> bool {
        let (w, m) = self.locate(i);
        let was = self.words[w] & m != 0;
        self.words[w] |= m;
        !was
    }

    /// 원소를 뺀다. 있었으면 true. O(1).
    pub fn remove(&mut self, i: usize) -> bool {
        let (w, m) = self.locate(i);
        let was = self.words[w] & m != 0;
        self.words[w] &= !m;
        was
    }

    /// 원소가 있는지 본다. O(1).
    pub fn contains(&self, i: usize) -> bool {
        let (w, m) = self.locate(i);
        self.words[w] & m != 0
    }

    /// 원소 개수. O(universe / 64), popcnt 명령을 쓴다.
    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// 비었는지 본다.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    fn zip_with(&mut self, o: &BitSet, f: impl Fn(u64, u64) -> u64) {
        assert_eq!(self.universe, o.universe, "우주 크기가 다르다");
        for (a, &b) in self.words.iter_mut().zip(&o.words) {
            *a = f(*a, b);
        }
    }

    /// 합집합(제자리). O(universe / 64).
    pub fn union_with(&mut self, o: &BitSet) {
        self.zip_with(o, |a, b| a | b);
    }

    /// 교집합(제자리). O(universe / 64).
    pub fn intersect_with(&mut self, o: &BitSet) {
        self.zip_with(o, |a, b| a & b);
    }

    /// 차집합(제자리). O(universe / 64).
    pub fn difference_with(&mut self, o: &BitSet) {
        self.zip_with(o, |a, b| a & !b);
    }

    /// 대칭차(제자리). O(universe / 64).
    pub fn symmetric_difference_with(&mut self, o: &BitSet) {
        self.zip_with(o, |a, b| a ^ b);
    }

    /// 원소를 오름차순으로 돈다. O(universe/64 + 원소 수).
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            words: &self.words,
            idx: 0,
            cur: 0,
        }
    }

    /// 내부 워드를 읽는다(랭크·셀렉트 구축용).
    pub fn words(&self) -> &[u64] {
        &self.words
    }
}

/// 비트 집합 반복자. 빈 워드는 통째로 건너뛴다.
pub struct Iter<'a> {
    words: &'a [u64],
    idx: usize,
    cur: u64,
}

impl Iterator for Iter<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        while self.cur == 0 {
            if self.idx == self.words.len() {
                return None;
            }
            self.cur = self.words[self.idx];
            self.idx += 1;
        }
        let tz = self.cur.trailing_zeros() as usize;
        self.cur &= self.cur - 1; // 가장 낮은 1 비트 지우기
        Some((self.idx - 1) * 64 + tz)
    }
}

impl FromIterator<usize> for BitSet {
    /// 최댓값+1을 우주로 하는 집합을 만든다.
    fn from_iter<T: IntoIterator<Item = usize>>(it: T) -> Self {
        let v: Vec<usize> = it.into_iter().collect();
        let n = v.iter().max().map_or(0, |m| m + 1);
        let mut s = BitSet::new(n);
        for x in v {
            s.insert(x);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::BTreeSet;

    #[test]
    fn edges() {
        let mut s = BitSet::new(0);
        assert!(s.is_empty() && s.iter().next().is_none());
        s = BitSet::new(130);
        assert!(s.insert(0) && s.insert(63) && s.insert(64));
        assert!(s.insert(129) && !s.insert(129));
        let v: Vec<_> = s.iter().collect();
        assert_eq!(v, vec![0, 63, 64, 129]);
        assert!(s.remove(63) && !s.remove(63));
        assert_eq!(s.len(), 3);
    }

    #[test]
    #[should_panic]
    fn out_of_universe_panics() {
        BitSet::new(10).insert(10);
    }

    #[test]
    fn random_ops_match_btreeset() {
        let mut r = XorShift(0x9e37_79b9);
        for round in 0..40 {
            let n = 1 + (round * 37) % 500;
            let (mut a, mut b) = (BitSet::new(n), BitSet::new(n));
            let (mut ra, mut rb) = (BTreeSet::new(), BTreeSet::new());
            for _ in 0..2_000 {
                let x = r.below(n as u64) as usize;
                match r.below(4) {
                    0 => assert_eq!(a.insert(x), ra.insert(x)),
                    1 => assert_eq!(a.remove(x), ra.remove(&x)),
                    2 => assert_eq!(b.insert(x), rb.insert(x)),
                    _ => assert_eq!(a.contains(x), ra.contains(&x)),
                }
            }
            assert_eq!(a.len(), ra.len());
            let mut u = a.clone();
            u.union_with(&b);
            let ru: Vec<_> = ra.union(&rb).copied().collect();
            assert_eq!(u.iter().collect::<Vec<_>>(), ru);
            let mut i = a.clone();
            i.intersect_with(&b);
            let ri: Vec<_> = ra.intersection(&rb).copied().collect();
            assert_eq!(i.iter().collect::<Vec<_>>(), ri);
            let mut d = a.clone();
            d.difference_with(&b);
            let rd: Vec<_> = ra.difference(&rb).copied().collect();
            assert_eq!(d.iter().collect::<Vec<_>>(), rd);
            let mut x = a.clone();
            x.symmetric_difference_with(&b);
            let rx: Vec<_> =
                ra.symmetric_difference(&rb).copied().collect();
            assert_eq!(x.iter().collect::<Vec<_>>(), rx);
        }
    }
}
