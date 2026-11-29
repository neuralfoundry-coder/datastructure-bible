//! 정렬 문자열 테이블(SSTable): 한 번 쓰면 바뀌지 않는 정렬 런.
use crate::bloom::Bloom;
use std::hash::Hash;

/// 값 또는 묘비(tombstone, `None`).
pub type Entry<K, V> = (K, Option<V>);

pub struct SsTable<K, V> {
    /// 실제 파일에서는 압축된 데이터 블록들이다.
    pub entries: Vec<Entry<K, V>>,
    /// 희소 색인: 블록마다 첫 키.
    index: Vec<K>,
    block: usize,
    bloom: Bloom,
}

impl<K: Ord + Clone + Hash, V: Clone> SsTable<K, V> {
    /// 정렬되고 키가 겹치지 않는 항목으로 만든다.
    pub fn build(entries: Vec<Entry<K, V>>, block: usize) -> Self {
        debug_assert!(entries.windows(2).all(|w| w[0].0 < w[1].0));
        let mut bloom = Bloom::new(entries.len(), 10);
        for (k, _) in &entries {
            bloom.insert(k);
        }
        let index = entries.chunks(block).map(|c| c[0].0.clone()).collect();
        SsTable {
            entries,
            index,
            block,
            bloom,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn min_key(&self) -> Option<&K> {
        self.entries.first().map(|e| &e.0)
    }
    pub fn max_key(&self) -> Option<&K> {
        self.entries.last().map(|e| &e.0)
    }

    /// 점 조회. 블룸 필터 → 희소 색인 이진 탐색 → 블록 하나 읽기.
    /// `Some(None)`은 묘비를 찾았다는 뜻이다. `reads`에 블록 읽기를
    /// 더한다. 시간 $O(log(n slash B) + log B)$, 블록 읽기 최대 1회.
    pub fn get(&self, k: &K, reads: &mut u64) -> Option<Option<V>> {
        if !self.bloom.may_contain(k) {
            return None;
        }
        let b = self.index.partition_point(|f| f <= k);
        if b == 0 {
            return None;
        }
        *reads += 1;
        let lo = (b - 1) * self.block;
        let hi = (lo + self.block).min(self.entries.len());
        let blk = &self.entries[lo..hi];
        blk.binary_search_by(|e| e.0.cmp(k))
            .ok()
            .map(|i| blk[i].1.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_and_tombstone() {
        let e: Vec<Entry<u32, u32>> = (0..100)
            .map(|i| (i * 2, if i % 10 == 0 { None } else { Some(i) }))
            .collect();
        let t = SsTable::build(e, 16);
        let mut r = 0;
        assert_eq!(t.get(&4, &mut r), Some(Some(2)));
        assert_eq!(t.get(&20, &mut r), Some(None));
        assert_eq!(t.get(&5, &mut r), None);
        assert_eq!(t.min_key(), Some(&0));
        assert_eq!(t.max_key(), Some(&198));
        assert!(r <= 3);
    }
}
