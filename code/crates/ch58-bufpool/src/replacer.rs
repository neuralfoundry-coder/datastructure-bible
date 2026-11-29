//! 버퍼 교체 정책. 프레임 번호(0..n)만 다룬다.

/// 버퍼 풀이 쓰는 교체 정책.
pub trait Replacer {
    /// 프레임이 방금 쓰였다.
    fn access(&mut self, f: usize);
    /// 고정 수가 0이 되면 true(쫓아낼 수 있음), 고정되면 false.
    fn set_evictable(&mut self, f: usize, yes: bool);
    /// 쫓아낼 프레임을 고르고 정책에서 뺀다.
    fn evict(&mut self) -> Option<usize>;
}

const NIL: usize = usize::MAX;

/// LRU: 쫓아낼 수 있는 프레임을 최근 사용 순서의 이중 연결
/// 리스트로 둔다. 배열 색인을 포인터로 쓴다. 모든 연산 $O(1)$.
pub struct Lru {
    prev: Vec<usize>,
    next: Vec<usize>,
    inlist: Vec<bool>,
    evictable: Vec<bool>,
    head: usize, // 가장 오래전 사용
    tail: usize, // 가장 최근 사용
}

impl Lru {
    pub fn new(n: usize) -> Self {
        Lru {
            prev: vec![NIL; n],
            next: vec![NIL; n],
            inlist: vec![false; n],
            evictable: vec![false; n],
            head: NIL,
            tail: NIL,
        }
    }
    fn unlink(&mut self, f: usize) {
        if !self.inlist[f] {
            return;
        }
        let (p, n) = (self.prev[f], self.next[f]);
        if p == NIL {
            self.head = n;
        } else {
            self.next[p] = n;
        }
        if n == NIL {
            self.tail = p;
        } else {
            self.prev[n] = p;
        }
        self.inlist[f] = false;
    }
    fn push_back(&mut self, f: usize) {
        self.prev[f] = self.tail;
        self.next[f] = NIL;
        if self.tail == NIL {
            self.head = f;
        } else {
            self.next[self.tail] = f;
        }
        self.tail = f;
        self.inlist[f] = true;
    }
}

impl Replacer for Lru {
    fn access(&mut self, f: usize) {
        self.unlink(f);
        self.push_back(f);
    }
    fn set_evictable(&mut self, f: usize, yes: bool) {
        self.evictable[f] = yes;
        if !self.inlist[f] {
            self.push_back(f);
        }
    }
    fn evict(&mut self) -> Option<usize> {
        let mut f = self.head;
        while f != NIL && !self.evictable[f] {
            f = self.next[f];
        }
        if f == NIL {
            return None;
        }
        self.unlink(f);
        self.evictable[f] = false;
        Some(f)
    }
}

/// CLOCK(두 번째 기회): 프레임을 원형으로 놓고 참조 비트를 둔다.
/// 바늘이 지나가며 참조 비트가 1이면 0으로 내리고 넘어가고,
/// 0이면 그 프레임을 쫓아낸다. 접근은 비트 하나만 켠다.
pub struct Clock {
    refbit: Vec<bool>,
    evictable: Vec<bool>,
    hand: usize,
}

impl Clock {
    pub fn new(n: usize) -> Self {
        Clock {
            refbit: vec![false; n],
            evictable: vec![false; n],
            hand: 0,
        }
    }
}

impl Replacer for Clock {
    fn access(&mut self, f: usize) {
        self.refbit[f] = true;
    }
    fn set_evictable(&mut self, f: usize, yes: bool) {
        self.evictable[f] = yes;
    }
    /// 최악 바늘 두 바퀴, 즉 $O(n)$. 분할 상환은 접근당 $O(1)$.
    fn evict(&mut self) -> Option<usize> {
        let n = self.refbit.len();
        for _ in 0..2 * n {
            let f = self.hand;
            self.hand = (self.hand + 1) % n;
            if !self.evictable[f] {
                continue;
            }
            if self.refbit[f] {
                self.refbit[f] = false;
            } else {
                self.evictable[f] = false;
                return Some(f);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn lru_order() {
        let mut r = Lru::new(3);
        for f in 0..3 {
            r.access(f);
            r.set_evictable(f, true);
        }
        r.access(0);
        assert_eq!(r.evict(), Some(1));
        r.set_evictable(2, false);
        assert_eq!(r.evict(), Some(0));
        assert_eq!(r.evict(), None);
    }

    #[test]
    fn clock_second_chance() {
        let mut c = Clock::new(3);
        for f in 0..3 {
            c.set_evictable(f, true);
        }
        c.access(0);
        c.access(2);
        // 0은 비트를 잃고 넘어가고, 1이 쫓겨난다.
        assert_eq!(c.evict(), Some(1));
        // 바늘은 2에 있고, 2는 비트를 잃고 0이 쫓겨난다.
        assert_eq!(c.evict(), Some(0));
    }

    // 나이브 LRU: 마지막 사용 시각이 가장 작은 쫓아낼 수 있는 프레임.
    #[test]
    fn lru_vs_naive() {
        let n = 16;
        let mut rng = Rng::new(7);
        let mut r = Lru::new(n);
        let mut t = vec![0u64; n];
        let mut ev = vec![false; n];
        let mut known = vec![false; n];
        for step in 1..50_000u64 {
            let f = rng.below(n as u64) as usize;
            match rng.below(3) {
                0 => {
                    r.access(f);
                    t[f] = step;
                    known[f] = true;
                }
                1 => {
                    let y = rng.below(2) == 0;
                    if !known[f] {
                        r.access(f);
                        t[f] = step;
                        known[f] = true;
                    }
                    r.set_evictable(f, y);
                    ev[f] = y;
                }
                _ => {
                    let want = (0..n)
                        .filter(|&g| ev[g] && known[g])
                        .min_by_key(|&g| t[g]);
                    assert_eq!(r.evict(), want);
                    if let Some(g) = want {
                        ev[g] = false;
                        known[g] = false;
                    }
                }
            }
        }
    }
}
