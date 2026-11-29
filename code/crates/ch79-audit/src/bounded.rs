//! 유계 전수 검사: 길이 k 이하의 모든 연산열을 시험한다.
//! Kani 같은 유계 모델 검사기가 기호로 하는 일을 열거로 흉내 낸다.

use crate::fuzz::{first_divergence, Deque, Model, Op};

/// 작은 알파벳. 값 2개면 순서 버그를 구분하기에 충분하다.
pub const ALPHABET: [Op; 5] = [
    Op::PushBack(1),
    Op::PushBack(2),
    Op::PushFront(3),
    Op::PopBack,
    Op::PopFront,
];

/// 길이 0..=k 의 모든 연산열(5^0 + ... + 5^k 개)을 검사한다.
/// 반례가 있으면 가장 짧은 것 중 하나를, 없으면 검사한 수를 준다.
pub fn check_all<D, F>(
    cap: usize,
    k: usize,
    make: F,
) -> Result<u64, Vec<Op>>
where
    D: Deque,
    F: Fn(usize) -> D,
{
    let mut count = 0u64;
    for len in 0..=k {
        let total = ALPHABET.len().pow(len as u32);
        for code in 0..total {
            let mut c = code;
            let ops: Vec<Op> = (0..len)
                .map(|_| {
                    let o = ALPHABET[c % ALPHABET.len()];
                    c /= ALPHABET.len();
                    o
                })
                .collect();
            let mut m = Model::new(cap);
            let mut d = make(cap);
            if first_divergence(&ops, &mut m, &mut d).is_some() {
                return Err(ops);
            }
            count += 1;
        }
    }
    Ok(count)
}
