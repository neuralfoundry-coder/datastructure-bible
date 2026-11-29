//! 25장: d-진 힙, 레프티스트 힙, 스큐 힙, 페어링 힙.
//! 모든 힙은 최소 힙이다(가장 작은 값이 먼저 나온다).

pub mod dary;
pub mod leftist;
pub mod pairing;
pub mod skew;

/// 우선순위 큐의 공통 인터페이스.
pub trait MinQueue<T: Ord> {
    /// 원소를 넣는다.
    fn push(&mut self, x: T);
    /// 최솟값을 꺼낸다.
    fn pop(&mut self) -> Option<T>;
    /// 최솟값을 들여다본다.
    fn peek(&self) -> Option<&T>;
    /// 원소 개수.
    fn len(&self) -> usize;
    /// 비었는가.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 두 힙을 하나로 합칠 수 있는(meldable) 우선순위 큐.
pub trait Meld<T: Ord>: MinQueue<T> + Sized {
    /// `other`의 모든 원소를 `self`로 옮긴다.
    fn meld(&mut self, other: Self);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    /// 의존성 없는 의사 난수 생성기(xorshift64*).
    pub struct Rng(u64);
    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
    }

    /// 무작위 push/pop 시퀀스를 표준 BinaryHeap과 비교한다.
    fn against_std<Q: MinQueue<u32>>(mut q: Q, seed: u64) {
        let mut rng = Rng(seed);
        let mut std = BinaryHeap::new();
        for _ in 0..20_000 {
            if rng.next() % 3 != 0 {
                let x = (rng.next() % 1000) as u32;
                q.push(x);
                std.push(Reverse(x));
            } else {
                assert_eq!(q.pop(), std.pop().map(|r| r.0));
            }
            assert_eq!(q.len(), std.len());
            assert_eq!(q.peek(), std.peek().map(|r| &r.0));
        }
        while let Some(Reverse(x)) = std.pop() {
            assert_eq!(q.pop(), Some(x));
        }
        assert_eq!(q.pop(), None);
        assert!(q.is_empty());
    }

    /// 무작위로 힙 여러 개를 만들고 병합하며 비교한다.
    fn meld_against_std<Q: Meld<u32>>(mk: impl Fn() -> Q, seed: u64) {
        let mut rng = Rng(seed);
        let mut qs: Vec<Q> = (0..8).map(|_| mk()).collect();
        let mut ss: Vec<BinaryHeap<Reverse<u32>>> =
            (0..8).map(|_| BinaryHeap::new()).collect();
        for _ in 0..10_000 {
            let i = (rng.next() % 8) as usize;
            match rng.next() % 5 {
                0 | 1 => {
                    let x = (rng.next() % 500) as u32;
                    qs[i].push(x);
                    ss[i].push(Reverse(x));
                }
                2 => {
                    assert_eq!(qs[i].pop(), ss[i].pop().map(|r| r.0))
                }
                3 => {
                    let j = (rng.next() % 8) as usize;
                    if i != j {
                        let q = std::mem::replace(&mut qs[j], mk());
                        qs[i].meld(q);
                        let s = std::mem::take(&mut ss[j]);
                        ss[i].extend(s);
                    }
                }
                _ => assert_eq!(qs[i].peek(), ss[i].peek().map(|r| &r.0)),
            }
            assert_eq!(qs[i].len(), ss[i].len());
        }
    }

    #[test]
    fn dary_random() {
        against_std(dary::DaryHeap::<u32, 2>::new(), 1);
        against_std(dary::DaryHeap::<u32, 3>::new(), 2);
        against_std(dary::DaryHeap::<u32, 4>::new(), 3);
        against_std(dary::DaryHeap::<u32, 8>::new(), 4);
    }

    #[test]
    fn leftist_random() {
        against_std(leftist::LeftistHeap::new(), 5);
        meld_against_std(leftist::LeftistHeap::new, 6);
    }

    #[test]
    fn skew_random() {
        against_std(skew::SkewHeap::new(), 7);
        meld_against_std(skew::SkewHeap::new, 8);
    }

    #[test]
    fn pairing_random() {
        against_std(pairing::PairingHeap::new(), 9);
        meld_against_std(pairing::PairingHeap::new, 10);
    }

    #[test]
    fn dary_heapify_and_sort() {
        let mut rng = Rng(11);
        let v: Vec<u32> = (0..5000).map(|_| rng.next() as u32).collect();
        let mut h = dary::DaryHeap::<u32, 4>::from_vec(v.clone());
        let mut sorted = v;
        sorted.sort();
        let out: Vec<u32> = std::iter::from_fn(|| h.pop()).collect();
        assert_eq!(out, sorted);
    }

    #[test]
    fn empty_and_single() {
        let mut l = leftist::LeftistHeap::<i32>::new();
        assert_eq!(l.pop(), None);
        l.push(-1);
        assert_eq!(l.peek(), Some(&-1));
        let mut p = pairing::PairingHeap::<i32>::new();
        p.meld(pairing::PairingHeap::new());
        assert!(p.is_empty());
        let mut d = dary::DaryHeap::<i32, 5>::from_vec(vec![]);
        assert_eq!(d.pop(), None);
    }

    /// 깊은 구조도 스택 넘침 없이 만들고 버릴 수 있어야 한다.
    #[test]
    fn deep_structures_do_not_overflow() {
        let n = 200_000u32;
        let mut s = skew::SkewHeap::new();
        let mut l = leftist::LeftistHeap::new();
        let mut p = pairing::PairingHeap::new();
        for x in (0..n).rev() {
            s.push(x);
            l.push(x);
            p.push(x);
        }
        assert_eq!(s.pop(), Some(0));
        assert_eq!(l.pop(), Some(0));
        assert_eq!(p.pop(), Some(0));
        drop((s, l, p));
    }
}
