//! 카프카식 세그먼트 로그: 덧붙이기 전용, 오프셋으로 읽기,
//! 희소 색인, 시간 보존과 키 압축(compaction).
use std::collections::HashMap;

/// 로그 레코드.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub offset: u64,
    pub key: Option<Vec<u8>>,
    /// `None`은 무덤돌(tombstone): 키 압축 때 키를 지운다.
    pub value: Option<Vec<u8>>,
}

/// 세그먼트: 기준 오프셋부터 이어지는 레코드 묶음.
/// 실제 카프카는 `.log` 파일과 `.index` 파일이다.
#[derive(Debug, Clone)]
struct Segment {
    base: u64,
    /// 직렬화된 레코드 바이트(파일 내용을 흉내 낸다).
    data: Vec<u8>,
    /// 희소 색인: (오프셋, 바이트 위치), `index_every`바이트마다.
    index: Vec<(u64, usize)>,
    last_indexed_pos: usize,
    next: u64,
}

#[derive(Debug, Clone)]
pub struct Log {
    segments: Vec<Segment>,
    segment_bytes: usize,
    index_every: usize,
}

fn put_bytes(out: &mut Vec<u8>, b: &Option<Vec<u8>>) {
    match b {
        None => out.extend_from_slice(&u32::MAX.to_le_bytes()),
        Some(b) => {
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(b);
        }
    }
}

fn get_u32(d: &[u8], p: &mut usize) -> Option<u32> {
    let s = d.get(*p..*p + 4)?;
    *p += 4;
    Some(u32::from_le_bytes(s.try_into().ok()?))
}

fn get_bytes(d: &[u8], p: &mut usize) -> Option<Option<Vec<u8>>> {
    let n = get_u32(d, p)?;
    if n == u32::MAX {
        return Some(None);
    }
    let s = d.get(*p..p.checked_add(n as usize)?)?;
    *p += n as usize;
    Some(Some(s.to_vec()))
}

/// 위치 `p`의 레코드 하나를 읽는다: [오프셋 8][키][값].
fn read_at(d: &[u8], p: &mut usize) -> Option<Record> {
    let off = u64::from_le_bytes(d.get(*p..*p + 8)?.try_into().ok()?);
    *p += 8;
    let key = get_bytes(d, p)?;
    let value = get_bytes(d, p)?;
    Some(Record {
        offset: off,
        key,
        value,
    })
}

impl Segment {
    fn new(base: u64) -> Self {
        Segment {
            base,
            data: Vec::new(),
            index: Vec::new(),
            last_indexed_pos: 0,
            next: base,
        }
    }

    fn append(&mut self, r: &Record, every: usize) {
        let pos = self.data.len();
        if self.index.is_empty() || pos - self.last_indexed_pos >= every {
            self.index.push((r.offset, pos));
            self.last_indexed_pos = pos;
        }
        self.data.extend_from_slice(&r.offset.to_le_bytes());
        put_bytes(&mut self.data, &r.key);
        put_bytes(&mut self.data, &r.value);
        self.next = r.offset + 1;
    }

    /// 희소 색인 이진 탐색 후 순차 스캔. O(log I + 색인 간격).
    fn find(&self, off: u64) -> Option<Record> {
        let i = self.index.partition_point(|&(o, _)| o <= off);
        let mut p = self.index.get(i.checked_sub(1)?)?.1;
        while p < self.data.len() {
            let r = read_at(&self.data, &mut p)?;
            if r.offset >= off {
                return (r.offset == off).then_some(r);
            }
        }
        None
    }

    fn records(&self) -> Vec<Record> {
        let mut p = 0;
        let mut out = Vec::new();
        while let Some(r) = read_at(&self.data, &mut p) {
            out.push(r);
        }
        out
    }
}

impl Log {
    pub fn new(segment_bytes: usize, index_every: usize) -> Self {
        Log {
            segments: vec![Segment::new(0)],
            segment_bytes,
            index_every: index_every.max(1),
        }
    }

    /// 다음에 받을 오프셋(로그 끝).
    pub fn end_offset(&self) -> u64 {
        self.segments.last().unwrap().next
    }

    /// 가장 오래된 남은 오프셋.
    pub fn start_offset(&self) -> u64 {
        self.segments[0].base
    }

    pub fn segment_count(&self) -> usize {
        self.segments.len()
    }

    /// 덧붙이고 오프셋을 돌려준다. 분할 상환 O(레코드 크기).
    pub fn append(
        &mut self,
        key: Option<Vec<u8>>,
        value: Option<Vec<u8>>,
    ) -> u64 {
        let off = self.end_offset();
        if self.segments.last().unwrap().data.len() >= self.segment_bytes {
            // 활성 세그먼트가 찼다: 굴려서(roll) 새 세그먼트를 연다.
            self.segments.push(Segment::new(off));
        }
        let r = Record {
            offset: off,
            key,
            value,
        };
        let every = self.index_every;
        self.segments.last_mut().unwrap().append(&r, every);
        off
    }

    /// 오프셋으로 읽는다. 세그먼트 이진 탐색 + 세그먼트 안 탐색.
    pub fn read(&self, off: u64) -> Option<Record> {
        let i = self.segments.partition_point(|s| s.base <= off);
        self.segments.get(i.checked_sub(1)?)?.find(off)
    }

    /// `from`부터 최대 `max`개를 차례로 읽는다(소비자 폴링).
    pub fn poll(&self, from: u64, max: usize) -> Vec<Record> {
        let from = from.max(self.start_offset());
        let mut out = Vec::new();
        for s in &self.segments {
            if s.next <= from {
                continue;
            }
            for r in s.records() {
                if r.offset >= from && out.len() < max {
                    out.push(r);
                }
            }
        }
        out
    }

    /// 보존: 가장 오래된 닫힌 세그먼트들을 지워 `keep`개만 남긴다.
    /// 파일을 통째로 지우므로 O(지운 세그먼트 수).
    pub fn retain_segments(&mut self, keep: usize) {
        let keep = keep.max(1);
        if self.segments.len() > keep {
            self.segments.drain(..self.segments.len() - keep);
        }
    }

    /// 키 압축: 닫힌 세그먼트에서 키마다 마지막 레코드만 남기고,
    /// 무덤돌은 지운다. 오프셋은 바뀌지 않는다(구멍이 생긴다).
    pub fn compact(&mut self) {
        let n = self.segments.len();
        let mut last: HashMap<Vec<u8>, u64> = HashMap::new();
        for s in &self.segments {
            for r in s.records() {
                if let Some(k) = r.key {
                    last.insert(k, r.offset);
                }
            }
        }
        for s in &mut self.segments[..n - 1] {
            let mut ns = Segment::new(s.base);
            for r in s.records() {
                let keep = match &r.key {
                    None => true,
                    Some(k) => last[k] == r.offset && r.value.is_some(),
                };
                if keep {
                    ns.append(&r, self.index_every);
                }
            }
            ns.next = s.next;
            *s = ns;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn b(s: &str) -> Option<Vec<u8>> {
        Some(s.as_bytes().to_vec())
    }

    #[test]
    fn append_read_roll() {
        let mut log = Log::new(100, 30);
        for i in 0..50 {
            assert_eq!(log.append(b("k"), b(&format!("v{i}"))), i);
        }
        assert!(log.segment_count() > 5);
        for i in 0..50 {
            assert_eq!(log.read(i).unwrap().value, b(&format!("v{i}")));
        }
        assert_eq!(log.read(50), None);
        assert_eq!(log.poll(48, 10).len(), 2);
        log.retain_segments(2);
        assert!(log.start_offset() > 0);
        assert_eq!(log.read(0), None);
        assert_eq!(log.read(49).unwrap().offset, 49);
    }

    #[test]
    fn compaction_keeps_latest_per_key() {
        let mut log = Log::new(64, 16);
        log.append(b("a"), b("1"));
        log.append(b("b"), b("1"));
        log.append(b("a"), b("2"));
        log.append(b("b"), None); // 무덤돌
        log.append(None, b("x"));
        for _ in 0..10 {
            log.append(b("c"), b("filler"));
        }
        log.compact();
        let all = log.poll(0, 100);
        let keys: Vec<_> = all.iter().map(|r| r.key.clone()).collect();
        assert!(!keys.contains(&b("b")));
        assert_eq!(keys.iter().filter(|k| **k == b("a")).count(), 1);
        assert_eq!(log.read(2).unwrap().value, b("2"));
        assert_eq!(log.read(0), None); // 지워진 오프셋은 구멍.
        assert!(all.windows(2).all(|w| w[0].offset < w[1].offset));
    }

    #[test]
    fn random_against_vec() {
        let mut r = Rng(9);
        for _ in 0..50 {
            let mut log = Log::new(
                1 + r.below(200) as usize,
                1 + r.below(64) as usize,
            );
            let mut model: Vec<Vec<u8>> = Vec::new();
            for _ in 0..r.below(400) {
                let v: Vec<u8> =
                    (0..r.below(20)).map(|_| r.next() as u8).collect();
                let off = log.append(None, Some(v.clone()));
                assert_eq!(off as usize, model.len());
                model.push(v);
            }
            for _ in 0..100 {
                let i = r.below(model.len() as u64 + 3);
                let got = log.read(i).and_then(|x| x.value);
                assert_eq!(got.as_ref(), model.get(i as usize));
            }
            let from = r.below(model.len() as u64 + 1);
            let got: Vec<Vec<u8>> = log
                .poll(from, usize::MAX)
                .into_iter()
                .map(|x| x.value.unwrap())
                .collect();
            assert_eq!(got, model[from as usize..].to_vec());
        }
    }
}
