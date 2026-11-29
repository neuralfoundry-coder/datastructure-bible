//! 분할상환 분석의 두 고전: 이진 카운터와 다중 팝 스택.

/// k비트 이진 카운터. `increment`는 최악 O(k), 분할상환 O(1).
pub struct BinaryCounter {
    bits: Vec<bool>,
    /// 지금까지 뒤집은 비트 수(실제 비용).
    pub flips: u64,
}

impl BinaryCounter {
    /// 0으로 초기화된 `k`비트 카운터.
    pub fn new(k: usize) -> Self {
        Self {
            bits: vec![false; k],
            flips: 0,
        }
    }

    /// 1을 더한다. 넘치면 0으로 돌아간다.
    pub fn increment(&mut self) {
        let mut i = 0;
        while i < self.bits.len() && self.bits[i] {
            self.bits[i] = false;
            self.flips += 1;
            i += 1;
        }
        if i < self.bits.len() {
            self.bits[i] = true;
            self.flips += 1;
        }
    }

    /// 퍼텐셜: 켜진 비트 수.
    pub fn ones(&self) -> u64 {
        self.bits.iter().filter(|&&b| b).count() as u64
    }

    /// 정수 값(하위 64비트).
    pub fn value(&self) -> u64 {
        self.bits
            .iter()
            .take(64)
            .enumerate()
            .fold(0, |acc, (i, &b)| acc | (b as u64) << i)
    }
}

/// `multipop(k)`를 지원하는 스택. 비용 = 꺼낸 원소 수 + 1.
pub struct MultiStack<T> {
    items: Vec<T>,
    /// 실제 비용 누계.
    pub cost: u64,
}

impl<T> MultiStack<T> {
    /// 빈 스택.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            cost: 0,
        }
    }

    /// 넣기. 비용 1.
    pub fn push(&mut self, x: T) {
        self.items.push(x);
        self.cost += 1;
    }

    /// 최대 `k`개를 꺼낸다. 최악 O(n), 분할상환 O(1).
    pub fn multipop(&mut self, k: usize) -> Vec<T> {
        let m = k.min(self.items.len());
        let out = self.items.split_off(self.items.len() - m);
        self.cost += m as u64 + 1;
        out
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for MultiStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn counter_flips_at_most_2n() {
        let mut c = BinaryCounter::new(32);
        for n in 1..=100_000u64 {
            c.increment();
            assert_eq!(c.value(), n);
            // 퍼텐셜 논증: flips + ones <= 2n
            assert!(c.flips + c.ones() <= 2 * n);
        }
    }

    #[test]
    fn counter_wraps() {
        let mut c = BinaryCounter::new(3);
        for _ in 0..8 {
            c.increment();
        }
        assert_eq!(c.value(), 0);
    }

    #[test]
    fn multipop_amortized() {
        let mut rng = XorShift(17);
        let mut s = MultiStack::new();
        let mut model: Vec<u64> = Vec::new();
        let ops = 50_000u64;
        for _ in 0..ops {
            if rng.next() % 4 != 0 {
                let x = rng.next();
                s.push(x);
                model.push(x);
            } else {
                let k = (rng.next() % 50) as usize;
                let got = s.multipop(k);
                let m = k.min(model.len());
                let want = model.split_off(model.len() - m);
                assert_eq!(got, want);
            }
        }
        assert_eq!(s.len(), model.len());
        assert!(s.cost <= 2 * ops, "cost = {}", s.cost);
    }
}
