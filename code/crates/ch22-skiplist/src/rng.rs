//! 의존성 없는 작은 의사난수 생성기(xorshift64*).
//! 스킵 리스트의 레벨 선택과 테스트용 무작위 입력에 쓴다.
//! 암호학적으로 안전하지 않다. 공격자가 씨앗을 알면
//! 레벨 배정을 예측할 수 있다(본문 "안전과 신뢰" 참고).

/// xorshift64* 생성기. 한 번 뽑는 데 O(1).
#[derive(Clone, Debug)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// 씨앗이 0이면 상태가 영원히 0이 되므로 다른 값으로 바꾼다.
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        XorShift64 { state }
    }

    /// 64비트 난수 하나를 돌려준다.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// 0 이상 `n` 미만의 정수(모듈로 편향은 테스트 용도라 무시).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}
