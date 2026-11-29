//! 카프카 로그 세그먼트와 희소 오프셋 색인 축소판.
//!
//! 파티션 로그는 추가 전용 바이트 배열을 세그먼트로 나눈다.
//! 세그먼트마다 시작 오프셋(base offset)이 있고, `.index`는
//! `interval` 바이트마다 (상대 오프셋, 파일 위치) 한 쌍만 적는
//! *희소* 색인이다. 찾기는 (1) 세그먼트 이분 탐색, (2) 색인 이분
//! 탐색, (3) 그 위치부터 짧게 선형 훑기의 세 단계다.

/// 레코드 하나: (오프셋, 내용).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// 파티션 안의 단조 증가 번호.
    pub offset: u64,
    /// 내용.
    pub payload: Vec<u8>,
}

#[derive(Debug)]
struct Segment {
    base: u64,
    log: Vec<u8>,
    index: Vec<(u32, u32)>,
    since_index: usize,
}

/// 파티션 로그.
#[derive(Debug)]
pub struct PartitionLog {
    segs: Vec<Segment>,
    seg_bytes: usize,
    interval: usize,
    next: u64,
    /// 마지막 읽기에서 선형으로 훑은 레코드 수.
    pub last_scan: usize,
}

impl PartitionLog {
    /// 세그먼트 크기와 색인 간격(바이트)을 정한다.
    pub fn new(seg_bytes: usize, interval: usize) -> Self {
        PartitionLog {
            segs: Vec::new(),
            seg_bytes: seg_bytes.max(16),
            interval: interval.max(1),
            next: 0,
            last_scan: 0,
        }
    }

    /// 다음에 부여할 오프셋.
    pub fn end_offset(&self) -> u64 {
        self.next
    }

    /// 세그먼트 수.
    pub fn segment_count(&self) -> usize {
        self.segs.len()
    }

    /// 덧붙이고 오프셋을 돌려준다. 분할 상환 O(레코드 크기).
    pub fn append(&mut self, payload: &[u8]) -> u64 {
        let roll = self
            .segs
            .last()
            .map_or(true, |s| s.log.len() >= self.seg_bytes);
        if roll {
            self.segs.push(Segment {
                base: self.next,
                log: Vec::new(),
                index: Vec::new(),
                since_index: usize::MAX,
            });
        }
        let s = self.segs.last_mut().unwrap();
        let pos = s.log.len() as u32;
        if s.since_index >= self.interval {
            s.index.push(((self.next - s.base) as u32, pos));
            s.since_index = 0;
        }
        // 레코드 형식: [오프셋 8][길이 4][내용]
        s.log.extend_from_slice(&self.next.to_le_bytes());
        s.log
            .extend_from_slice(&(payload.len() as u32).to_le_bytes());
        s.log.extend_from_slice(payload);
        s.since_index += 12 + payload.len();
        self.next += 1;
        self.next - 1
    }

    /// 보존 기한이 지난 앞쪽 세그먼트를 통째로 버린다.
    /// 지운 레코드를 하나씩 찾을 필요가 없어 O(1)에 가깝다.
    pub fn truncate_before(&mut self, offset: u64) {
        while self.segs.len() > 1 && self.segs[1].base <= offset {
            self.segs.remove(0);
        }
    }

    /// `offset` 레코드를 찾는다.
    /// O(log S + log I + interval/레코드 크기).
    pub fn read(&mut self, offset: u64) -> Option<Record> {
        self.last_scan = 0;
        if offset >= self.next {
            return None;
        }
        let si = self.segs.partition_point(|s| s.base <= offset);
        let s = self.segs.get(si.checked_sub(1)?)?;
        let rel = (offset - s.base) as u32;
        let ii = s.index.partition_point(|e| e.0 <= rel);
        let mut p = if ii == 0 {
            0
        } else {
            s.index[ii - 1].1 as usize
        };
        while p < s.log.len() {
            let mut b8 = [0u8; 8];
            b8.copy_from_slice(&s.log[p..p + 8]);
            let off = u64::from_le_bytes(b8);
            let mut b4 = [0u8; 4];
            b4.copy_from_slice(&s.log[p + 8..p + 12]);
            let len = u32::from_le_bytes(b4) as usize;
            self.last_scan += 1;
            if off == offset {
                let payload = s.log[p + 12..p + 12 + len].to_vec();
                return Some(Record { offset, payload });
            }
            p += 12 + len;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_and_out_of_range() {
        let mut l = PartitionLog::new(256, 64);
        assert_eq!(l.read(0), None);
        l.append(b"a");
        assert_eq!(l.read(1), None);
        assert_eq!(l.read(0).unwrap().payload, b"a");
    }

    #[test]
    fn random_vs_vec_and_short_scan() {
        let mut r = Rng::new(9092);
        let mut l = PartitionLog::new(4096, 256);
        let mut v: Vec<Vec<u8>> = Vec::new();
        for _ in 0..5000 {
            let p = vec![r.below(256) as u8; r.below(40) as usize];
            assert_eq!(l.append(&p), v.len() as u64);
            v.push(p);
        }
        assert!(l.segment_count() > 10);
        let mut worst = 0;
        for _ in 0..3000 {
            let o = r.below(v.len() as u64);
            let rec = l.read(o).unwrap();
            assert_eq!(rec.payload, v[o as usize]);
            worst = worst.max(l.last_scan);
        }
        // 색인 간격 256바이트, 레코드 최소 12바이트 → 22개 이하.
        assert!(worst <= 23, "worst = {worst}");
        l.truncate_before(2500);
        assert_eq!(l.read(0), None);
        assert_eq!(l.read(4999).unwrap().payload, v[4999]);
    }
}
