//! 점 찍힌 버전 벡터(dotted version vector)로 형제 값을 관리하는
//! 복제 키–값 저장소의 한 복제본.

use std::collections::BTreeMap;

/// 점(dot): 한 쓰기를 유일하게 가리키는 (복제본, 번호).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dot {
    pub node: String,
    pub n: u64,
}

/// 버전 벡터: 복제본 -> 지금까지 본 연속 쓰기 번호의 최댓값.
pub type VV = BTreeMap<String, u64>;

fn covers(vv: &VV, d: &Dot) -> bool {
    vv.get(&d.node).copied().unwrap_or(0) >= d.n
}

fn join(a: &mut VV, b: &VV) {
    for (k, &v) in b {
        let e = a.entry(k.clone()).or_insert(0);
        *e = (*e).max(v);
    }
}

/// 한 키의 상태: 형제 값들(각자 점을 가짐)과 그 키의 인과 맥락.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry<V> {
    pub siblings: BTreeMap<Dot, V>,
    pub context: VV,
}

impl<V> Default for Entry<V> {
    fn default() -> Self {
        Entry {
            siblings: BTreeMap::new(),
            context: VV::new(),
        }
    }
}

/// 한 복제본. 쓰기는 이 복제본이 조정자(coordinator)가 된다.
#[derive(Clone, Debug)]
pub struct VersionedStore<V> {
    pub id: String,
    data: BTreeMap<String, Entry<V>>,
}

impl<V: Clone + Eq> VersionedStore<V> {
    /// 이름이 `id` 인 빈 복제본.
    pub fn new(id: &str) -> Self {
        VersionedStore {
            id: id.to_string(),
            data: BTreeMap::new(),
        }
    }

    /// 읽기: 형제 값들과, 다음 쓰기에 돌려줄 맥락. O(log K + s).
    pub fn get(&self, key: &str) -> (Vec<V>, VV) {
        match self.data.get(key) {
            None => (Vec::new(), VV::new()),
            Some(e) => (e.siblings.values().cloned().collect(), {
                e.context.clone()
            }),
        }
    }

    /// 쓰기: 클라이언트가 읽었던 맥락 `ctx` 가 덮는 형제는 지우고
    /// 새 점을 찍어 값을 넣는다. 맥락이 덮지 못한 형제는 남는다
    /// (동시 쓰기 보존). O(s).
    pub fn put(&mut self, key: &str, ctx: &VV, v: V) -> Dot {
        let e = self.data.entry(key.to_string()).or_default();
        e.siblings.retain(|d, _| !covers(ctx, d));
        let n = e.context.get(&self.id).copied().unwrap_or(0) + 1;
        let dot = Dot {
            node: self.id.clone(),
            n,
        };
        e.context.insert(self.id.clone(), n);
        join(&mut e.context, ctx);
        e.siblings.insert(dot.clone(), v);
        dot
    }

    /// 다른 복제본의 한 키 상태를 받아 합친다(안티 엔트로피·읽기
    /// 복구). 상대가 이미 보았는데 갖고 있지 않은 형제는 지워진
    /// 것이므로 버린다. 교환·결합·멱등이다. O(s1 + s2).
    pub fn merge_entry(&mut self, key: &str, other: &Entry<V>) {
        let mine = self.data.entry(key.to_string()).or_default();
        let mut out: BTreeMap<Dot, V> = BTreeMap::new();
        for (d, v) in &mine.siblings {
            if other.siblings.contains_key(d) || !covers(&other.context, d)
            {
                out.insert(d.clone(), v.clone());
            }
        }
        for (d, v) in &other.siblings {
            if mine.siblings.contains_key(d) || !covers(&mine.context, d) {
                out.insert(d.clone(), v.clone());
            }
        }
        mine.siblings = out;
        join(&mut mine.context, &other.context);
    }

    /// 다른 복제본 전체와 동기화.
    pub fn sync_from(&mut self, other: &VersionedStore<V>) {
        for (k, e) in &other.data {
            self.merge_entry(k, e);
        }
    }

    /// 키의 원시 상태(테스트·전송용).
    pub fn entry(&self, key: &str) -> Option<&Entry<V>> {
        self.data.get(key)
    }

    /// 모든 키(정렬).
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.data.keys()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_writes_become_siblings() {
        let mut a = VersionedStore::new("A");
        let mut b = VersionedStore::new("B");
        a.put("cart", &VV::new(), "우유");
        b.put("cart", &VV::new(), "빵");
        a.sync_from(&b);
        let (vals, ctx) = a.get("cart");
        assert_eq!(vals.len(), 2, "동시 쓰기는 둘 다 남는다");
        // 클라이언트가 두 형제를 합쳐서 다시 쓴다.
        a.put("cart", &ctx, "우유+빵");
        b.sync_from(&a);
        assert_eq!(b.get("cart").0, vec!["우유+빵"]);
    }

    #[test]
    fn sequential_write_replaces() {
        let mut a = VersionedStore::new("A");
        a.put("k", &VV::new(), 1);
        let (_, ctx) = a.get("k");
        a.put("k", &ctx, 2);
        assert_eq!(a.get("k").0, vec![2]);
        // 낡은 맥락(빈 맥락)으로 쓰면 형제가 생긴다.
        a.put("k", &VV::new(), 3);
        assert_eq!(a.get("k").0.len(), 2);
    }

    /// 무작위 쓰기·동기화 뒤 모두 서로 동기화하면 같은 상태로
    /// 수렴하고, 형제 집합은 "어떤 맥락에도 덮이지 않은 쓰기"라는
    /// 명세(모든 쓰기 기록으로 계산)와 같다.
    #[test]
    fn converges_and_matches_spec() {
        let names = ["A", "B", "C"];
        let mut reps: Vec<VersionedStore<u64>> =
            names.iter().map(|n| VersionedStore::new(n)).collect();
        // 명세: (점, 값, 그 쓰기가 덮은 점들)
        let mut writes: Vec<(Dot, u64, VV)> = Vec::new();
        let mut s = 99u64;
        for step in 0..400u64 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(7);
            let r = (s >> 33) as usize % 3;
            if (s >> 50) % 4 == 0 {
                let o = (s >> 40) as usize % 3;
                if o != r {
                    let src = reps[o].clone();
                    reps[r].sync_from(&src);
                }
            } else {
                let ctx = if (s >> 45) % 3 == 0 {
                    VV::new()
                } else {
                    reps[r].get("k").1
                };
                let d = reps[r].put("k", &ctx, step);
                writes.push((d, step, ctx));
            }
        }
        for _ in 0..2 {
            for i in 0..3 {
                for j in 0..3 {
                    if i != j {
                        let src = reps[j].clone();
                        reps[i].sync_from(&src);
                    }
                }
            }
        }
        let e0 = reps[0].entry("k").unwrap().clone();
        assert_eq!(reps[1].entry("k").unwrap(), &e0);
        assert_eq!(reps[2].entry("k").unwrap(), &e0);
        let mut want: Vec<u64> = writes
            .iter()
            .filter(|(d, _, _)| {
                !writes.iter().any(|(_, _, c)| covers(c, d))
            })
            .map(|(_, v, _)| *v)
            .collect();
        want.sort();
        let mut got = reps[0].get("k").0;
        got.sort();
        assert_eq!(got, want);
    }
}
