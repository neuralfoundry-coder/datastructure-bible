//! 반 엠데 보아스 트리(van Emde Boas tree, 1975).
//! 키 x를 상위 절반 비트 high(x)와 하위 절반 비트 low(x)로 쪼개
//! 크기 sqrt(u)인 부분 문제로 재귀한다. 연산 O(log log u).

/// 비트 수 `bits`인 우주 {0, ..., 2^bits - 1}의 vEB 트리.
/// min은 하위 구조에 넣지 않는다(CLRS 방식). 이 덕분에
/// 빈 구조에 넣기가 O(1)이 되어 재귀가 한 갈래로만 내려간다.
struct Veb {
    bits: u32,
    min: Option<u64>,
    max: Option<u64>,
    /// 비어 있지 않은 클러스터 번호들의 vEB(상위 비트).
    summary: Option<Box<Veb>>,
    /// 클러스터는 처음 쓸 때 만든다(게으른 할당).
    clusters: Vec<Option<Box<Veb>>>,
}

impl Veb {
    fn new(bits: u32) -> Self {
        Veb {
            bits,
            min: None,
            max: None,
            summary: None,
            clusters: Vec::new(),
        }
    }

    fn lo_bits(&self) -> u32 {
        self.bits / 2
    }

    fn high(&self, x: u64) -> u64 {
        x >> self.lo_bits()
    }

    fn low(&self, x: u64) -> u64 {
        x & ((1u64 << self.lo_bits()) - 1)
    }

    fn index(&self, h: u64, l: u64) -> u64 {
        (h << self.lo_bits()) | l
    }

    fn cluster(&self, h: u64) -> Option<&Veb> {
        self.clusters.get(h as usize)?.as_deref()
    }

    fn cluster_mut(&mut self, h: u64) -> &mut Veb {
        let hi = self.bits - self.lo_bits();
        if self.clusters.is_empty() {
            self.clusters.resize_with(1 << hi, || None);
        }
        let lo = self.lo_bits();
        self.clusters[h as usize]
            .get_or_insert_with(|| Box::new(Veb::new(lo)))
    }

    fn contains(&self, x: u64) -> bool {
        if self.min == Some(x) || self.max == Some(x) {
            return true;
        }
        if self.bits == 1 {
            return false;
        }
        self.cluster(self.high(x))
            .is_some_and(|c| c.contains(self.low(x)))
    }

    /// x가 없다고 가정하고 넣는다.
    fn insert(&mut self, x: u64) {
        let Some(min) = self.min else {
            self.min = Some(x);
            self.max = Some(x);
            return;
        };
        let mut x = x;
        if x < min {
            self.min = Some(x);
            x = min; // 옛 min을 대신 아래로 내려보낸다.
        }
        if self.bits > 1 {
            let (h, l) = (self.high(x), self.low(x));
            let was_empty =
                self.cluster(h).map_or(true, |c| c.min.is_none());
            if was_empty {
                let hi = self.bits - self.lo_bits();
                self.summary
                    .get_or_insert_with(|| Box::new(Veb::new(hi)))
                    .insert(h);
            }
            // 빈 클러스터에 넣기는 O(1)이므로 재귀는 한 번만 깊어진다.
            self.cluster_mut(h).insert(l);
        }
        if Some(x) > self.max {
            self.max = Some(x);
        }
    }

    /// x가 있다고 가정하고 지운다.
    fn delete(&mut self, x: u64) {
        if self.min == self.max {
            self.min = None;
            self.max = None;
            return;
        }
        if self.bits == 1 {
            let other = if x == 0 { 1 } else { 0 };
            self.min = Some(other);
            self.max = Some(other);
            return;
        }
        let mut x = x;
        if Some(x) == self.min {
            // 하위 구조의 가장 작은 원소를 새 min으로 끌어올린다.
            let first = self.summary.as_ref().unwrap().min.unwrap();
            let low = self.cluster(first).unwrap().min.unwrap();
            x = self.index(first, low);
            self.min = Some(x);
        }
        let (h, l) = (self.high(x), self.low(x));
        self.cluster_mut(h).delete(l);
        if self.cluster(h).unwrap().min.is_none() {
            let summary = self.summary.as_mut().unwrap();
            summary.delete(h);
            if Some(x) == self.max {
                self.max = match summary.max {
                    None => self.min,
                    Some(sm) => {
                        let m = self.cluster(sm).unwrap().max.unwrap();
                        Some(self.index(sm, m))
                    }
                };
            }
        } else if Some(x) == self.max {
            let m = self.cluster(h).unwrap().max.unwrap();
            self.max = Some(self.index(h, m));
        }
    }

    fn successor(&self, x: u64) -> Option<u64> {
        if self.bits == 1 {
            return (x == 0 && self.max == Some(1)).then_some(1);
        }
        if let Some(min) = self.min {
            if x < min {
                return Some(min);
            }
        }
        let (h, l) = (self.high(x), self.low(x));
        let c = self.cluster(h);
        if let Some(max_low) = c.and_then(|c| c.max) {
            if l < max_low {
                let off = c.unwrap().successor(l).unwrap();
                return Some(self.index(h, off));
            }
        }
        let sc = self.summary.as_ref()?.successor(h)?;
        let off = self.cluster(sc).unwrap().min.unwrap();
        Some(self.index(sc, off))
    }

    fn predecessor(&self, x: u64) -> Option<u64> {
        if self.bits == 1 {
            return (x == 1 && self.min == Some(0)).then_some(0);
        }
        if let Some(max) = self.max {
            if x > max {
                return Some(max);
            }
        }
        let (h, l) = (self.high(x), self.low(x));
        let c = self.cluster(h);
        if let Some(min_low) = c.and_then(|c| c.min) {
            if l > min_low {
                let off = c.unwrap().predecessor(l).unwrap();
                return Some(self.index(h, off));
            }
        }
        let pc = self.summary.as_ref().and_then(|s| s.predecessor(h));
        match pc {
            Some(pc) => {
                let off = self.cluster(pc).unwrap().max.unwrap();
                Some(self.index(pc, off))
            }
            // min은 클러스터에 없으므로 따로 확인한다.
            None => self.min.filter(|&m| m < x),
        }
    }
}

/// vEB 트리로 만든 정수 집합 겸 우선순위 큐.
///
/// insert, remove, contains, successor, predecessor: O(log log u).
/// min, max: O(1).
pub struct VebSet {
    root: Veb,
    len: usize,
}

impl VebSet {
    /// 우주 크기 2^bits (1 <= bits <= 32).
    pub fn new(bits: u32) -> Self {
        assert!((1..=32).contains(&bits), "bits는 1..=32");
        VebSet {
            root: Veb::new(bits),
            len: 0,
        }
    }

    fn check(&self, x: u64) {
        assert!(x >> self.root.bits == 0, "키가 우주를 벗어남");
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 포함 여부.
    pub fn contains(&self, x: u64) -> bool {
        self.check(x);
        self.root.contains(x)
    }

    /// 넣는다. 새로 들어갔으면 true.
    pub fn insert(&mut self, x: u64) -> bool {
        if self.contains(x) {
            return false;
        }
        self.root.insert(x);
        self.len += 1;
        true
    }

    /// 지운다. 있었으면 true.
    pub fn remove(&mut self, x: u64) -> bool {
        if !self.contains(x) {
            return false;
        }
        self.root.delete(x);
        self.len -= 1;
        true
    }

    /// 최솟값. O(1).
    pub fn min(&self) -> Option<u64> {
        self.root.min
    }

    /// 최댓값. O(1).
    pub fn max(&self) -> Option<u64> {
        self.root.max
    }

    /// 최솟값을 꺼낸다(우선순위 큐의 extract-min).
    pub fn pop_min(&mut self) -> Option<u64> {
        let m = self.root.min?;
        self.remove(m);
        Some(m)
    }

    /// x보다 큰 가장 작은 원소.
    pub fn successor(&self, x: u64) -> Option<u64> {
        self.check(x);
        self.root.successor(x)
    }

    /// x보다 작은 가장 큰 원소.
    pub fn predecessor(&self, x: u64) -> Option<u64> {
        self.check(x);
        self.root.predecessor(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::BTreeSet;

    fn run(bits: u32, ops: usize, seed: u64) {
        let mut rng = Rng(seed);
        let u = 1u64 << bits;
        let mut v = VebSet::new(bits);
        let mut b = BTreeSet::new();
        for _ in 0..ops {
            let x = rng.next() % u;
            match rng.next() % 6 {
                0 | 1 => assert_eq!(v.insert(x), b.insert(x)),
                2 => assert_eq!(v.remove(x), b.remove(&x)),
                3 => {
                    let s = b.range(x + 1..).next().copied();
                    assert_eq!(v.successor(x), s);
                }
                4 => {
                    let p = b.range(..x).next_back().copied();
                    assert_eq!(v.predecessor(x), p);
                }
                _ => assert_eq!(v.pop_min(), b.pop_first()),
            }
            assert_eq!(v.contains(x), b.contains(&x));
            assert_eq!(v.min(), b.first().copied());
            assert_eq!(v.max(), b.last().copied());
            assert_eq!(v.len(), b.len());
        }
    }

    #[test]
    fn random_small_universes() {
        for bits in 1..=6 {
            run(bits, 5000, bits as u64);
        }
    }

    #[test]
    fn random_large_universes() {
        run(16, 40_000, 99);
        run(20, 40_000, 100);
        run(32, 20_000, 101);
    }

    #[test]
    #[should_panic]
    fn out_of_universe_panics() {
        VebSet::new(4).insert(16);
    }
}
