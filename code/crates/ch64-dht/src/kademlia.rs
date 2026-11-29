//! 카뎀리아 라우팅 테이블: XOR 거리, k-버킷, 반복 탐색.

use std::collections::VecDeque;

/// 식별자 비트 수(실제 카뎀리아는 160).
pub const BITS: u32 = 64;

/// 두 id 의 XOR 거리.
pub fn distance(a: u64, b: u64) -> u64 {
    a ^ b
}

/// 버킷 번호: 공통 접두사가 끝나는 자리. a != b 여야 한다.
pub fn bucket_index(me: u64, other: u64) -> usize {
    (BITS - 1 - distance(me, other).leading_zeros()) as usize
}

/// 한 노드의 라우팅 테이블. 버킷마다 최대 k 개 연락처를
/// 최근에 본 순서(LRU)로 둔다.
#[derive(Clone, Debug)]
pub struct RoutingTable {
    pub me: u64,
    k: usize,
    buckets: Vec<VecDeque<u64>>,
}

impl RoutingTable {
    /// 버킷 용량 k 인 빈 테이블.
    pub fn new(me: u64, k: usize) -> Self {
        RoutingTable {
            me,
            k,
            buckets: vec![VecDeque::new(); BITS as usize],
        }
    }

    /// 연락처를 보았다. 있으면 꼬리(가장 최근)로 옮기고, 버킷이
    /// 가득하면 머리(가장 오래된) 노드를 돌려준다. 호출자는 그
    /// 노드에 핑을 보내 살아 있으면 `touch_head`, 죽었으면
    /// `evict_head_and_insert` 를 부른다. O(k).
    pub fn observe(&mut self, id: u64) -> Option<u64> {
        if id == self.me {
            return None;
        }
        let b = &mut self.buckets[bucket_index(self.me, id)];
        if let Some(p) = b.iter().position(|&x| x == id) {
            b.remove(p);
            b.push_back(id);
            None
        } else if b.len() < self.k {
            b.push_back(id);
            None
        } else {
            b.front().copied()
        }
    }

    /// 오래된 머리 노드가 살아 있었다: 꼬리로 옮기고 새 노드는
    /// 버린다(오래 산 노드를 선호).
    pub fn touch_head(&mut self, bucket_of: u64) {
        let b = &mut self.buckets[bucket_index(self.me, bucket_of)];
        if let Some(h) = b.pop_front() {
            b.push_back(h);
        }
    }

    /// 머리 노드가 응답하지 않았다: 내쫓고 새 노드를 넣는다.
    pub fn evict_head_and_insert(&mut self, id: u64) {
        let b = &mut self.buckets[bucket_index(self.me, id)];
        b.pop_front();
        b.push_back(id);
    }

    /// 아는 연락처 중 `target` 에 XOR 로 가장 가까운 n 개.
    /// O(전체 연락처 log).
    pub fn closest(&self, target: u64, n: usize) -> Vec<u64> {
        let mut all: Vec<u64> =
            self.buckets.iter().flatten().copied().collect();
        all.sort_by_key(|&x| distance(x, target));
        all.truncate(n);
        all
    }

    /// 전체 연락처 수.
    pub fn len(&self) -> usize {
        self.buckets.iter().map(|b| b.len()).sum()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 네트워크 전체를 흉내 낸 반복 탐색(α = 1 단순형). 매 라운드
/// 지금까지 아는 가장 가까운 미질의 노드에 FIND_NODE 를 보낸다.
/// (가장 가까운 노드, 질의 수) 반환.
pub fn iterative_find(
    tables: &[RoutingTable],
    start: usize,
    target: u64,
    k: usize,
) -> (u64, usize) {
    let idx = |id: u64| tables.iter().position(|t| t.me == id).unwrap();
    let mut shortlist: Vec<u64> = tables[start].closest(target, k);
    shortlist.push(tables[start].me);
    let mut asked: Vec<u64> = vec![tables[start].me];
    let mut queries = 0;
    loop {
        shortlist.sort_by_key(|&x| distance(x, target));
        shortlist.dedup();
        shortlist.truncate(k);
        let next = shortlist.iter().copied().find(|x| !asked.contains(x));
        match next {
            None => return (shortlist[0], queries),
            Some(id) => {
                asked.push(id);
                queries += 1;
                shortlist.extend(tables[idx(id)].closest(target, k));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::mix64;

    #[test]
    fn bucket_index_is_prefix_length() {
        assert_eq!(bucket_index(0b1000, 0b1001), 0);
        assert_eq!(bucket_index(0b1000, 0b0000), 3);
        assert_eq!(bucket_index(0, 1 << 63), 63);
    }

    #[test]
    fn lru_and_full_bucket() {
        let mut t = RoutingTable::new(0, 2);
        // 버킷 63 에 들어갈 id 세 개
        let (a, b, c) = (1 << 63, (1 << 63) | 1, (1 << 63) | 2);
        assert_eq!(t.observe(a), None);
        assert_eq!(t.observe(b), None);
        assert_eq!(t.observe(c), Some(a));
        t.touch_head(c);
        assert_eq!(t.closest(a, 5), vec![a, b]);
        assert_eq!(t.observe(c), Some(b));
        t.evict_head_and_insert(c);
        assert_eq!(t.len(), 2);
        assert_eq!(t.observe(0), None, "자기 자신은 넣지 않는다");
    }

    #[test]
    fn iterative_find_reaches_true_closest() {
        let n = 300;
        let ids: Vec<u64> = (0..n).map(|i| mix64(i as u64)).collect();
        let k = 8;
        let mut tables: Vec<RoutingTable> =
            ids.iter().map(|&id| RoutingTable::new(id, k)).collect();
        for t in tables.iter_mut() {
            for &o in &ids {
                if let Some(head) = t.observe(o) {
                    t.touch_head(head);
                }
            }
        }
        let mut total = 0;
        for q in 0..200u64 {
            let target = mix64(q ^ 0xABCD);
            let truth =
                *ids.iter().min_by_key(|&&x| distance(x, target)).unwrap();
            let (got, qs) =
                iterative_find(&tables, (q % n as u64) as usize, target, k);
            assert_eq!(got, truth);
            total += qs;
        }
        assert!(total / 200 < 25, "평균 질의 수 {}", total / 200);
    }
}
