//! 사전 인코딩 + 세 가지 정렬 색인(SPO, POS, OSP)을 쓰는 RDF식
//! 트리플 저장소. 어떤 패턴이든 한 색인의 범위 탐색으로 답한다.

use std::collections::{BTreeSet, HashMap};

type Id = u32;
type T3 = (Id, Id, Id);

#[derive(Default, Debug)]
pub struct TripleStore {
    dict: HashMap<String, Id>,
    names: Vec<String>,
    spo: BTreeSet<T3>,
    pos: BTreeSet<T3>,
    osp: BTreeSet<T3>,
}

impl TripleStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// 문자열을 정수 ID로 바꾼다(사전 인코딩). 기대 O(1).
    fn intern(&mut self, s: &str) -> Id {
        if let Some(&i) = self.dict.get(s) {
            return i;
        }
        let i = self.names.len() as Id;
        self.names.push(s.to_string());
        self.dict.insert(s.to_string(), i);
        i
    }

    pub fn name(&self, i: Id) -> &str {
        &self.names[i as usize]
    }

    /// 트리플 삽입. 세 색인에 모두 넣는다. O(log m).
    pub fn insert(&mut self, s: &str, p: &str, o: &str) -> bool {
        let (s, p, o) = (self.intern(s), self.intern(p), self.intern(o));
        self.pos.insert((p, o, s));
        self.osp.insert((o, s, p));
        self.spo.insert((s, p, o))
    }

    pub fn remove(&mut self, s: &str, p: &str, o: &str) -> bool {
        let g = |x: &str| self.dict.get(x).copied();
        let (Some(s), Some(p), Some(o)) = (g(s), g(p), g(o)) else {
            return false;
        };
        self.pos.remove(&(p, o, s));
        self.osp.remove(&(o, s, p));
        self.spo.remove(&(s, p, o))
    }

    pub fn len(&self) -> usize {
        self.spo.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spo.is_empty()
    }

    /// 패턴 질의. `None`은 와일드카드. 결과는 (s, p, o) ID 목록.
    /// 고정된 항이 접두사가 되는 색인을 골라 O(log m + k)에 답한다.
    pub fn query(
        &self,
        s: Option<&str>,
        p: Option<&str>,
        o: Option<&str>,
    ) -> Vec<T3> {
        let g = |x: Option<&str>| match x {
            None => Some(None),
            Some(t) => self.dict.get(t).map(|&i| Some(i)),
        };
        let (Some(s), Some(p), Some(o)) = (g(s), g(p), g(o)) else {
            return Vec::new(); // 사전에 없는 상수: 답 없음
        };
        // 고정된 항이 언제나 키의 접두사가 되도록 색인을 고른다.
        // (S,P,·) (S,·,·) (·,·,·) → SPO, (·,P,·) → POS,
        // (·,·,O) (S,·,O) → OSP.
        type Back = fn(T3) -> T3;
        let (idx, k, back): (&BTreeSet<T3>, [Option<Id>; 3], Back) =
            match (s, p, o) {
                (Some(_), Some(_), _)
                | (Some(_), None, None)
                | (None, None, None) => (&self.spo, [s, p, o], |t| t),
                (None, Some(_), _) => {
                    (&self.pos, [p, o, s], |(p, o, s)| (s, p, o))
                }
                (_, None, Some(_)) => {
                    (&self.osp, [o, s, p], |(o, s, p)| (s, p, o))
                }
            };
        let fixed = k.iter().take_while(|x| x.is_some()).count();
        let lo = (k[0].unwrap_or(0), k[1].unwrap_or(0), k[2].unwrap_or(0));
        let mut out = Vec::new();
        for &t in idx.range(lo..) {
            let key = [t.0, t.1, t.2];
            if (0..fixed).any(|i| Some(key[i]) != k[i]) {
                break; // 접두사 구간을 벗어났다.
            }
            out.push(back(t));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn small_kg() {
        let mut kg = TripleStore::new();
        kg.insert("서울", "수도이다", "대한민국");
        kg.insert("부산", "위치", "대한민국");
        kg.insert("서울", "위치", "대한민국");
        assert!(!kg.insert("서울", "위치", "대한민국"));
        let r = kg.query(None, Some("위치"), Some("대한민국"));
        let mut who: Vec<&str> = r.iter().map(|t| kg.name(t.0)).collect();
        who.sort();
        assert_eq!(who, ["부산", "서울"]);
        assert!(kg.query(Some("평양"), None, None).is_empty());
        assert!(kg.remove("부산", "위치", "대한민국"));
        assert_eq!(kg.len(), 2);
    }

    #[test]
    fn all_patterns_against_scan() {
        let mut r = Rng(7);
        let mut kg = TripleStore::new();
        let mut naive: BTreeSet<(String, String, String)> = BTreeSet::new();
        let w = |i: usize| format!("t{i}");
        for _ in 0..2000 {
            let (a, b, c) = (w(r.below(12)), w(r.below(5)), w(r.below(12)));
            if r.below(4) == 0 {
                assert_eq!(
                    kg.remove(&a, &b, &c),
                    naive.remove(&(a.clone(), b.clone(), c.clone()))
                );
            } else {
                kg.insert(&a, &b, &c);
                naive.insert((a, b, c));
            }
        }
        assert_eq!(kg.len(), naive.len());
        for mask in 0..8 {
            for _ in 0..30 {
                let pick = |on: bool, x: String| on.then_some(x);
                let s = pick(mask & 1 != 0, w(r.below(13)));
                let p = pick(mask & 2 != 0, w(r.below(6)));
                let o = pick(mask & 4 != 0, w(r.below(13)));
                let mut got: Vec<(String, String, String)> = kg
                    .query(s.as_deref(), p.as_deref(), o.as_deref())
                    .into_iter()
                    .map(|(a, b, c)| {
                        let n = |i| kg.name(i).to_string();
                        (n(a), n(b), n(c))
                    })
                    .collect();
                got.sort();
                let want: Vec<_> = naive
                    .iter()
                    .filter(|t| {
                        s.as_ref().map_or(true, |x| *x == t.0)
                            && p.as_ref().map_or(true, |x| *x == t.1)
                            && o.as_ref().map_or(true, |x| *x == t.2)
                    })
                    .cloned()
                    .collect();
                assert_eq!(got, want, "mask {mask}");
            }
        }
    }
}
