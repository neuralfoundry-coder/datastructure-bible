//! ABA 문제를 결정적으로 재현하는 한 스레드 모형.
//!
//! 진짜 스레드 대신 "읽기"와 "CAS"를 따로 호출해 선점(preemption)을
//! 흉내 낸다. 꼬리표가 없으면 CAS가 잘못 성공해 스택이 깨진다.

/// 인덱스 연결 스택의 한 상태. `next[i]`는 노드 i의 다음 노드.
#[derive(Clone, Debug)]
pub struct Model {
    pub head: Option<usize>,
    pub tag: u32,
    pub next: Vec<Option<usize>>,
}

impl Model {
    /// 노드 0..n을 0이 맨 위가 되도록 쌓는다.
    pub fn new(n: usize) -> Self {
        let next = (0..n).map(|i| (i + 1 < n).then_some(i + 1)).collect();
        Model {
            head: (n > 0).then_some(0),
            tag: 0,
            next,
        }
    }

    /// 한 번에 끝나는(방해 없는) pop.
    pub fn pop(&mut self) -> Option<usize> {
        let h = self.head?;
        self.head = self.next[h];
        self.tag += 1;
        Some(h)
    }

    /// 한 번에 끝나는 push.
    pub fn push(&mut self, n: usize) {
        self.next[n] = self.head;
        self.head = Some(n);
        self.tag += 1;
    }

    /// 꼬리표 없이 head만 비교하는 CAS.
    pub fn cas_plain(
        &mut self,
        old: Option<usize>,
        new: Option<usize>,
    ) -> bool {
        if self.head == old {
            self.head = new;
            self.tag += 1;
            true
        } else {
            false
        }
    }

    /// (head, 꼬리표)를 함께 비교하는 CAS.
    pub fn cas_tagged(
        &mut self,
        old: (Option<usize>, u32),
        new: Option<usize>,
    ) -> bool {
        if (self.head, self.tag) == old {
            self.head = new;
            self.tag += 1;
            true
        } else {
            false
        }
    }

    /// head에서 따라갈 수 있는 노드 목록(순환이면 n+1개에서 멈춘다).
    pub fn walk(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut cur = self.head;
        while let Some(c) = cur {
            out.push(c);
            if out.len() > self.next.len() {
                break;
            }
            cur = self.next[c];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A: head=0, next=1을 읽고 멈춘다. B: 0, 1을 꺼내 쓰고 0을
    /// 되돌린다(1은 다른 곳에서 사용 중). A가 깨어나 CAS(0→1).
    fn scenario(tagged: bool) -> (bool, Model) {
        let mut m = Model::new(3); // 0 -> 1 -> 2
        let (a_head, a_tag) = (m.head, m.tag);
        let a_next = m.next[a_head.unwrap()];
        // 스레드 B
        let x = m.pop().unwrap(); // 0
        let _y = m.pop().unwrap(); // 1: B가 계속 쓰는 중
        m.push(x); // 0 -> 2
                   // 스레드 A 재개
        let ok = if tagged {
            m.cas_tagged((a_head, a_tag), a_next)
        } else {
            m.cas_plain(a_head, a_next)
        };
        (ok, m)
    }

    #[test]
    fn plain_cas_corrupts() {
        let (ok, m) = scenario(false);
        assert!(ok, "ABA: 꼬리표 없는 CAS는 성공해 버린다");
        // head가 B가 쓰는 중인 노드 1을 가리킨다.
        assert_eq!(m.head, Some(1));
    }

    #[test]
    fn tagged_cas_detects() {
        let (ok, m) = scenario(true);
        assert!(!ok);
        assert_eq!(m.walk(), vec![0, 2]);
    }
}
