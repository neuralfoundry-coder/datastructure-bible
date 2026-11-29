//! 79장: unsafe 자료구조를 감사하고 검증하는 도구 상자.
//! - `ring`: unsafe 링 버퍼와 안전 불변식
//! - `fuzz`: 차분 퍼저, 반례 축소기
//! - `bounded`: 유계 전수 검사

pub mod bounded;
pub mod fuzz;
pub mod ring;

#[cfg(test)]
mod tests {
    use super::bounded::check_all;
    use super::fuzz::*;
    use super::ring::RingBuf;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn edge_cases() {
        let mut r: RingBuf<u8> = RingBuf::with_capacity(0);
        assert_eq!(r.push_back(1), Err(1));
        assert_eq!(r.pop_front(), None);
        let mut r = RingBuf::with_capacity(1);
        assert!(r.push_front(7).is_ok());
        assert_eq!(r.push_back(8), Err(8));
        assert_eq!(r.get(0), Some(&7));
        assert_eq!(r.get(1), None);
        assert_eq!(r.pop_back(), Some(7));
        assert!(r.is_empty());
    }

    #[test]
    fn random_ops_match_vecdeque() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for round in 0..2000 {
            let cap = (round % 7) + 1;
            let ops = decode(&rng.bytes(64));
            let mut a = RingBuf::with_capacity(cap);
            let mut b = Model::new(cap);
            assert_eq!(first_divergence(&ops, &mut a, &mut b), None);
        }
    }

    #[test]
    fn bounded_exhaustive_ok() {
        // 용량 3, 길이 6 이하 모든 연산열: 19,531개.
        let n = check_all(3, 6, RingBuf::<u8>::with_capacity);
        assert_eq!(n, Ok(19_531));
    }

    #[test]
    fn bounded_finds_shortest_bug() {
        let r = check_all(3, 4, BuggyRing::new);
        let ops = r.unwrap_err();
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[1], Op::PushFront(3));
    }

    #[test]
    fn fuzzer_finds_and_shrinks_bug() {
        let mut rng = Rng(42);
        let fails = |ops: &[Op]| {
            let mut m = Model::new(4);
            let mut b = BuggyRing::new(4);
            first_divergence(ops, &mut m, &mut b).is_some()
        };
        let mut found = None;
        for _ in 0..1000 {
            let ops = decode(&rng.bytes(40));
            if fails(&ops) {
                found = Some(ops);
                break;
            }
        }
        let big = found.expect("퍼저가 버그를 찾아야 한다");
        let small = shrink(big.clone(), fails);
        assert!(small.len() <= 2, "{small:?}");
        assert_eq!(small, vec![Op::PushBack(0), Op::PushFront(0)]);
        assert!(big.len() >= small.len());
    }

    /// drop 횟수를 세는 값: 누수·이중 해제를 잡는다.
    struct Counted(Rc<Cell<usize>>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn every_value_dropped_exactly_once() {
        let drops = Rc::new(Cell::new(0));
        let mut rng = Rng(7);
        let mut made = 0;
        {
            let mut r = RingBuf::with_capacity(5);
            for _ in 0..500 {
                match rng.next() % 4 {
                    0 | 1 => {
                        made += 1;
                        if r.push_back(Counted(drops.clone())).is_err() {
                            // Err로 돌아온 값은 여기서 drop된다.
                        }
                    }
                    2 => drop(r.pop_front()),
                    _ => drop(r.pop_back()),
                }
            }
            // r의 Drop이 남은 원소를 정리한다.
        }
        assert_eq!(drops.get(), made);
    }
}
