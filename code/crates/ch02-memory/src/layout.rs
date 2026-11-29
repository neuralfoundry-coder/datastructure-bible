//! 구조체 배치 계산기: `#[repr(C)]` 규칙을 그대로 흉내 낸다.

/// `addr`를 `align`의 배수로 올림한다. `align`은 2의 거듭제곱.
/// 비트 연산 한 번이므로 O(1).
pub fn align_up(addr: usize, align: usize) -> usize {
    assert!(align.is_power_of_two(), "align must be 2^k");
    (addr + align - 1) & !(align - 1)
}

/// 필드 하나의 크기와 정렬.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// 바이트 단위 크기.
    pub size: usize,
    /// 정렬 요구(2의 거듭제곱).
    pub align: usize,
}

/// 배치 결과: 필드별 오프셋, 전체 크기, 전체 정렬.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// 각 필드의 시작 오프셋(선언 순서).
    pub offsets: Vec<usize>,
    /// 끝 패딩까지 포함한 크기.
    pub size: usize,
    /// 구조체 정렬 = 필드 정렬의 최댓값.
    pub align: usize,
}

/// C 규칙: 선언 순서대로 놓되 각 필드를 자기 정렬로 올리고,
/// 끝에서 전체 크기를 구조체 정렬로 올린다. O(필드 수).
pub fn place_c(fields: &[Field]) -> Placement {
    let mut off = 0;
    let mut align = 1;
    let mut offsets = Vec::with_capacity(fields.len());
    for f in fields {
        off = align_up(off, f.align);
        offsets.push(off);
        off += f.size;
        align = align.max(f.align);
    }
    Placement {
        offsets,
        size: align_up(off, align),
        align,
    }
}

/// 정렬이 큰 필드부터 놓으면 패딩이 최소가 된다(필드 크기가
/// 자기 정렬의 배수일 때). Rust 기본 배치가 쓰는 휴리스틱과
/// 같은 생각이다. 원래 인덱스 순서를 돌려준다. O(k log k).
pub fn reorder_by_align(fields: &[Field]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..fields.len()).collect();
    idx.sort_by(|&a, &b| fields[b].align.cmp(&fields[a].align));
    idx
}

/// 낭비된 패딩 바이트 수.
pub fn padding(fields: &[Field], p: &Placement) -> usize {
    p.size - fields.iter().map(|f| f.size).sum::<usize>()
}

/// 캐시 라인(여기서는 64바이트)에 맞춰 정렬한 래퍼.
/// 서로 다른 스레드가 쓰는 값을 다른 라인에 두어 거짓 공유를
/// 막는다. 크기는 최소 64바이트가 된다.
#[repr(C, align(64))]
#[derive(Debug, Default)]
pub struct CachePadded<T>(pub T);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::alloc::Layout;
    use std::mem::{align_of, offset_of, size_of};

    #[repr(C)]
    struct Bad {
        a: u8,
        b: u64,
        c: u8,
    }

    #[repr(C)]
    struct Good {
        b: u64,
        a: u8,
        c: u8,
    }

    fn f<T>() -> Field {
        Field {
            size: size_of::<T>(),
            align: align_of::<T>(),
        }
    }

    #[test]
    fn align_up_matches_naive() {
        let mut rng = XorShift(42);
        for _ in 0..10_000 {
            let addr = (rng.next() % 100_000) as usize;
            let align = 1usize << (rng.next() % 13);
            let mut naive = addr;
            while naive % align != 0 {
                naive += 1;
            }
            assert_eq!(align_up(addr, align), naive);
        }
    }

    #[test]
    fn matches_compiler_repr_c() {
        let bad = place_c(&[f::<u8>(), f::<u64>(), f::<u8>()]);
        assert_eq!(bad.size, size_of::<Bad>());
        assert_eq!(bad.size, 24);
        assert_eq!(bad.offsets[1], offset_of!(Bad, b));
        assert_eq!(bad.offsets[2], offset_of!(Bad, c));
        let good = place_c(&[f::<u64>(), f::<u8>(), f::<u8>()]);
        assert_eq!(good.size, size_of::<Good>());
        assert_eq!(good.size, 16);
    }

    #[test]
    fn matches_std_layout_extend() {
        let mut rng = XorShift(7);
        for _ in 0..2_000 {
            let k = 1 + (rng.next() % 8) as usize;
            let fields: Vec<Field> = (0..k)
                .map(|_| {
                    let align = 1usize << (rng.next() % 4);
                    let size = align * (1 + (rng.next() % 3) as usize);
                    Field { size, align }
                })
                .collect();
            let mine = place_c(&fields);
            let mut lay = Layout::from_size_align(0, 1).unwrap();
            let mut offs = Vec::new();
            for fl in &fields {
                let l = Layout::from_size_align(fl.size, fl.align).unwrap();
                let (nl, off) = lay.extend(l).unwrap();
                lay = nl;
                offs.push(off);
            }
            let lay = lay.pad_to_align();
            assert_eq!(mine.offsets, offs);
            assert_eq!(mine.size, lay.size());
            assert_eq!(mine.align, lay.align());
        }
    }

    #[test]
    fn reordering_never_worse() {
        let mut rng = XorShift(99);
        for _ in 0..2_000 {
            let k = 1 + (rng.next() % 8) as usize;
            let fields: Vec<Field> = (0..k)
                .map(|_| {
                    let a = 1usize << (rng.next() % 4);
                    Field { size: a, align: a }
                })
                .collect();
            let before = place_c(&fields);
            let order = reorder_by_align(&fields);
            let sorted: Vec<Field> =
                order.iter().map(|&i| fields[i]).collect();
            let after = place_c(&sorted);
            assert!(after.size <= before.size);
            assert!(padding(&sorted, &after) < after.align);
        }
    }

    #[test]
    fn cache_padded_is_one_line() {
        assert_eq!(align_of::<CachePadded<u8>>(), 64);
        assert_eq!(size_of::<CachePadded<u64>>(), 64);
        assert_eq!(size_of::<CachePadded<[u8; 65]>>(), 128);
    }

    #[test]
    fn option_box_has_no_overhead() {
        // 널 포인터 최적화: None을 널 주소로 표현한다.
        assert_eq!(size_of::<Option<Box<u64>>>(), size_of::<usize>());
        assert_eq!(size_of::<Option<u64>>(), 16);
    }
}
