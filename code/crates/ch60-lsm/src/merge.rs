//! 최신 우선 k-way 병합. `runs[0]`이 가장 최신이다.
use crate::sstable::Entry;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// 여러 정렬 런을 하나로 합친다. 같은 키는 가장 최신 런의 것만
/// 남긴다. `drop_tombstones`면(맨 아래 레벨로 갈 때) 묘비도 버린다.
/// 시간 $O(N log k)$, $N$은 전체 항목 수.
pub fn merge<K: Ord + Clone, V: Clone>(
    runs: &[&[Entry<K, V>]],
    drop_tombstones: bool,
) -> Vec<Entry<K, V>> {
    // 힙 원소: (키, 런 번호, 런 안 위치). 키가 같으면 런 번호가
    // 작은(최신) 쪽이 먼저 나온다.
    let mut heap = BinaryHeap::new();
    for (r, run) in runs.iter().enumerate() {
        if !run.is_empty() {
            heap.push(Reverse((run[0].0.clone(), r, 0usize)));
        }
    }
    let mut out: Vec<Entry<K, V>> = vec![];
    let mut last: Option<K> = None;
    while let Some(Reverse((k, r, i))) = heap.pop() {
        if i + 1 < runs[r].len() {
            heap.push(Reverse((runs[r][i + 1].0.clone(), r, i + 1)));
        }
        if last.as_ref() == Some(&k) {
            continue; // 더 오래된 판본은 버린다
        }
        last = Some(k.clone());
        let v = runs[r][i].1.clone();
        if v.is_none() && drop_tombstones {
            continue;
        }
        out.push((k, v));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_wins() {
        let new = vec![(1, Some('b')), (3, None)];
        let old = vec![(1, Some('a')), (2, Some('x')), (3, Some('y'))];
        let m = merge(&[&new, &old], false);
        assert_eq!(m, vec![(1, Some('b')), (2, Some('x')), (3, None)]);
        let m = merge(&[&new, &old], true);
        assert_eq!(m, vec![(1, Some('b')), (2, Some('x'))]);
    }
}
