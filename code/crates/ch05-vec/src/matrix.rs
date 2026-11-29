//! 1차원 Vec 위에 얹은 2차원 행렬(행 우선/열 우선).

/// 저장 순서.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// 같은 행의 원소가 이웃한다(C, Rust 관례).
    RowMajor,
    /// 같은 열의 원소가 이웃한다(Fortran, MATLAB 관례).
    ColMajor,
}

/// `rows x cols` 행렬.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    order: Order,
    data: Vec<T>,
}

impl<T: Clone + Default> Matrix<T> {
    /// 기본값으로 채운 행렬. O(rows * cols).
    pub fn new(rows: usize, cols: usize, order: Order) -> Self {
        let n = rows.checked_mul(cols).expect("크기 넘침");
        Matrix {
            rows,
            cols,
            order,
            data: vec![T::default(); n],
        }
    }
}

impl<T> Matrix<T> {
    /// (r, c)의 1차원 오프셋. O(1).
    #[inline]
    pub fn offset(&self, r: usize, c: usize) -> usize {
        assert!(r < self.rows && c < self.cols, "범위 밖");
        match self.order {
            Order::RowMajor => r * self.cols + c,
            Order::ColMajor => c * self.rows + r,
        }
    }

    /// 원소 참조. O(1).
    pub fn get(&self, r: usize, c: usize) -> &T {
        &self.data[self.offset(r, c)]
    }

    /// 원소 가변 참조. O(1).
    pub fn get_mut(&mut self, r: usize, c: usize) -> &mut T {
        let i = self.offset(r, c);
        &mut self.data[i]
    }

    /// 행 수와 열 수.
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    /// 행 우선일 때 r행을 연속 슬라이스로 준다.
    pub fn row(&self, r: usize) -> Option<&[T]> {
        if self.order != Order::RowMajor || r >= self.rows {
            return None;
        }
        Some(&self.data[r * self.cols..(r + 1) * self.cols])
    }
}

impl Matrix<f64> {
    /// 저장 순서를 따라 연속으로 합한다(캐시 친화). O(n).
    pub fn sum_linear(&self) -> f64 {
        self.data.iter().sum()
    }

    /// 행 → 열 순 이중 루프로 합한다. 열 우선이면 띄엄띄엄
    /// 읽어 캐시를 낭비한다. O(n).
    pub fn sum_row_by_row(&self) -> f64 {
        let mut s = 0.0;
        for r in 0..self.rows {
            for c in 0..self.cols {
                s += *self.get(r, c);
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets() {
        let a: Matrix<i32> = Matrix::new(2, 3, Order::RowMajor);
        let b: Matrix<i32> = Matrix::new(2, 3, Order::ColMajor);
        assert_eq!(a.offset(1, 2), 5);
        assert_eq!(a.offset(1, 0), 3);
        assert_eq!(b.offset(1, 0), 1);
        assert_eq!(b.offset(0, 2), 4);
    }

    #[test]
    fn same_values_either_order() {
        let mut a = Matrix::new(30, 40, Order::RowMajor);
        let mut b = Matrix::new(30, 40, Order::ColMajor);
        for r in 0..30 {
            for c in 0..40 {
                *a.get_mut(r, c) = (r * 40 + c) as f64;
                *b.get_mut(r, c) = (r * 40 + c) as f64;
            }
        }
        assert_eq!(a.sum_linear(), b.sum_linear());
        assert_eq!(a.sum_row_by_row(), a.sum_linear());
        assert_eq!(a.row(1).unwrap()[0], 40.0);
        assert!(b.row(1).is_none());
    }

    #[test]
    #[should_panic]
    fn out_of_bounds_panics() {
        let a: Matrix<u8> = Matrix::new(2, 2, Order::RowMajor);
        let _ = a.get(0, 2); // 1차원으로는 범위 안이지만 거부
    }
}
