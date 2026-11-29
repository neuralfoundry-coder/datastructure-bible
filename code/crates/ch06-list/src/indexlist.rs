//! Vec 안에 노드를 두고 u32 인덱스로 잇는 이중 연결 리스트.
//! unsafe 없이 O(1) 임의 위치 삭제를 얻는다. LRU 캐시에 쓴다.
use std::collections::HashMap;
use std::hash::Hash;

const NIL: u32 = u32::MAX;

struct Slot<T> {
    val: Option<T>,
    prev: u32,
    next: u32,
}

/// 인덱스 기반 이중 연결 리스트. 삭제된 칸은 빈 칸 목록으로
/// 재사용한다.
pub struct IndexList<T> {
    slots: Vec<Slot<T>>,
    head: u32,
    tail: u32,
    free: u32,
    len: usize,
}

impl<T> Default for IndexList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> IndexList<T> {
    /// 빈 리스트.
    pub fn new() -> Self {
        IndexList {
            slots: Vec::new(),
            head: NIL,
            tail: NIL,
            free: NIL,
            len: 0,
        }
    }

    /// 길이.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 앞에 넣고 칸 번호를 돌려준다. O(1) 분할상환.
    pub fn push_front(&mut self, v: T) -> u32 {
        let i = if self.free != NIL {
            let i = self.free;
            self.free = self.slots[i as usize].next;
            self.slots[i as usize] = Slot {
                val: Some(v),
                prev: NIL,
                next: self.head,
            };
            i
        } else {
            self.slots.push(Slot {
                val: Some(v),
                prev: NIL,
                next: self.head,
            });
            (self.slots.len() - 1) as u32
        };
        if self.head != NIL {
            self.slots[self.head as usize].prev = i;
        } else {
            self.tail = i;
        }
        self.head = i;
        self.len += 1;
        i
    }

    /// 칸 `i`를 떼어 값을 돌려준다. 빈 칸이면 None. O(1).
    pub fn remove(&mut self, i: u32) -> Option<T> {
        let s = self.slots.get_mut(i as usize)?;
        let v = s.val.take()?;
        let (p, n) = (s.prev, s.next);
        s.next = self.free;
        self.free = i;
        if p != NIL {
            self.slots[p as usize].next = n;
        } else {
            self.head = n;
        }
        if n != NIL {
            self.slots[n as usize].prev = p;
        } else {
            self.tail = p;
        }
        self.len -= 1;
        Some(v)
    }

    /// 맨 뒤 칸 번호.
    pub fn back_index(&self) -> Option<u32> {
        (self.tail != NIL).then_some(self.tail)
    }

    /// 칸 `i`의 값.
    pub fn get(&self, i: u32) -> Option<&T> {
        self.slots.get(i as usize)?.val.as_ref()
    }

    /// 앞에서 뒤로 값 반복자.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.head;
        std::iter::from_fn(move || {
            if cur == NIL {
                return None;
            }
            let s = &self.slots[cur as usize];
            cur = s.next;
            s.val.as_ref()
        })
    }
}

/// 최근에 가장 적게 쓴 항목을 내보내는 LRU 캐시.
/// get과 put 모두 기대 O(1).
pub struct LruCache<K, V> {
    cap: usize,
    map: HashMap<K, u32>,
    order: IndexList<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// 용량 `cap`(1 이상)인 캐시.
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0);
        LruCache {
            cap,
            map: HashMap::new(),
            order: IndexList::new(),
        }
    }

    /// 값을 읽고 그 항목을 맨 앞(가장 최근)으로 옮긴다.
    pub fn get(&mut self, k: &K) -> Option<&V> {
        let i = *self.map.get(k)?;
        let kv = self.order.remove(i).unwrap();
        let j = self.order.push_front(kv);
        self.map.insert(k.clone(), j);
        self.order.get(j).map(|(_, v)| v)
    }

    /// 넣는다. 가득 차면 맨 뒤를 내보내고 그 키를 돌려준다.
    pub fn put(&mut self, k: K, v: V) -> Option<K> {
        if let Some(i) = self.map.remove(&k) {
            self.order.remove(i);
        }
        let mut evicted = None;
        if self.order.len() == self.cap {
            let t = self.order.back_index().unwrap();
            let (old, _) = self.order.remove(t).unwrap();
            self.map.remove(&old);
            evicted = Some(old);
        }
        let i = self.order.push_front((k.clone(), v));
        self.map.insert(k, i);
        evicted
    }

    /// 항목 수.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// 비었는지 여부.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn lru_basic() {
        let mut c = LruCache::new(2);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.put("b", 2), None);
        assert_eq!(c.get(&"a"), Some(&1)); // a가 최근
        assert_eq!(c.put("c", 3), Some("b"));
        assert_eq!(c.get(&"b"), None);
        assert_eq!(c.len(), 2);
    }

    /// 나이브 LRU: Vec에 최근 순서를 그대로 둔다(O(n)).
    struct Naive {
        cap: usize,
        v: Vec<(u64, u64)>,
    }

    impl Naive {
        fn get(&mut self, k: u64) -> Option<u64> {
            let i = self.v.iter().position(|e| e.0 == k)?;
            let e = self.v.remove(i);
            self.v.insert(0, e);
            Some(e.1)
        }
        fn put(&mut self, k: u64, val: u64) -> Option<u64> {
            if let Some(i) = self.v.iter().position(|e| e.0 == k) {
                self.v.remove(i);
            }
            let ev = if self.v.len() == self.cap {
                self.v.pop().map(|e| e.0)
            } else {
                None
            };
            self.v.insert(0, (k, val));
            ev
        }
    }

    #[test]
    fn lru_random_vs_naive() {
        let mut rng = XorShift(99);
        for cap in [1usize, 2, 7, 32] {
            let mut c = LruCache::new(cap);
            let mut n = Naive { cap, v: Vec::new() };
            for _ in 0..10_000 {
                let k = rng.below(40);
                if rng.below(2) == 0 {
                    assert_eq!(c.get(&k).copied(), n.get(k));
                } else {
                    let v = rng.next();
                    assert_eq!(c.put(k, v), n.put(k, v));
                }
                assert_eq!(c.len(), n.v.len());
            }
            let keys: Vec<u64> = c.order.iter().map(|e| e.0).collect();
            let want: Vec<u64> = n.v.iter().map(|e| e.0).collect();
            assert_eq!(keys, want);
        }
    }

    #[test]
    fn slots_are_reused() {
        let mut l = IndexList::new();
        let a = l.push_front(1);
        l.remove(a);
        let b = l.push_front(2);
        assert_eq!(a, b);
        assert_eq!(l.remove(99), None);
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), [2]);
    }
}
