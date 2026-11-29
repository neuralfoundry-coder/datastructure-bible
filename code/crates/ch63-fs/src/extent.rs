//! 익스텐트 맵: 논리 블록 구간 → 물리 블록 구간.
//! ext4의 익스텐트 트리를 `BTreeMap`으로 흉내 낸다.
use std::collections::BTreeMap;

/// 익스텐트 하나: 논리 `[start, start+len)` → 물리 `[phys, phys+len)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub phys: u64,
    pub len: u64,
}

/// 논리 시작 블록을 키로 하는 서로 겹치지 않는 익스텐트 집합.
#[derive(Debug, Default, Clone)]
pub struct ExtentMap {
    map: BTreeMap<u64, Extent>,
}

impl ExtentMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// 익스텐트 개수(조각 수).
    pub fn count(&self) -> usize {
        self.map.len()
    }

    /// 논리 블록 `lb`의 물리 블록. O(log E).
    pub fn lookup(&self, lb: u64) -> Option<u64> {
        let (&s, e) = self.map.range(..=lb).next_back()?;
        (lb < s + e.len).then(|| e.phys + (lb - s))
    }

    /// `[start, start+len)`의 기존 매핑을 지운다(구멍 뚫기).
    /// 걸친 익스텐트는 잘라 양쪽을 남긴다. O(log E + 지운 수).
    pub fn punch(&mut self, start: u64, len: u64) {
        if len == 0 {
            return;
        }
        let end = start + len;
        // 시작 앞에서 걸쳐 들어오는 익스텐트를 먼저 자른다.
        if let Some((&s, &e)) = self.map.range(..start).next_back() {
            if s + e.len > start {
                self.map.insert(
                    s,
                    Extent {
                        phys: e.phys,
                        len: start - s,
                    },
                );
                if s + e.len > end {
                    let cut = end - s;
                    self.map.insert(
                        end,
                        Extent {
                            phys: e.phys + cut,
                            len: e.len - cut,
                        },
                    );
                }
            }
        }
        let inside: Vec<u64> =
            self.map.range(start..end).map(|(&s, _)| s).collect();
        for s in inside {
            let e = self.map.remove(&s).unwrap();
            if s + e.len > end {
                let cut = end - s;
                self.map.insert(
                    end,
                    Extent {
                        phys: e.phys + cut,
                        len: e.len - cut,
                    },
                );
            }
        }
    }

    /// 매핑을 넣는다(덮어쓰기). 논리·물리가 모두 이어지는 이웃과는
    /// 합친다. O(log E + 영향받는 수).
    pub fn map(&mut self, start: u64, phys: u64, len: u64) {
        if len == 0 {
            return;
        }
        self.punch(start, len);
        let (mut s, mut e) = (start, Extent { phys, len });
        if let Some((&ps, &pe)) = self.map.range(..s).next_back() {
            if ps + pe.len == s && pe.phys + pe.len == e.phys {
                self.map.remove(&ps);
                s = ps;
                e = Extent {
                    phys: pe.phys,
                    len: pe.len + e.len,
                };
            }
        }
        if let Some(&ne) = self.map.get(&(s + e.len)) {
            if e.phys + e.len == ne.phys {
                self.map.remove(&(s + e.len));
                e.len += ne.len;
            }
        }
        self.map.insert(s, e);
    }

    pub fn iter(&self) -> impl Iterator<Item = (u64, Extent)> + '_ {
        self.map.iter().map(|(&s, &e)| (s, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;

    #[test]
    fn merge_and_split() {
        let mut m = ExtentMap::new();
        m.map(0, 100, 10);
        m.map(10, 110, 5); // 물리로 이어짐: 합쳐진다.
        assert_eq!(m.count(), 1);
        assert_eq!(m.lookup(14), Some(114));
        m.map(5, 500, 2); // 가운데 덮어쓰기: 세 조각.
        assert_eq!(m.count(), 3);
        assert_eq!(m.lookup(4), Some(104));
        assert_eq!(m.lookup(6), Some(501));
        assert_eq!(m.lookup(7), Some(107));
        m.punch(0, 15);
        assert_eq!(m.count(), 0);
        assert_eq!(m.lookup(3), None);
    }

    #[test]
    fn random_against_block_map() {
        let mut r = Rng(23);
        for _ in 0..100 {
            let mut m = ExtentMap::new();
            let mut naive: HashMap<u64, u64> = HashMap::new();
            for _ in 0..200 {
                let s = r.below(500);
                let len = r.below(40);
                if r.below(4) == 0 {
                    m.punch(s, len);
                    for b in s..s + len {
                        naive.remove(&b);
                    }
                } else {
                    let p = r.below(10_000);
                    m.map(s, p, len);
                    for i in 0..len {
                        naive.insert(s + i, p + i);
                    }
                }
            }
            for b in 0..600 {
                assert_eq!(m.lookup(b), naive.get(&b).copied());
            }
            // 불변식: 겹치지 않고, 합칠 수 있는 이웃이 남지 않는다.
            let v: Vec<_> = m.iter().collect();
            for w in v.windows(2) {
                let ((s0, e0), (s1, e1)) = (w[0], w[1]);
                assert!(s0 + e0.len <= s1);
                assert!(
                    !(s0 + e0.len == s1 && e0.phys + e0.len == e1.phys)
                );
            }
        }
    }
}
