//! 리스트팩(listpack) 축소판.
//!
//! 항목 = [헤더 1바이트][데이터][backlen]. 헤더 상위 비트가
//! 종류를 가린다(단순화한 규칙).
//! - `0xxxxxxx`: 7비트 부호 없는 정수(0..=127), 데이터 없음.
//! - `10xxxxxx`: 길이 0..=63인 짧은 문자열.
//! - `11110001`: i64 정수, 데이터 8바이트(리틀 엔디안).
//! - `11110000`: 긴 문자열, 길이 4바이트 + 데이터.
//!
//! backlen은 "헤더+데이터" 길이를 7비트씩 끊어 *뒤에서 앞으로*
//! 읽을 수 있게 적은 가변 길이 정수다. 각 항목이 자기 길이만
//! 기록하므로 집락(ziplist)의 prevlen 연쇄 갱신이 없다.

/// 리스트팩 항목 값.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// 정수.
    Int(i64),
    /// 바이트 문자열.
    Str(Vec<u8>),
}

/// 연속 바이트 배열 하나로 된 리스트팩.
#[derive(Debug, Default, Clone)]
pub struct Listpack {
    buf: Vec<u8>,
    len: usize,
}

fn encode(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Int(i) if (0..=127).contains(i) => out.push(*i as u8),
        Value::Int(i) => {
            out.push(0xF1);
            out.extend_from_slice(&i.to_le_bytes());
        }
        Value::Str(s) if s.len() <= 63 => {
            out.push(0x80 | s.len() as u8);
            out.extend_from_slice(s);
        }
        Value::Str(s) => {
            out.push(0xF0);
            out.extend_from_slice(&(s.len() as u32).to_le_bytes());
            out.extend_from_slice(s);
        }
    }
}

/// backlen 바이트열. 마지막 바이트(가장 뒤)가 하위 7비트이고,
/// 앞으로 갈수록 상위 비트다. 맨 앞 바이트만 최상위 비트가 0.
fn backlen(mut n: usize, out: &mut Vec<u8>) {
    let mut tmp = Vec::new();
    loop {
        tmp.push((n & 0x7F) as u8);
        n >>= 7;
        if n == 0 {
            break;
        }
    }
    // tmp[0]이 하위 비트. 뒤에서 읽으므로 tmp[0]을 맨 뒤에 둔다.
    for (j, b) in tmp.iter().rev().enumerate() {
        let more = if j == 0 { 0 } else { 0x80 };
        out.push(b | more);
    }
}

/// 위치 `end`(배타) 바로 앞에 끝나는 backlen을 읽어
/// (항목 본문 길이, backlen 바이트 수)를 돌려준다.
fn read_backlen(buf: &[u8], end: usize) -> (usize, usize) {
    let mut n = 0usize;
    let mut shift = 0;
    let mut i = end;
    loop {
        i -= 1;
        let b = buf[i];
        n |= ((b & 0x7F) as usize) << shift;
        shift += 7;
        if b & 0x80 == 0 {
            break;
        }
    }
    (n, end - i)
}

/// 위치 `p`의 항목을 해석해 (값, 본문 길이)를 돌려준다.
fn decode(buf: &[u8], p: usize) -> (Value, usize) {
    let h = buf[p];
    if h & 0x80 == 0 {
        (Value::Int(h as i64), 1)
    } else if h & 0xC0 == 0x80 {
        let l = (h & 0x3F) as usize;
        (Value::Str(buf[p + 1..p + 1 + l].to_vec()), 1 + l)
    } else if h == 0xF1 {
        let mut b = [0u8; 8];
        b.copy_from_slice(&buf[p + 1..p + 9]);
        (Value::Int(i64::from_le_bytes(b)), 9)
    } else {
        let mut b = [0u8; 4];
        b.copy_from_slice(&buf[p + 1..p + 5]);
        let l = u32::from_le_bytes(b) as usize;
        (Value::Str(buf[p + 5..p + 5 + l].to_vec()), 5 + l)
    }
}

fn entry_bytes(v: &Value) -> Vec<u8> {
    let mut e = Vec::new();
    encode(v, &mut e);
    let body = e.len();
    backlen(body, &mut e);
    e
}

impl Listpack {
    /// 빈 리스트팩.
    pub fn new() -> Self {
        Self::default()
    }

    /// 항목 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 전체 바이트 수(메모리 사용량). O(1).
    pub fn bytes(&self) -> usize {
        self.buf.len()
    }

    fn offset(&self, idx: usize) -> usize {
        let mut p = 0;
        for _ in 0..idx {
            let (_, body) = decode(&self.buf, p);
            let mut tmp = Vec::new();
            backlen(body, &mut tmp);
            p += body + tmp.len();
        }
        p
    }

    /// 뒤에 붙인다. 분할 상환 O(1).
    pub fn push_back(&mut self, v: Value) {
        let e = entry_bytes(&v);
        self.buf.extend_from_slice(&e);
        self.len += 1;
    }

    /// `idx` 위치에 끼운다. 뒤쪽 바이트를 옮기므로 O(전체 바이트).
    /// 이웃 항목의 헤더는 바뀌지 않는다(연쇄 갱신 없음).
    pub fn insert(&mut self, idx: usize, v: Value) {
        assert!(idx <= self.len);
        let p = self.offset(idx);
        let e = entry_bytes(&v);
        self.buf.splice(p..p, e);
        self.len += 1;
    }

    /// `idx` 항목을 지우고 돌려준다. O(전체 바이트).
    pub fn remove(&mut self, idx: usize) -> Value {
        assert!(idx < self.len);
        let p = self.offset(idx);
        let (v, body) = decode(&self.buf, p);
        let mut tmp = Vec::new();
        backlen(body, &mut tmp);
        self.buf.drain(p..p + body + tmp.len());
        self.len -= 1;
        v
    }

    /// 앞에서 `idx`번째 값. O(idx).
    pub fn get(&self, idx: usize) -> Option<Value> {
        (idx < self.len).then(|| decode(&self.buf, self.offset(idx)).0)
    }

    /// 마지막 값. backlen 덕분에 O(1)로 뒤에서 읽는다.
    pub fn last(&self) -> Option<Value> {
        if self.len == 0 {
            return None;
        }
        let end = self.buf.len();
        let (body, bl) = read_backlen(&self.buf, end);
        Some(decode(&self.buf, end - bl - body).0)
    }

    /// 뒤에서 앞으로 모든 값을 읽는다(역방향 순회). O(바이트).
    pub fn iter_rev(&self) -> Vec<Value> {
        let mut out = Vec::with_capacity(self.len);
        let mut end = self.buf.len();
        while end > 0 {
            let (body, bl) = read_backlen(&self.buf, end);
            let start = end - bl - body;
            out.push(decode(&self.buf, start).0);
            end = start;
        }
        out
    }

    /// 앞에서 뒤로 모든 값. O(바이트).
    pub fn iter(&self) -> Vec<Value> {
        let mut v = self.iter_rev();
        v.reverse();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn rand_val(r: &mut Rng) -> Value {
        match r.below(4) {
            0 => Value::Int(r.below(128) as i64),
            1 => Value::Int(r.next() as i64),
            2 => Value::Str(vec![b'a'; r.below(64) as usize]),
            _ => Value::Str(vec![b'z'; 64 + r.below(300) as usize]),
        }
    }

    #[test]
    fn small_ints_take_two_bytes() {
        let mut lp = Listpack::new();
        lp.push_back(Value::Int(5));
        assert_eq!(lp.bytes(), 2); // 헤더 1 + backlen 1
        assert_eq!(lp.last(), Some(Value::Int(5)));
        assert_eq!(Listpack::new().last(), None);
    }

    #[test]
    fn long_backlen_roundtrip() {
        let mut lp = Listpack::new();
        lp.push_back(Value::Str(vec![1; 20_000]));
        lp.push_back(Value::Int(-1));
        assert_eq!(lp.iter_rev()[1], Value::Str(vec![1; 20_000]));
    }

    #[test]
    fn random_vs_vec() {
        let mut r = Rng::new(74);
        let mut lp = Listpack::new();
        let mut v: Vec<Value> = Vec::new();
        for _ in 0..3000 {
            match r.below(3) {
                0 => {
                    let x = rand_val(&mut r);
                    let i = r.below(v.len() as u64 + 1) as usize;
                    lp.insert(i, x.clone());
                    v.insert(i, x);
                }
                1 if !v.is_empty() => {
                    let i = r.below(v.len() as u64) as usize;
                    assert_eq!(lp.remove(i), v.remove(i));
                }
                _ => {
                    let x = rand_val(&mut r);
                    lp.push_back(x.clone());
                    v.push(x);
                }
            }
            assert_eq!(lp.len(), v.len());
            assert_eq!(lp.last(), v.last().cloned());
        }
        assert_eq!(lp.iter(), v);
    }
}
