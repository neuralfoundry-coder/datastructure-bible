//! 스택 응용: 괄호 검사, 중위 → 후위 변환(차량기지 알고리즘),
//! 후위 표기 계산.
use crate::stack::ArrayStack;

/// 괄호 검사 결과.
#[derive(Debug, PartialEq, Eq)]
pub enum BracketError {
    /// `pos`의 닫는 괄호가 짝이 맞지 않는다.
    Mismatch { pos: usize },
    /// `pos`의 닫는 괄호에 대응하는 여는 괄호가 없다.
    Unopened { pos: usize },
    /// `pos`에서 연 괄호가 끝까지 닫히지 않았다.
    Unclosed { pos: usize },
    /// 중첩이 `limit`을 넘었다(DoS 방어).
    TooDeep { pos: usize },
}

/// `()[]{}` 짝을 검사한다. 다른 문자는 무시한다.
/// 시간 O(n), 공간 O(min(n, max_depth)).
pub fn check_brackets(
    s: &str,
    max_depth: usize,
) -> Result<(), BracketError> {
    let mut st: ArrayStack<(char, usize)> = ArrayStack::new();
    for (pos, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => {
                if st.len() >= max_depth {
                    return Err(BracketError::TooDeep { pos });
                }
                st.push((c, pos));
            }
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                match st.pop() {
                    None => return Err(BracketError::Unopened { pos }),
                    Some((o, _)) if o != want => {
                        return Err(BracketError::Mismatch { pos })
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    match st.pop() {
        Some((_, pos)) => Err(BracketError::Unclosed { pos }),
        None => Ok(()),
    }
}

/// 수식의 낱말(토큰).
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Num(i64),
    Op(char),
    LParen,
    RParen,
}

/// 정수, `+ - * / ^`, 괄호를 토큰으로 나눈다.
pub fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let mut v: i64 = 0;
            while i < b.len() && b[i].is_ascii_digit() {
                let d = (b[i] - b'0') as i64;
                v = v
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(d))
                    .ok_or("숫자가 너무 크다")?;
                i += 1;
            }
            out.push(Tok::Num(v));
        } else {
            out.push(match c {
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                '+' | '-' | '*' | '/' | '^' => Tok::Op(c),
                _ => return Err(format!("모르는 문자 {c}")),
            });
            i += 1;
        }
    }
    Ok(out)
}

fn prec(op: char) -> u8 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        _ => 3,
    }
}

fn right_assoc(op: char) -> bool {
    op == '^'
}

/// 다익스트라의 차량기지(shunting-yard) 알고리즘. 중위 → 후위.
/// 시간 O(n), 연산자 스택 공간 O(n).
pub fn to_postfix(toks: &[Tok]) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let mut ops: ArrayStack<Tok> = ArrayStack::new();
    for t in toks {
        match t {
            Tok::Num(_) => out.push(t.clone()),
            Tok::Op(o) => {
                while let Some(Tok::Op(top)) = ops.peek() {
                    let pop = prec(*top) > prec(*o)
                        || (prec(*top) == prec(*o) && !right_assoc(*o));
                    if !pop {
                        break;
                    }
                    out.push(ops.pop().unwrap());
                }
                ops.push(t.clone());
            }
            Tok::LParen => ops.push(Tok::LParen),
            Tok::RParen => loop {
                match ops.pop() {
                    Some(Tok::LParen) => break,
                    Some(x) => out.push(x),
                    None => return Err("여는 괄호 없음".into()),
                }
            },
        }
    }
    while let Some(t) = ops.pop() {
        if t == Tok::LParen {
            return Err("닫는 괄호 없음".into());
        }
        out.push(t);
    }
    Ok(out)
}

/// 후위 표기를 계산한다. 넘침·0 나누기는 오류. 시간 O(n).
pub fn eval_postfix(toks: &[Tok]) -> Result<i64, String> {
    let mut st: ArrayStack<i64> = ArrayStack::new();
    for t in toks {
        match t {
            Tok::Num(v) => st.push(*v),
            Tok::Op(o) => {
                let b = st.pop().ok_or("피연산자 부족")?;
                let a = st.pop().ok_or("피연산자 부족")?;
                let r = match o {
                    '+' => a.checked_add(b),
                    '-' => a.checked_sub(b),
                    '*' => a.checked_mul(b),
                    '/' => a.checked_div(b),
                    _ => {
                        u32::try_from(b).ok().and_then(|e| a.checked_pow(e))
                    }
                };
                st.push(r.ok_or("넘침 또는 0 나누기")?);
            }
            _ => return Err("후위식에 괄호".into()),
        }
    }
    let v = st.pop().ok_or("빈 식")?;
    if st.is_empty() {
        Ok(v)
    } else {
        Err("피연산자 남음".into())
    }
}

/// 중위 수식 문자열을 계산한다.
pub fn eval(s: &str) -> Result<i64, String> {
    eval_postfix(&to_postfix(&tokenize(s)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn brackets() {
        assert_eq!(check_brackets("", 10), Ok(()));
        assert_eq!(check_brackets("a[b(c)]{d}", 10), Ok(()));
        assert_eq!(
            check_brackets("(]", 10),
            Err(BracketError::Mismatch { pos: 1 })
        );
        assert_eq!(
            check_brackets(")", 10),
            Err(BracketError::Unopened { pos: 0 })
        );
        assert_eq!(
            check_brackets("x((", 10),
            Err(BracketError::Unclosed { pos: 2 })
        );
        assert_eq!(
            check_brackets("((((", 3),
            Err(BracketError::TooDeep { pos: 3 })
        );
    }

    /// 나이브 판정: 빈 짝 "()" "[]" "{}"를 더 없을 때까지 지운다.
    fn naive_ok(s: &str) -> bool {
        let mut t: String = s.to_string();
        loop {
            let u = t.replace("()", "").replace("[]", "").replace("{}", "");
            if u == t {
                return t.is_empty();
            }
            t = u;
        }
    }

    #[test]
    fn brackets_random_against_naive() {
        let mut rng = Rng::new(11);
        let al = ['(', ')', '[', ']', '{', '}'];
        for _ in 0..5_000 {
            let n = rng.below(12) as usize;
            let s: String =
                (0..n).map(|_| al[rng.below(6) as usize]).collect();
            assert_eq!(
                check_brackets(&s, 100).is_ok(),
                naive_ok(&s),
                "{s}"
            );
        }
    }

    #[test]
    fn expressions() {
        assert_eq!(eval("1 + 2 * 3"), Ok(7));
        assert_eq!(eval("(1 + 2) * 3"), Ok(9));
        assert_eq!(eval("10 - 4 - 3"), Ok(3));
        assert_eq!(eval("2 ^ 3 ^ 2"), Ok(512));
        assert_eq!(eval("100 / 7 / 2"), Ok(7));
        assert!(eval("1 / 0").is_err());
        assert!(eval("(1 + 2").is_err());
        assert!(eval("1 +").is_err());
        assert!(eval("9223372036854775807 + 1").is_err());
    }

    /// 재귀 하강 계산기(나이브 기준)와 비교한다.
    fn rd(t: &[Tok], i: &mut usize) -> Option<i64> {
        let mut v = term(t, i)?;
        while let Some(Tok::Op(o @ ('+' | '-'))) = t.get(*i) {
            *i += 1;
            let r = term(t, i)?;
            v = if *o == '+' {
                v.checked_add(r)?
            } else {
                v.checked_sub(r)?
            };
        }
        Some(v)
    }
    fn term(t: &[Tok], i: &mut usize) -> Option<i64> {
        let mut v = atom(t, i)?;
        while let Some(Tok::Op(o @ ('*' | '/'))) = t.get(*i) {
            *i += 1;
            let r = atom(t, i)?;
            v = if *o == '*' {
                v.checked_mul(r)?
            } else {
                v.checked_div(r)?
            };
        }
        Some(v)
    }
    fn atom(t: &[Tok], i: &mut usize) -> Option<i64> {
        match t.get(*i)? {
            Tok::Num(v) => {
                *i += 1;
                Some(*v)
            }
            Tok::LParen => {
                *i += 1;
                let v = rd(t, i)?;
                if t.get(*i) != Some(&Tok::RParen) {
                    return None;
                }
                *i += 1;
                Some(v)
            }
            _ => None,
        }
    }

    fn gen(rng: &mut Rng, d: u32) -> String {
        if d == 0 || rng.below(3) == 0 {
            return rng.below(50).to_string();
        }
        let ops = ['+', '-', '*', '/'];
        let o = ops[rng.below(4) as usize];
        let a = gen(rng, d - 1);
        let b = gen(rng, d - 1);
        if rng.below(2) == 0 {
            format!("({a} {o} {b})")
        } else {
            format!("{a} {o} {b}")
        }
    }

    #[test]
    fn random_against_recursive_descent() {
        let mut rng = Rng::new(5);
        for _ in 0..3_000 {
            let s = gen(&mut rng, 4);
            let t = tokenize(&s).unwrap();
            let mut i = 0;
            let want = rd(&t, &mut i).filter(|_| i == t.len());
            assert_eq!(eval(&s).ok(), want, "{s}");
        }
    }
}
