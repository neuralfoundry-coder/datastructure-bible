//! 칼럼 청크와 존 맵: 청크마다 최솟값·최댓값을 적어 두고 건너뛴다.
use crate::bitpack::BitPacked;

/// 정수 칼럼 하나를 일정 크기 청크로 나눠 압축한 것.
/// 각 청크는 (최솟값 기준) 오프셋을 비트 패킹한다(frame of reference).
#[derive(Debug, Clone)]
pub struct IntColumn {
    chunks: Vec<Chunk>,
    chunk_rows: usize,
}

#[derive(Debug, Clone)]
struct Chunk {
    min: i64,
    max: i64,
    data: BitPacked,
}

/// 스캔 통계: 몇 청크를 열어 보았는가.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScanStats {
    pub chunks_read: usize,
    pub chunks_skipped: usize,
}

impl IntColumn {
    /// O(n). `chunk_rows`는 1 이상.
    pub fn build(values: &[i64], chunk_rows: usize) -> Self {
        assert!(chunk_rows > 0);
        let chunks = values
            .chunks(chunk_rows)
            .map(|c| {
                let min = *c.iter().min().unwrap();
                let max = *c.iter().max().unwrap();
                // 뺄셈은 i128로: i64 양 끝을 오가도 넘치지 않는다.
                let off: Vec<u64> = c
                    .iter()
                    .map(|&x| (x as i128 - min as i128) as u64)
                    .collect();
                Chunk {
                    min,
                    max,
                    data: BitPacked::pack_auto(&off),
                }
            })
            .collect();
        IntColumn { chunks, chunk_rows }
    }

    pub fn len(&self) -> usize {
        self.chunks.iter().map(|c| c.data.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    /// 압축된 데이터 크기(바이트, 청크 머리 16바이트 포함).
    pub fn size_bytes(&self) -> usize {
        self.chunks.iter().map(|c| 16 + c.data.size_bytes()).sum()
    }

    /// i번째 행. O(1).
    pub fn get(&self, i: usize) -> i64 {
        let c = &self.chunks[i / self.chunk_rows];
        (c.min as i128 + c.data.get(i % self.chunk_rows) as i128) as i64
    }

    /// `lo <= x <= hi`인 행의 합과 개수. 존 맵으로 청크를 건너뛴다.
    pub fn sum_between(
        &self,
        lo: i64,
        hi: i64,
    ) -> (i128, usize, ScanStats) {
        let mut st = ScanStats::default();
        let (mut sum, mut cnt) = (0i128, 0usize);
        for c in &self.chunks {
            if c.max < lo || c.min > hi {
                st.chunks_skipped += 1;
                continue;
            }
            st.chunks_read += 1;
            let all_in = lo <= c.min && c.max <= hi;
            for j in 0..c.data.len() {
                let x = c.min as i128 + c.data.get(j) as i128;
                if all_in || (lo as i128 <= x && x <= hi as i128) {
                    sum += x;
                    cnt += 1;
                }
            }
        }
        (sum, cnt, st)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn sorted_column_skips() {
        // 시간순으로 쌓인 칼럼: 존 맵이 거의 모든 청크를 건너뛴다.
        let v: Vec<i64> = (0..10_000).collect();
        let c = IntColumn::build(&v, 1000);
        let (s, n, st) = c.sum_between(2500, 2599);
        assert_eq!(n, 100);
        assert_eq!(s, (2500..2600).sum::<i64>() as i128);
        assert_eq!(st.chunks_read, 1);
        assert_eq!(st.chunks_skipped, 9);
        // 오프셋은 0..999 → 10비트. 8바이트 원본보다 훨씬 작다.
        assert!(c.size_bytes() * 5 < v.len() * 8);
    }

    #[test]
    fn extremes() {
        let v = vec![i64::MIN, i64::MAX, 0, -1];
        let c = IntColumn::build(&v, 3);
        for (i, &x) in v.iter().enumerate() {
            assert_eq!(c.get(i), x);
        }
        let (s, n, _) = c.sum_between(i64::MIN, i64::MAX);
        assert_eq!(n, 4);
        assert_eq!(s, v.iter().map(|&x| x as i128).sum::<i128>());
    }

    #[test]
    fn random_against_rows() {
        let mut r = Rng(5);
        for _ in 0..200 {
            let n = 1 + r.below(500) as usize;
            let base = r.next() as i64 >> 8;
            let v: Vec<i64> = (0..n)
                .map(|_| base.wrapping_add(r.below(1000) as i64))
                .collect();
            let c = IntColumn::build(&v, 1 + r.below(64) as usize);
            assert_eq!(c.len(), n);
            let lo = base.wrapping_add(r.below(1000) as i64);
            let hi = lo.wrapping_add(r.below(500) as i64);
            let want: Vec<i64> =
                v.iter().copied().filter(|&x| lo <= x && x <= hi).collect();
            let (s, k, _) = c.sum_between(lo, hi);
            assert_eq!(k, want.len());
            assert_eq!(s, want.iter().map(|&x| x as i128).sum::<i128>());
        }
    }
}
