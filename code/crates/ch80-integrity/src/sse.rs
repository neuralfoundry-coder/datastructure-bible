//! 검색 가능 암호화(SSE)의 기본 구성(Cash 외, NDSS 2014의
//! 기본 방식을 단순화). 서버는 키워드도 문서 번호도 모른 채
//! 토큰만으로 검색한다. 누설: 검색 패턴(같은 질의인가)과
//! 접근 패턴(몇 번째 칸들을 돌려줬는가).

use crate::sha256::{hmac, Hash};
use std::collections::HashMap;

/// 클라이언트가 만든 검색 토큰 한 쌍.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Token {
    label_key: Hash,
    value_key: Hash,
}

pub struct Client {
    key: Vec<u8>,
}

/// 서버가 저장하는 암호화된 사전: 꼬리표 → 가린 문서 번호.
#[derive(Default)]
pub struct EncIndex {
    dict: HashMap<Hash, [u8; 8]>,
}

impl Client {
    pub fn new(key: &[u8]) -> Self {
        Client { key: key.to_vec() }
    }

    /// 키워드 토큰. 같은 키워드면 늘 같은 토큰(결정적).
    pub fn token(&self, w: &str) -> Token {
        Token {
            label_key: hmac(&self.key, &[b"L", w.as_bytes()]),
            value_key: hmac(&self.key, &[b"V", w.as_bytes()]),
        }
    }

    /// (키워드, 문서 번호 목록)들로 색인을 만든다. O(전체 쌍).
    pub fn build(&self, docs: &[(&str, Vec<u64>)]) -> EncIndex {
        let mut idx = EncIndex::default();
        for (w, ids) in docs {
            let t = self.token(w);
            for (i, id) in ids.iter().enumerate() {
                let c = (i as u64).to_be_bytes();
                let label = hmac(&t.label_key, &[&c]);
                let pad = hmac(&t.value_key, &[&c]);
                let mut v = id.to_be_bytes();
                for j in 0..8 {
                    v[j] ^= pad[j];
                }
                idx.dict.insert(label, v);
            }
        }
        idx
    }
}

impl EncIndex {
    pub fn len(&self) -> usize {
        self.dict.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dict.is_empty()
    }

    /// 서버 쪽 검색: 꼬리표가 없을 때까지 번호를 올린다.
    /// O(결과 수). 반환 순서 = 넣은 순서.
    pub fn search(&self, t: &Token) -> Vec<u64> {
        let mut out = Vec::new();
        for i in 0u64.. {
            let c = i.to_be_bytes();
            let label = hmac(&t.label_key, &[&c]);
            let Some(v) = self.dict.get(&label) else {
                break;
            };
            let pad = hmac(&t.value_key, &[&c]);
            let mut id = *v;
            for j in 0..8 {
                id[j] ^= pad[j];
            }
            out.push(u64::from_be_bytes(id));
        }
        out
    }
}
