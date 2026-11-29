//! 쿼션트 필터(Bender 외 2012). 지문을 몫과 나머지로 쪼갠다.

use crate::hash::hash_with_seed;
use std::hash::Hash;
use std::marker::PhantomData;

/// 슬롯 하나: 나머지와 메타데이터 비트 세 개.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Slot {
    rem: u16,
    /// 이 칸을 정위치(canonical slot)로 하는 원소가 있는가.
    occupied: bool,
    /// 이 칸의 나머지가 바로 앞 칸과 같은 런(run)에 속하는가.
    continuation: bool,
    /// 이 칸의 나머지가 정위치에서 밀려나 있는가.
    shifted: bool,
}

impl Slot {
    fn is_empty(&self) -> bool {
        !self.occupied && !self.continuation && !self.shifted
    }
}

/// 2^q 슬롯, r 비트 나머지(1..=16)의 쿼션트 필터.
///
/// 지문 f = (몫 q 비트, 나머지 r 비트). 같은 몫의 나머지들은
/// 정렬된 "런"으로 연속 저장되고, 런들은 선형 탐사처럼 밀린다.
/// - `contains`, `insert`: 기대 O(1)(클러스터 길이에 비례)
/// - 지문 수준에서는 정확한 집합이다: 지문이 같으면 같다고 답한다.
#[derive(Clone, Debug)]
pub struct QuotientFilter<T: ?Sized> {
    slots: Vec<Slot>,
    q: u32,
    r: u32,
    seed: u64,
    len: usize,
    _t: PhantomData<fn(&T)>,
}

impl<T: Hash + ?Sized> QuotientFilter<T> {
    /// 몫 비트 q, 나머지 비트 r.
    pub fn new(q: u32, r: u32, seed: u64) -> Self {
        assert!((1..=24).contains(&q) && (1..=16).contains(&r));
        QuotientFilter {
            slots: vec![Slot::default(); 1 << q],
            q,
            r,
            seed,
            len: 0,
            _t: PhantomData,
        }
    }

    /// 원소의 (몫, 나머지). 테스트에서 정확성 비교에 쓴다.
    pub fn fingerprint(&self, item: &T) -> (usize, u16) {
        let h = hash_with_seed(item, self.seed);
        let fq = (h >> (64 - self.q)) as usize;
        let fr = (h & ((1u64 << self.r) - 1)) as u16;
        (fq, fr)
    }

    fn inc(&self, i: usize) -> usize {
        (i + 1) & (self.slots.len() - 1)
    }

    fn dec(&self, i: usize) -> usize {
        i.wrapping_sub(1) & (self.slots.len() - 1)
    }

    /// 몫 fq 의 런이 시작하는 칸. occupied[fq] 가 켜져 있어야 한다.
    fn run_start(&self, fq: usize) -> usize {
        // 1) 클러스터 시작까지 뒤로 간다.
        let mut b = fq;
        while self.slots[b].shifted {
            b = self.dec(b);
        }
        // 2) 앞으로 가며 occupied 칸 하나에 런 하나씩 짝짓는다.
        let mut s = b;
        while b != fq {
            loop {
                s = self.inc(s);
                if !self.slots[s].continuation {
                    break;
                }
            }
            loop {
                b = self.inc(b);
                if self.slots[b].occupied {
                    break;
                }
            }
        }
        s
    }

    /// 아마 있으면 true.
    pub fn contains(&self, item: &T) -> bool {
        let (fq, fr) = self.fingerprint(item);
        if !self.slots[fq].occupied {
            return false;
        }
        let mut s = self.run_start(fq);
        loop {
            let rem = self.slots[s].rem;
            if rem == fr {
                return true;
            }
            if rem > fr {
                return false; // 런은 정렬돼 있다
            }
            s = self.inc(s);
            if !self.slots[s].continuation {
                return false;
            }
        }
    }

    /// 넣는다. 새로 들어가면 true, 같은 지문이 있었으면 false.
    /// 가득 차 있으면 패닉한다.
    pub fn insert(&mut self, item: &T) -> bool {
        let (fq, fr) = self.fingerprint(item);
        if self.slots[fq].is_empty() {
            self.slots[fq] = Slot {
                rem: fr,
                occupied: true,
                ..Slot::default()
            };
            self.len += 1;
            return true;
        }
        assert!(self.len < self.slots.len(), "쿼션트 필터가 가득 찼다");
        let had_run = self.slots[fq].occupied;
        self.slots[fq].occupied = true;
        let start = self.run_start(fq);
        let mut pos = start;
        let mut cont = false;
        if had_run {
            // 런 안에서 정렬 위치를 찾는다.
            loop {
                let rem = self.slots[pos].rem;
                if rem == fr {
                    return false;
                }
                if rem > fr {
                    break;
                }
                pos = self.inc(pos);
                if !self.slots[pos].continuation {
                    break;
                }
            }
            if pos == start {
                // 새 원소가 런의 머리가 된다. 옛 머리는 이어짐 표시.
                self.slots[start].continuation = true;
            } else {
                cont = true;
            }
        }
        // pos 에 끼워 넣고 뒤를 한 칸씩 민다(빈 칸이 나올 때까지).
        let mut carry = (fr, cont, pos != fq);
        let mut i = pos;
        loop {
            let old = self.slots[i];
            let was_empty = old.is_empty();
            self.slots[i].rem = carry.0;
            self.slots[i].continuation = carry.1;
            self.slots[i].shifted = carry.2;
            if was_empty {
                break;
            }
            carry = (old.rem, old.continuation, true);
            i = self.inc(i);
        }
        self.len += 1;
        true
    }

    /// 저장된 지문 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비어 있으면 true.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
