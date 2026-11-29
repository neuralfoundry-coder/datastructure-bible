//! 모노이드와 모노이드 작용.

/// 모노이드: 결합 법칙을 만족하는 연산 `op`와 항등원 `id`.
/// `op(op(a, b), c) == op(a, op(b, c))`, `op(id, a) == a == op(a, id)`.
pub trait Monoid {
    /// 원소 타입.
    type S: Clone;
    /// 항등원.
    fn id() -> Self::S;
    /// 결합적 연산.
    fn op(a: &Self::S, b: &Self::S) -> Self::S;
}

/// 구간 합 (i64).
pub struct Sum;
impl Monoid for Sum {
    type S = i64;
    fn id() -> i64 {
        0
    }
    fn op(a: &i64, b: &i64) -> i64 {
        a + b
    }
}

/// 구간 최솟값 (i64). 항등원은 `i64::MAX`.
pub struct Min;
impl Monoid for Min {
    type S = i64;
    fn id() -> i64 {
        i64::MAX
    }
    fn op(a: &i64, b: &i64) -> i64 {
        *a.min(b)
    }
}

/// 최대 부분 배열 합을 위한 요약값.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kadane {
    /// 구간 전체 합.
    pub sum: i64,
    /// 가장 큰 접두 합 (빈 접두 허용).
    pub pre: i64,
    /// 가장 큰 접미 합 (빈 접미 허용).
    pub suf: i64,
    /// 가장 큰 부분 배열 합 (빈 부분 배열 허용).
    pub best: i64,
}

impl Kadane {
    /// 원소 하나짜리 요약.
    pub fn leaf(x: i64) -> Self {
        let m = x.max(0);
        Kadane {
            sum: x,
            pre: m,
            suf: m,
            best: m,
        }
    }
}

/// 최대 부분 배열 합 모노이드: 합칠 때 경계를 가로지르는 답을 고려한다.
pub struct MaxSubarray;
impl Monoid for MaxSubarray {
    type S = Kadane;
    fn id() -> Kadane {
        Kadane::leaf(0)
    }
    fn op(a: &Kadane, b: &Kadane) -> Kadane {
        Kadane {
            sum: a.sum + b.sum,
            pre: a.pre.max(a.sum + b.pre),
            suf: b.suf.max(b.sum + a.suf),
            best: a.best.max(b.best).max(a.suf + b.pre),
        }
    }
}

/// 게으른 전파용 작용: 값 모노이드 `M` 위에 갱신 모노이드 `F`가 작용한다.
/// 조건: `apply(f, op(x, y)) == op(apply(f, x), apply(f, y))` (분배),
/// `apply(compose(f, g), x) == apply(f, apply(g, x))` (`g` 먼저).
pub trait Action {
    /// 값 모노이드.
    type M: Monoid;
    /// 갱신 타입.
    type F: Clone;
    /// 아무것도 하지 않는 갱신.
    fn id_f() -> Self::F;
    /// `g`를 먼저, `f`를 나중에 적용한 갱신.
    fn compose(f: &Self::F, g: &Self::F) -> Self::F;
    /// 요약값에 갱신을 적용한다.
    fn apply(
        f: &Self::F,
        x: &<Self::M as Monoid>::S,
    ) -> <Self::M as Monoid>::S;
}

/// 합과 길이를 함께 든 요약값: 구간 덧셈이 합을 `len * v`만큼 바꾼다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumLen {
    /// 합.
    pub sum: i64,
    /// 구간 길이.
    pub len: i64,
}

/// `SumLen` 합 모노이드.
pub struct SumLenM;
impl Monoid for SumLenM {
    type S = SumLen;
    fn id() -> SumLen {
        SumLen { sum: 0, len: 0 }
    }
    fn op(a: &SumLen, b: &SumLen) -> SumLen {
        SumLen {
            sum: a.sum + b.sum,
            len: a.len + b.len,
        }
    }
}

/// 구간 덧셈 + 구간 합.
pub struct AddSum;
impl Action for AddSum {
    type M = SumLenM;
    type F = i64;
    fn id_f() -> i64 {
        0
    }
    fn compose(f: &i64, g: &i64) -> i64 {
        f + g
    }
    fn apply(f: &i64, x: &SumLen) -> SumLen {
        SumLen {
            sum: x.sum + f * x.len,
            len: x.len,
        }
    }
}

/// 구간 대입(`Some(v)`) + 구간 최솟값. `None`은 갱신 없음.
pub struct AssignMin;
impl Action for AssignMin {
    type M = Min;
    type F = Option<i64>;
    fn id_f() -> Option<i64> {
        None
    }
    fn compose(f: &Option<i64>, g: &Option<i64>) -> Option<i64> {
        // 나중 대입이 앞선 대입을 덮어쓴다.
        f.or(*g)
    }
    fn apply(f: &Option<i64>, x: &i64) -> i64 {
        // 빈 구간(항등원)에는 대입하지 않는다.
        match f {
            Some(v) if *x != i64::MAX => *v,
            _ => *x,
        }
    }
}

/// 아핀 갱신 `x -> a*x + b` (mod p) + 구간 합 (mod p).
pub const P: u64 = 998_244_353;

/// mod p 합과 길이.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModSum {
    /// 합 (mod p).
    pub sum: u64,
    /// 길이.
    pub len: u64,
}

/// `ModSum` 모노이드.
pub struct ModSumM;
impl Monoid for ModSumM {
    type S = ModSum;
    fn id() -> ModSum {
        ModSum { sum: 0, len: 0 }
    }
    fn op(a: &ModSum, b: &ModSum) -> ModSum {
        ModSum {
            sum: (a.sum + b.sum) % P,
            len: a.len + b.len,
        }
    }
}

/// 아핀 작용. 갱신 `(a, b)`는 `x -> a*x + b`.
pub struct Affine;
impl Action for Affine {
    type M = ModSumM;
    type F = (u64, u64);
    fn id_f() -> (u64, u64) {
        (1, 0)
    }
    fn compose(f: &(u64, u64), g: &(u64, u64)) -> (u64, u64) {
        // f(g(x)) = fa*(ga*x + gb) + fb
        (f.0 * g.0 % P, (f.0 * g.1 + f.1) % P)
    }
    fn apply(f: &(u64, u64), x: &ModSum) -> ModSum {
        ModSum {
            sum: (f.0 * x.sum + f.1 * (x.len % P)) % P,
            len: x.len,
        }
    }
}
