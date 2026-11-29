//! 세대 아레나(generational arena).
//!
//! 원소를 Vec 칸에 두고, 바깥에는 (칸 번호, 세대) 쌍을 핸들로 준다.
//! 칸을 비우면 세대를 올리므로, 옛 핸들은 같은 칸에 새 원소가 들어와도
//! 세대가 맞지 않아 거부된다. 포인터의 "해제 후 사용"이 인덱스
//! 세계에서 "낡은 인덱스 사용"으로 바뀌는데, 이를 실행 중에 잡아낸다.

/// 아레나 원소를 가리키는 핸들. 복사해도 안전하다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle {
    slot: u32,
    gen: u32,
}

enum Slot<T> {
    Full {
        gen: u32,
        val: T,
    },
    /// 빈 칸: 다음 빈 칸 번호와, 다음에 줄 세대.
    Free {
        gen: u32,
        next: Option<u32>,
    },
}

/// 모든 연산 O(1)(insert는 상각 O(1)).
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    free: Option<u32>,
    len: usize,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    pub fn new() -> Self {
        Arena {
            slots: Vec::new(),
            free: None,
            len: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, val: T) -> Handle {
        self.len += 1;
        if let Some(i) = self.free {
            let s = &mut self.slots[i as usize];
            let Slot::Free { gen, next } = *s else {
                unreachable!("빈 목록에는 빈 칸만 있다")
            };
            self.free = next;
            *s = Slot::Full { gen, val };
            return Handle { slot: i, gen };
        }
        let i = u32::try_from(self.slots.len()).expect("칸 수 초과");
        self.slots.push(Slot::Full { gen: 0, val });
        Handle { slot: i, gen: 0 }
    }

    pub fn get(&self, h: Handle) -> Option<&T> {
        match self.slots.get(h.slot as usize)? {
            Slot::Full { gen, val } if *gen == h.gen => Some(val),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, h: Handle) -> Option<&mut T> {
        match self.slots.get_mut(h.slot as usize)? {
            Slot::Full { gen, val } if *gen == h.gen => Some(val),
            _ => None,
        }
    }

    /// 원소를 꺼낸다. 낡은 핸들이면 None(이중 해제가 무해해진다).
    pub fn remove(&mut self, h: Handle) -> Option<T> {
        let s = self.slots.get_mut(h.slot as usize)?;
        match s {
            Slot::Full { gen, .. } if *gen == h.gen => {}
            _ => return None,
        }
        // 세대가 한 바퀴 돌면 그 칸은 영원히 쉬게 한다(은퇴).
        // 그래야 2^32번 재사용 뒤 옛 핸들이 되살아나지 않는다.
        let next_gen = h.gen.checked_add(1);
        let old = std::mem::replace(
            s,
            Slot::Free {
                gen: next_gen.unwrap_or(u32::MAX),
                next: None,
            },
        );
        if next_gen.is_some() {
            if let Slot::Free { next, .. } = s {
                *next = self.free;
            }
            self.free = Some(h.slot);
        }
        self.len -= 1;
        match old {
            Slot::Full { val, .. } => Some(val),
            Slot::Free { .. } => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn stale_handle_is_rejected() {
        let mut a = Arena::new();
        let h1 = a.insert("첫째");
        assert_eq!(a.remove(h1), Some("첫째"));
        let h2 = a.insert("둘째"); // 같은 칸을 재사용한다
        assert_eq!(h1.slot, h2.slot);
        assert_eq!(a.get(h1), None); // 해제 후 사용 → 거부
        assert_eq!(a.remove(h1), None); // 이중 해제 → 무해
        assert_eq!(a.get(h2), Some(&"둘째"));
    }

    #[test]
    fn random_ops_vs_hashmap() {
        let mut a = Arena::new();
        let mut model: HashMap<Handle, u64> = HashMap::new();
        let mut dead: Vec<Handle> = Vec::new();
        let mut live: Vec<Handle> = Vec::new();
        let mut r = Lcg(12345);
        for step in 0..50_000u64 {
            match r.next(4) {
                0 | 1 => {
                    let h = a.insert(step);
                    assert!(model.insert(h, step).is_none());
                    live.push(h);
                }
                2 if !live.is_empty() => {
                    let i = r.next(live.len() as u64) as usize;
                    let h = live.swap_remove(i);
                    assert_eq!(a.remove(h), model.remove(&h));
                    dead.push(h);
                }
                _ => {
                    if let Some(&h) = dead.last() {
                        assert_eq!(a.get(h), None);
                    }
                    if !live.is_empty() {
                        let i = r.next(live.len() as u64) as usize;
                        let h = live[i];
                        *a.get_mut(h).unwrap() += 1;
                        *model.get_mut(&h).unwrap() += 1;
                    }
                }
            }
            assert_eq!(a.len(), model.len());
        }
        for (h, v) in &model {
            assert_eq!(a.get(*h), Some(v));
        }
    }

    #[test]
    fn generation_wraparound_retires_slot() {
        let mut a: Arena<u8> = Arena::new();
        let h = a.insert(1);
        // 세대를 끝까지 올린 상태를 직접 만든다.
        a.slots[0] = Slot::Full {
            gen: u32::MAX,
            val: 1,
        };
        let last = Handle {
            slot: 0,
            gen: u32::MAX,
        };
        assert_eq!(a.remove(last), Some(1));
        let h2 = a.insert(2);
        assert_ne!(h2.slot, 0, "은퇴한 칸은 재사용하지 않는다");
        assert_eq!(a.get(h), None);
        assert_eq!(a.get(Handle { slot: 99, gen: 0 }), None);
    }
}
