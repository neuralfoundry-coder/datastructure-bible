//! 인덱스 아레나: 노드를 Vec에 두고 포인터 대신 인덱스로 잇는다.
//! 세대(generation) 번호로 해제 후 재사용된 칸을 잘못 쓰는 일을
//! 잡아낸다(ABA 방지).

/// 아레나 안 원소를 가리키는 핸들.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle {
    index: u32,
    generation: u32,
}

enum Slot<T> {
    Occupied {
        generation: u32,
        value: T,
    },
    Free {
        generation: u32,
        next_free: Option<u32>,
    },
}

/// 세대 번호가 붙은 슬롯 아레나.
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    free_head: Option<u32>,
    len: usize,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    /// 빈 아레나. O(1).
    pub fn new() -> Self {
        Arena {
            slots: Vec::new(),
            free_head: None,
            len: 0,
        }
    }

    /// 살아 있는 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 값을 넣고 핸들을 받는다. O(1) 분할상환.
    pub fn insert(&mut self, value: T) -> Handle {
        self.len += 1;
        if let Some(i) = self.free_head {
            let slot = &mut self.slots[i as usize];
            let (generation, next) = match slot {
                Slot::Free {
                    generation,
                    next_free,
                } => (*generation, *next_free),
                Slot::Occupied { .. } => unreachable!(),
            };
            self.free_head = next;
            *slot = Slot::Occupied { generation, value };
            Handle {
                index: i,
                generation,
            }
        } else {
            let i = self.slots.len() as u32;
            self.slots.push(Slot::Occupied {
                generation: 0,
                value,
            });
            Handle {
                index: i,
                generation: 0,
            }
        }
    }

    /// 핸들이 가리키는 값을 지운다. 낡은 핸들이면 None. O(1).
    pub fn remove(&mut self, h: Handle) -> Option<T> {
        let slot = self.slots.get_mut(h.index as usize)?;
        match slot {
            Slot::Occupied { generation, .. }
                if *generation == h.generation => {}
            _ => return None,
        }
        let freed = Slot::Free {
            generation: h.generation.wrapping_add(1),
            next_free: self.free_head,
        };
        let old = std::mem::replace(slot, freed);
        self.free_head = Some(h.index);
        self.len -= 1;
        match old {
            Slot::Occupied { value, .. } => Some(value),
            Slot::Free { .. } => unreachable!(),
        }
    }

    /// 공유 접근. 낡은 핸들이면 None. O(1).
    pub fn get(&self, h: Handle) -> Option<&T> {
        match self.slots.get(h.index as usize)? {
            Slot::Occupied { generation, value }
                if *generation == h.generation =>
            {
                Some(value)
            }
            _ => None,
        }
    }

    /// 가변 접근. 낡은 핸들이면 None. O(1).
    pub fn get_mut(&mut self, h: Handle) -> Option<&mut T> {
        match self.slots.get_mut(h.index as usize)? {
            Slot::Occupied { generation, value }
                if *generation == h.generation =>
            {
                Some(value)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::HashMap;

    #[test]
    fn stale_handle_is_rejected() {
        let mut a = Arena::new();
        let h1 = a.insert("first");
        assert_eq!(a.remove(h1), Some("first"));
        let h2 = a.insert("second"); // 같은 칸 재사용
        assert_eq!(h1.index, h2.index);
        assert_eq!(a.get(h1), None);
        assert_eq!(a.get(h2), Some(&"second"));
        assert_eq!(a.remove(h1), None);
    }

    #[test]
    fn random_ops_match_hashmap() {
        let mut rng = XorShift(12345);
        let mut a = Arena::new();
        let mut model: HashMap<Handle, u64> = HashMap::new();
        let mut handles: Vec<Handle> = Vec::new();
        for _ in 0..20_000 {
            let op = rng.below(4);
            if op < 2 || handles.is_empty() {
                let v = rng.next();
                let h = a.insert(v);
                model.insert(h, v);
                handles.push(h);
            } else {
                let i = rng.below(handles.len() as u64) as usize;
                let h = handles[i];
                if op == 2 {
                    assert_eq!(a.remove(h), model.remove(&h));
                } else if let Some(x) = a.get_mut(h) {
                    *x ^= 1;
                    *model.get_mut(&h).unwrap() ^= 1;
                }
                assert_eq!(a.get(h), model.get(&h));
            }
            assert_eq!(a.len(), model.len());
        }
    }
}
