//! n큐비트 상태 벡터: 복소 진폭 2^n개를 담는 배열.
//! 게이트 하나 적용 $O(2^n)$, 메모리 $O(2^n)$.
//! 고전 컴퓨터로 양자 상태를 흉내 내는 비용이 왜 지수인지 보여 준다.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C {
    pub re: f64,
    pub im: f64,
}

impl C {
    pub fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

pub struct StateVec {
    pub n: usize,
    pub amp: Vec<C>,
}

impl StateVec {
    /// |00...0> 상태.
    pub fn zero(n: usize) -> Self {
        assert!(n <= 24, "메모리: 2^n x 16바이트");
        let mut amp = vec![C { re: 0.0, im: 0.0 }; 1 << n];
        amp[0].re = 1.0;
        StateVec { n, amp }
    }

    /// 큐비트 q에 아다마르(H) 게이트. 비트 q만 다른 진폭 쌍을 섞는다.
    pub fn hadamard(&mut self, q: usize) {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let m = 1usize << q;
        for i in 0..self.amp.len() {
            if i & m == 0 {
                let (a, b) = (self.amp[i], self.amp[i | m]);
                self.amp[i] = C {
                    re: s * (a.re + b.re),
                    im: s * (a.im + b.im),
                };
                self.amp[i | m] = C {
                    re: s * (a.re - b.re),
                    im: s * (a.im - b.im),
                };
            }
        }
    }

    pub fn hadamard_all(&mut self) {
        for q in 0..self.n {
            self.hadamard(q);
        }
    }

    /// 표시 함수가 참인 기저 상태의 부호를 뒤집는 오라클.
    pub fn phase_oracle(&mut self, marked: impl Fn(usize) -> bool) {
        for (i, a) in self.amp.iter_mut().enumerate() {
            if marked(i) {
                a.re = -a.re;
                a.im = -a.im;
            }
        }
    }

    /// 확산(평균에 대한 반전): a_i <- 2 * mean - a_i.
    pub fn diffuse(&mut self) {
        let len = self.amp.len() as f64;
        let (mr, mi) = self
            .amp
            .iter()
            .fold((0.0, 0.0), |(r, i), a| (r + a.re, i + a.im));
        let (mr, mi) = (mr / len, mi / len);
        for a in &mut self.amp {
            a.re = 2.0 * mr - a.re;
            a.im = 2.0 * mi - a.im;
        }
    }

    pub fn prob(&self, i: usize) -> f64 {
        self.amp[i].norm2()
    }

    pub fn total_prob(&self) -> f64 {
        self.amp.iter().map(|a| a.norm2()).sum()
    }
}

/// 원소 N = 2^n개 중 하나를 찾는 그로버 탐색.
/// 반복 횟수 약 (pi/4) sqrt(N). 성공 확률을 돌려준다.
pub fn grover(n: usize, target: usize) -> (usize, f64) {
    let mut s = StateVec::zero(n);
    s.hadamard_all();
    let big_n = (1usize << n) as f64;
    let iters =
        (std::f64::consts::FRAC_PI_4 * big_n.sqrt()).floor() as usize;
    for _ in 0..iters {
        s.phase_oracle(|i| i == target);
        s.diffuse();
    }
    (iters, s.prob(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hadamard_is_uniform_and_self_inverse() {
        let mut s = StateVec::zero(5);
        s.hadamard_all();
        for i in 0..32 {
            assert!((s.prob(i) - 1.0 / 32.0).abs() < 1e-12);
        }
        s.hadamard_all();
        assert!((s.prob(0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn grover_finds_target() {
        for n in 2..=12 {
            for t in [0, (1 << n) - 1, (1 << n) / 3] {
                let (it, p) = grover(n, t);
                assert!(p > 0.9, "n={n} p={p}");
                assert!(it <= 1 + ((1 << n) as f64).sqrt() as usize);
            }
        }
    }

    #[test]
    fn unitary_keeps_norm() {
        let mut s = StateVec::zero(8);
        s.hadamard_all();
        for k in 0..10 {
            s.phase_oracle(|i| i % 7 == k % 7);
            s.diffuse();
            s.hadamard(k % 8);
            assert!((s.total_prob() - 1.0).abs() < 1e-9);
        }
    }
}
