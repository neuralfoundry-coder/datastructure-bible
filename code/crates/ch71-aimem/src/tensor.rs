//! 보폭 기반 텐서 뷰. 데이터는 `Rc<[T]>`로 공유하고,
//! 전치·슬라이스·브로드캐스트는 메타데이터만 바꾼다($O(rank)$).

use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Tensor<T> {
    data: Rc<[T]>,
    pub shape: Vec<usize>,
    pub strides: Vec<isize>,
    pub offset: usize,
}

/// 행 우선(C 순서) 보폭: 마지막 축이 1.
pub fn row_major_strides(shape: &[usize]) -> Vec<isize> {
    let mut s = vec![0isize; shape.len()];
    let mut acc = 1isize;
    for i in (0..shape.len()).rev() {
        s[i] = acc;
        acc *= shape[i] as isize;
    }
    s
}

impl<T: Clone> Tensor<T> {
    pub fn from_vec(data: Vec<T>, shape: &[usize]) -> Self {
        assert_eq!(data.len(), shape.iter().product::<usize>());
        Tensor {
            data: data.into(),
            shape: shape.to_vec(),
            strides: row_major_strides(shape),
            offset: 0,
        }
    }

    pub fn numel(&self) -> usize {
        self.shape.iter().product()
    }

    /// 다차원 인덱스 -> 평면 오프셋. $O(rank)$.
    pub fn index_of(&self, idx: &[usize]) -> usize {
        assert_eq!(idx.len(), self.shape.len());
        let mut off = self.offset as isize;
        for ((&i, &n), &s) in idx.iter().zip(&self.shape).zip(&self.strides)
        {
            assert!(i < n, "인덱스 범위 밖");
            off += i as isize * s;
        }
        off as usize
    }

    pub fn get(&self, idx: &[usize]) -> &T {
        &self.data[self.index_of(idx)]
    }

    /// 두 축을 맞바꾼다. 복사 없음.
    pub fn transpose(&self, a: usize, b: usize) -> Self {
        let mut t = self.clone();
        t.shape.swap(a, b);
        t.strides.swap(a, b);
        t
    }

    /// 축 `ax`에서 [lo, hi) 구간만 보는 뷰. 복사 없음.
    pub fn narrow(&self, ax: usize, lo: usize, hi: usize) -> Self {
        assert!(lo <= hi && hi <= self.shape[ax]);
        let mut t = self.clone();
        t.offset =
            (t.offset as isize + lo as isize * t.strides[ax]) as usize;
        t.shape[ax] = hi - lo;
        t
    }

    /// 크기 1인 축을 n으로 늘린다(보폭 0). 복사 없음.
    pub fn broadcast(&self, ax: usize, n: usize) -> Self {
        assert_eq!(self.shape[ax], 1);
        let mut t = self.clone();
        t.shape[ax] = n;
        t.strides[ax] = 0;
        t
    }

    /// 행 우선으로 연속인가? 연속이면 reshape가 공짜다.
    pub fn is_contiguous(&self) -> bool {
        let want = row_major_strides(&self.shape);
        self.shape
            .iter()
            .zip(self.strides.iter().zip(&want))
            .all(|(&n, (s, w))| n <= 1 || s == w)
    }

    /// 논리 순서(행 우선)대로 원소를 모은다. $O(numel)$.
    pub fn to_vec(&self) -> Vec<T> {
        let n = self.numel();
        let mut out = Vec::with_capacity(n);
        let mut idx = vec![0usize; self.shape.len()];
        for _ in 0..n {
            out.push(self.get(&idx).clone());
            for d in (0..idx.len()).rev() {
                idx[d] += 1;
                if idx[d] < self.shape[d] {
                    break;
                }
                idx[d] = 0;
            }
        }
        out
    }

    /// 연속 메모리로 복사한 새 텐서.
    pub fn contiguous(&self) -> Self {
        if self.is_contiguous() && self.offset == 0 {
            return self.clone();
        }
        Tensor::from_vec(self.to_vec(), &self.shape)
    }

    /// 원소 수를 유지하며 모양을 바꾼다. 연속일 때만 뷰로,
    /// 아니면 먼저 복사한다(PyTorch의 reshape와 같은 규칙).
    pub fn reshape(&self, shape: &[usize]) -> Self {
        assert_eq!(shape.iter().product::<usize>(), self.numel());
        let base = if self.is_contiguous() {
            self.clone()
        } else {
            self.contiguous()
        };
        Tensor {
            data: base.data,
            shape: shape.to_vec(),
            strides: row_major_strides(shape),
            offset: base.offset,
        }
    }

    /// 두 뷰가 같은 버퍼를 공유하는가.
    pub fn shares_storage(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.data, &other.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose_matches_naive() {
        let (r, c) = (3, 5);
        let v: Vec<i32> = (0..15).collect();
        let t = Tensor::from_vec(v.clone(), &[r, c]);
        let tt = t.transpose(0, 1);
        assert!(tt.shares_storage(&t));
        assert!(!tt.is_contiguous());
        let mut naive = vec![0; 15];
        for i in 0..r {
            for j in 0..c {
                naive[j * r + i] = v[i * c + j];
            }
        }
        assert_eq!(tt.to_vec(), naive);
        assert!(!tt.reshape(&[15]).shares_storage(&t));
        assert!(t.reshape(&[5, 3]).shares_storage(&t));
    }

    #[test]
    fn nchw_to_nhwc_roundtrip() {
        let shape = [2, 3, 4, 5];
        let v: Vec<u32> = (0..120).collect();
        let nchw = Tensor::from_vec(v.clone(), &shape);
        // NCHW -> NHWC: 축 순서 (0, 2, 3, 1)
        let nhwc = nchw.transpose(1, 2).transpose(2, 3).contiguous();
        assert_eq!(nhwc.shape, vec![2, 4, 5, 3]);
        for n in 0..2 {
            for c in 0..3 {
                for h in 0..4 {
                    for w in 0..5 {
                        assert_eq!(
                            nhwc.get(&[n, h, w, c]),
                            nchw.get(&[n, c, h, w])
                        );
                    }
                }
            }
        }
        let back = nhwc.transpose(2, 3).transpose(1, 2).contiguous();
        assert_eq!(back.to_vec(), v);
    }

    #[test]
    fn narrow_and_broadcast() {
        let t = Tensor::from_vec((0..12).collect::<Vec<i32>>(), &[3, 4]);
        let s = t.narrow(1, 1, 3).narrow(0, 1, 3);
        assert_eq!(s.to_vec(), vec![5, 6, 9, 10]);
        let row = Tensor::from_vec(vec![7, 8], &[1, 2]).broadcast(0, 3);
        assert_eq!(row.to_vec(), vec![7, 8, 7, 8, 7, 8]);
    }
}
