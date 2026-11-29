//! 일반 트리(자식 수 제한 없음)의 세 가지 표현법.
//!
//! 노드는 `0..n` 정수 번호로 부르고, 값 `T`는 별도 벡터에 둔다.
use std::collections::VecDeque;

/// 부모 배열: `parent[v]`가 v의 부모, 루트는 `None`.
/// 공간 O(n). 부모 찾기 O(1), 자식 나열 O(n).
#[derive(Debug, Clone, PartialEq)]
pub struct ParentArray<T> {
    pub val: Vec<T>,
    pub parent: Vec<Option<usize>>,
}

/// 자식 리스트: `children[v]`에 v의 자식들을 왼쪽부터 담는다.
/// 공간 O(n). 자식 나열 O(차수), 부모 찾기는 따로 저장해야 한다.
#[derive(Debug, Clone, PartialEq)]
pub struct ChildList<T> {
    pub val: Vec<T>,
    pub root: usize,
    pub children: Vec<Vec<usize>>,
}

/// 왼쪽 자식 오른쪽 형제(LCRS): 노드마다 포인터 두 개.
/// 공간 O(n), 노드 크기 고정. k번째 자식 접근 O(k).
#[derive(Debug, Clone, PartialEq)]
pub struct Lcrs<T> {
    pub val: Vec<T>,
    pub root: usize,
    pub first_child: Vec<Option<usize>>,
    pub next_sibling: Vec<Option<usize>>,
}

/// 부모 배열이 올바른 트리인지(루트 하나, 순환 없음) 검사한다.
/// O(n): 각 노드에서 루트로 올라가며 방문 표시를 재사용한다.
pub fn is_valid_tree(parent: &[Option<usize>]) -> bool {
    let n = parent.len();
    let roots = parent.iter().filter(|p| p.is_none()).count();
    if n == 0 || roots != 1 {
        return false;
    }
    // 0 = 미방문, 1 = 현재 경로 위, 2 = 루트까지 이어짐 확인
    let mut state = vec![0u8; n];
    for s in 0..n {
        let mut path = Vec::new();
        let mut v = s;
        loop {
            match state[v] {
                2 => break,
                1 => return false, // 순환
                _ => {}
            }
            state[v] = 1;
            path.push(v);
            match parent[v] {
                None => break,
                Some(p) if p < n => v = p,
                Some(_) => return false,
            }
        }
        for u in path {
            state[u] = 2;
        }
    }
    true
}

impl<T: Clone> ParentArray<T> {
    /// 자식 리스트로 변환. 자식 순서는 번호가 작은 것부터. O(n).
    pub fn to_child_list(&self) -> ChildList<T> {
        let n = self.val.len();
        let mut children = vec![Vec::new(); n];
        let mut root = 0;
        for v in 0..n {
            match self.parent[v] {
                Some(p) => children[p].push(v),
                None => root = v,
            }
        }
        ChildList {
            val: self.val.clone(),
            root,
            children,
        }
    }

    /// 노드 v의 깊이(루트 = 0). O(깊이).
    pub fn depth(&self, mut v: usize) -> usize {
        let mut d = 0;
        while let Some(p) = self.parent[v] {
            v = p;
            d += 1;
        }
        d
    }
}

impl<T: Clone> ChildList<T> {
    /// LCRS로 변환. 첫 자식 → first_child, 다음 형제 → next_sibling.
    pub fn to_lcrs(&self) -> Lcrs<T> {
        let n = self.val.len();
        let mut fc = vec![None; n];
        let mut ns = vec![None; n];
        for v in 0..n {
            let ch = &self.children[v];
            fc[v] = ch.first().copied();
            for w in ch.windows(2) {
                ns[w[0]] = Some(w[1]);
            }
        }
        Lcrs {
            val: self.val.clone(),
            root: self.root,
            first_child: fc,
            next_sibling: ns,
        }
    }

    /// 부모 배열로 변환. O(n).
    pub fn to_parent_array(&self) -> ParentArray<T> {
        let mut parent = vec![None; self.val.len()];
        for (v, ch) in self.children.iter().enumerate() {
            for &c in ch {
                parent[c] = Some(v);
            }
        }
        ParentArray {
            val: self.val.clone(),
            parent,
        }
    }

    /// 전위 순회(재귀 없이 명시적 스택). O(n).
    pub fn preorder(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.val.len());
        let mut stack = vec![self.root];
        while let Some(v) = stack.pop() {
            out.push(v);
            // 왼쪽 자식이 먼저 나오도록 거꾸로 넣는다.
            stack.extend(self.children[v].iter().rev());
        }
        out
    }

    /// 후위 순회: (노드, 다음에 볼 자식 번호) 프레임 스택. O(n).
    pub fn postorder(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.val.len());
        let mut stack = vec![(self.root, 0usize)];
        while let Some(top) = stack.last_mut() {
            let (v, i) = *top;
            if i < self.children[v].len() {
                top.1 += 1;
                stack.push((self.children[v][i], 0));
            } else {
                out.push(v);
                stack.pop();
            }
        }
        out
    }

    /// 레벨 순서(너비 우선) 순회. O(n).
    pub fn level_order(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.val.len());
        let mut q = VecDeque::from([self.root]);
        while let Some(v) = q.pop_front() {
            out.push(v);
            q.extend(self.children[v].iter().copied());
        }
        out
    }

    /// 트리의 높이(루트만 있으면 0). 후위 순회로 O(n).
    pub fn height(&self) -> usize {
        let mut h = vec![0usize; self.val.len()];
        for v in self.postorder() {
            h[v] = self.children[v]
                .iter()
                .map(|&c| h[c] + 1)
                .max()
                .unwrap_or(0);
        }
        h[self.root]
    }
}

impl<T: Clone> Lcrs<T> {
    /// LCRS 위의 전위 순회: 일반 트리의 전위와 같다.
    pub fn preorder(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![self.root];
        while let Some(v) = stack.pop() {
            out.push(v);
            if let Some(s) = self.next_sibling[v] {
                stack.push(s);
            }
            if let Some(c) = self.first_child[v] {
                stack.push(c);
            }
        }
        out
    }

    /// 자식 리스트로 되돌린다. O(n).
    pub fn to_child_list(&self) -> ChildList<T> {
        let n = self.val.len();
        let mut children = vec![Vec::new(); n];
        for (v, ch) in children.iter_mut().enumerate() {
            let mut c = self.first_child[v];
            while let Some(x) = c {
                ch.push(x);
                c = self.next_sibling[x];
            }
        }
        ChildList {
            val: self.val.clone(),
            root: self.root,
            children,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    /// 무작위 트리: 노드 v(>0)의 부모를 0..v에서 고른다.
    fn random_parent(n: usize, rng: &mut XorShift) -> ParentArray<u32> {
        let mut parent = vec![None; n];
        for (v, p) in parent.iter_mut().enumerate().skip(1) {
            *p = Some(rng.below(v));
        }
        ParentArray {
            val: (0..n as u32).collect(),
            parent,
        }
    }

    /// 나이브 재귀 전위·후위(기준 구현).
    fn naive(
        cl: &ChildList<u32>,
        v: usize,
        pre: &mut Vec<usize>,
        post: &mut Vec<usize>,
    ) {
        pre.push(v);
        for &c in &cl.children[v] {
            naive(cl, c, pre, post);
        }
        post.push(v);
    }

    #[test]
    fn single_node() {
        let pa = ParentArray {
            val: vec!['A'],
            parent: vec![None],
        };
        let cl = pa.to_child_list();
        assert_eq!(cl.preorder(), vec![0]);
        assert_eq!(cl.postorder(), vec![0]);
        assert_eq!(cl.height(), 0);
    }

    #[test]
    fn validity() {
        assert!(is_valid_tree(&[None, Some(0), Some(0)]));
        assert!(!is_valid_tree(&[]));
        assert!(!is_valid_tree(&[None, None]));
        assert!(!is_valid_tree(&[None, Some(2), Some(1)]));
        assert!(!is_valid_tree(&[None, Some(9)]));
    }

    #[test]
    fn random_round_trips() {
        let mut rng = XorShift(0x9e3779b97f4a7c15);
        for _ in 0..300 {
            let n = 1 + rng.below(60);
            let pa = random_parent(n, &mut rng);
            assert!(is_valid_tree(&pa.parent));
            let cl = pa.to_child_list();
            let lc = cl.to_lcrs();
            assert_eq!(cl.to_parent_array(), pa);
            assert_eq!(lc.to_child_list(), cl);
            let (mut pre, mut post) = (vec![], vec![]);
            naive(&cl, cl.root, &mut pre, &mut post);
            assert_eq!(cl.preorder(), pre);
            assert_eq!(lc.preorder(), pre);
            assert_eq!(cl.postorder(), post);
            // 레벨 순서는 깊이가 줄지 않아야 한다.
            let d: Vec<_> =
                cl.level_order().iter().map(|&v| pa.depth(v)).collect();
            assert!(d.windows(2).all(|w| w[0] <= w[1]));
            let h = (0..n).map(|v| pa.depth(v)).max().unwrap();
            assert_eq!(cl.height(), h);
        }
    }

    #[test]
    fn deep_path_no_stack_overflow() {
        let n = 1_000_000;
        let parent = (0..n)
            .map(|v| if v == 0 { None } else { Some(v - 1) })
            .collect();
        let pa = ParentArray {
            val: vec![(); n],
            parent,
        };
        let cl = pa.to_child_list();
        assert_eq!(cl.postorder().len(), n);
        assert_eq!(cl.height(), n - 1);
    }
}
