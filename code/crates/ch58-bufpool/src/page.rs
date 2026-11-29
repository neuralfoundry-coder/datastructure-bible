//! 슬롯 페이지: 앞에서 자라는 슬롯 배열, 뒤에서 자라는 레코드.
//!
//! 배치: [헤더 4B][슬롯 0][슬롯 1]... 빈 공간 ...[레코드들]
//! 헤더 = 슬롯 수(u16) + 빈 공간 끝(u16).
//! 슬롯 = 오프셋(u16) + 길이(u16). 길이 0xFFFF = 삭제된 슬롯.

/// 페이지 크기(바이트).
pub const PAGE_SIZE: usize = 4096;
const HDR: usize = 4;
const SLOT: usize = 4;
const DEAD: u16 = 0xFFFF;

/// 슬롯 번호. 레코드 식별자(RID)의 페이지 안 부분이다.
pub type SlotId = u16;

/// 고정 크기 바이트 배열 위의 슬롯 페이지.
pub struct SlottedPage {
    pub data: Box<[u8; PAGE_SIZE]>,
}

impl Default for SlottedPage {
    fn default() -> Self {
        Self::new()
    }
}

impl SlottedPage {
    /// 빈 페이지. 빈 공간 끝은 페이지 끝이다.
    pub fn new() -> Self {
        let mut p = SlottedPage {
            data: Box::new([0u8; PAGE_SIZE]),
        };
        p.set_free_end(PAGE_SIZE);
        p
    }

    fn u16_at(&self, i: usize) -> u16 {
        u16::from_le_bytes([self.data[i], self.data[i + 1]])
    }
    fn set_u16(&mut self, i: usize, v: u16) {
        self.data[i..i + 2].copy_from_slice(&v.to_le_bytes());
    }
    /// 슬롯 수.
    pub fn slot_count(&self) -> usize {
        self.u16_at(0) as usize
    }
    // 빈 공간 끝. 4096은 u16에 안 들어가므로 0을 4096으로 읽는다.
    fn free_end(&self) -> usize {
        match self.u16_at(2) {
            0 => PAGE_SIZE,
            v => v as usize,
        }
    }
    fn set_free_end(&mut self, v: usize) {
        self.set_u16(2, (v % PAGE_SIZE) as u16);
    }
    fn slot(&self, s: usize) -> (usize, u16) {
        let b = HDR + s * SLOT;
        (self.u16_at(b) as usize, self.u16_at(b + 2))
    }
    fn set_slot(&mut self, s: usize, off: usize, len: u16) {
        let b = HDR + s * SLOT;
        self.set_u16(b, off as u16);
        self.set_u16(b + 2, len);
    }

    /// 슬롯 배열 끝과 레코드 시작 사이의 연속 빈 공간.
    pub fn free_space(&self) -> usize {
        self.free_end() - (HDR + self.slot_count() * SLOT)
    }

    /// 레코드를 넣고 슬롯 번호를 돌려준다. 삭제된 슬롯을 재사용한다.
    /// 공간이 모자라면 압축을 한 번 시도한다. 시간 $O(S + |r|)$.
    pub fn insert(&mut self, rec: &[u8]) -> Option<SlotId> {
        if rec.len() >= DEAD as usize {
            return None;
        }
        let reuse =
            (0..self.slot_count()).find(|&s| self.slot(s).1 == DEAD);
        let need = rec.len() + if reuse.is_some() { 0 } else { SLOT };
        if self.free_space() < need {
            self.compact();
            if self.free_space() < need {
                return None;
            }
        }
        let s = match reuse {
            Some(s) => s,
            None => {
                let n = self.slot_count();
                self.set_u16(0, n as u16 + 1);
                n
            }
        };
        let off = self.free_end() - rec.len();
        self.data[off..off + rec.len()].copy_from_slice(rec);
        self.set_free_end(off);
        self.set_slot(s, off, rec.len() as u16);
        Some(s as SlotId)
    }

    /// 슬롯 번호로 레코드를 읽는다. 시간 $O(1)$.
    pub fn get(&self, s: SlotId) -> Option<&[u8]> {
        let s = s as usize;
        if s >= self.slot_count() {
            return None;
        }
        let (off, len) = self.slot(s);
        if len == DEAD {
            return None;
        }
        Some(&self.data[off..off + len as usize])
    }

    /// 레코드를 지운다. 슬롯 번호는 그대로 남아 다른 RID가 밀리지
    /// 않는다. 공간은 다음 압축에서 회수된다. 시간 $O(1)$.
    pub fn delete(&mut self, s: SlotId) -> bool {
        let s = s as usize;
        if s >= self.slot_count() || self.slot(s).1 == DEAD {
            return false;
        }
        self.set_slot(s, 0, DEAD);
        true
    }

    /// 살아 있는 레코드를 페이지 끝으로 모아 구멍을 없앤다.
    /// 슬롯 번호는 바뀌지 않고 오프셋만 바뀐다. 시간 $O(S + B)$.
    pub fn compact(&mut self) {
        let live: Vec<(usize, Vec<u8>)> = (0..self.slot_count())
            .filter_map(|s| self.get(s as SlotId).map(|r| (s, r.to_vec())))
            .collect();
        let mut end = PAGE_SIZE;
        for (s, r) in live {
            end -= r.len();
            self.data[end..end + r.len()].copy_from_slice(&r);
            self.set_slot(s, end, r.len() as u16);
        }
        self.set_free_end(end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;

    #[test]
    fn basic_and_reuse() {
        let mut p = SlottedPage::new();
        let a = p.insert(b"alpha").unwrap();
        let b = p.insert(b"bravo!").unwrap();
        assert_eq!(p.get(a), Some(&b"alpha"[..]));
        assert!(p.delete(a));
        assert!(!p.delete(a));
        assert_eq!(p.get(a), None);
        let c = p.insert(b"c").unwrap();
        assert_eq!(c, a, "삭제된 슬롯 재사용");
        assert_eq!(p.get(b), Some(&b"bravo!"[..]));
        assert_eq!(p.get(99), None);
    }

    #[test]
    fn fills_then_compacts() {
        let mut p = SlottedPage::new();
        let mut ids = vec![];
        while let Some(s) = p.insert(&[7u8; 100]) {
            ids.push(s);
        }
        assert_eq!(ids.len(), (PAGE_SIZE - HDR) / 104);
        for s in ids.iter().step_by(2) {
            p.delete(*s);
        }
        // 구멍은 연속 공간이 아니지만 압축 후 들어간다.
        assert!(p.insert(&[9u8; 300]).is_some());
        assert!(p.insert(&[0u8; PAGE_SIZE]).is_none());
    }

    #[test]
    fn random_vs_hashmap() {
        let mut rng = Rng::new(58);
        let mut p = SlottedPage::new();
        let mut m: HashMap<SlotId, Vec<u8>> = HashMap::new();
        for _ in 0..20_000 {
            if rng.below(3) > 0 || m.is_empty() {
                let len = rng.below(200) as usize;
                let r: Vec<u8> =
                    (0..len).map(|_| rng.next() as u8).collect();
                if let Some(s) = p.insert(&r) {
                    assert!(m.insert(s, r).is_none());
                }
            } else {
                let k = *m
                    .keys()
                    .nth(rng.below(m.len() as u64) as usize)
                    .unwrap();
                assert!(p.delete(k));
                m.remove(&k);
            }
            for (k, v) in &m {
                assert_eq!(p.get(*k), Some(&v[..]));
            }
        }
    }
}
