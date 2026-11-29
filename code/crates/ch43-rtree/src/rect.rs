//! 축 정렬 사각형(MBR, minimum bounding rectangle).

/// 2차원 축 정렬 사각형. `min <= max` 를 항상 지킨다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Rect {
    /// 두 모서리로 사각형을 만든다. 좌표 순서는 상관없다.
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Rect {
            min: [x0.min(x1), y0.min(y1)],
            max: [x0.max(x1), y0.max(y1)],
        }
    }

    /// 점 하나짜리(넓이 0) 사각형.
    pub fn point(x: f64, y: f64) -> Self {
        Rect {
            min: [x, y],
            max: [x, y],
        }
    }

    /// 넓이. O(1).
    pub fn area(&self) -> f64 {
        (self.max[0] - self.min[0]) * (self.max[1] - self.min[1])
    }

    /// 둘레의 절반(R*-트리의 margin). O(1).
    pub fn margin(&self) -> f64 {
        (self.max[0] - self.min[0]) + (self.max[1] - self.min[1])
    }

    /// 두 사각형을 모두 덮는 가장 작은 사각형.
    pub fn union(&self, o: &Rect) -> Rect {
        Rect {
            min: [self.min[0].min(o.min[0]), self.min[1].min(o.min[1])],
            max: [self.max[0].max(o.max[0]), self.max[1].max(o.max[1])],
        }
    }

    /// 경계를 포함해 겹치면 참.
    pub fn intersects(&self, o: &Rect) -> bool {
        self.min[0] <= o.max[0]
            && o.min[0] <= self.max[0]
            && self.min[1] <= o.max[1]
            && o.min[1] <= self.max[1]
    }

    /// `o` 가 통째로 안에 들어 있으면 참.
    pub fn contains(&self, o: &Rect) -> bool {
        self.min[0] <= o.min[0]
            && self.min[1] <= o.min[1]
            && o.max[0] <= self.max[0]
            && o.max[1] <= self.max[1]
    }

    /// 겹치는 부분의 넓이(겹치지 않으면 0).
    pub fn overlap(&self, o: &Rect) -> f64 {
        let w = self.max[0].min(o.max[0]) - self.min[0].max(o.min[0]);
        let h = self.max[1].min(o.max[1]) - self.min[1].max(o.min[1]);
        if w <= 0.0 || h <= 0.0 {
            0.0
        } else {
            w * h
        }
    }

    /// `o` 를 넣으려면 늘어나야 하는 넓이.
    pub fn enlargement(&self, o: &Rect) -> f64 {
        self.union(o).area() - self.area()
    }

    /// 점 `p` 에서 사각형까지 거리의 제곱(MINDIST). 안이면 0.
    pub fn min_dist2(&self, p: [f64; 2]) -> f64 {
        let mut d = 0.0;
        for k in 0..2 {
            let v = if p[k] < self.min[k] {
                self.min[k] - p[k]
            } else if p[k] > self.max[k] {
                p[k] - self.max[k]
            } else {
                0.0
            };
            d += v * v;
        }
        d
    }

    /// 중심 좌표.
    pub fn center(&self) -> [f64; 2] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
        ]
    }
}
