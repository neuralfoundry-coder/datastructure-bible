//! Rust가 막지 못하는 것: 참조 순환으로 인한 메모리 누수.
//!
//! `Rc`는 강한 참조 수가 0이 될 때 해제한다. 두 노드가 서로를 강하게
//! 가리키면 수가 영원히 0이 되지 않는다. 이것은 미정의 동작이 아니므로
//! 컴파일러가 막지 않는다. 부모 쪽 참조를 `Weak`로 두면 해결된다.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// 살아 있는 노드 수를 세는 카운터.
#[derive(Clone, Default)]
pub struct Live(Rc<Cell<usize>>);

impl Live {
    pub fn count(&self) -> usize {
        self.0.get()
    }
}

pub struct Node {
    pub name: &'static str,
    pub parent: RefCell<Option<Rc<Node>>>, // 강한 참조: 순환 위험
    pub weak_parent: RefCell<Weak<Node>>,  // 약한 참조: 안전
    pub children: RefCell<Vec<Rc<Node>>>,
    live: Live,
}

impl Node {
    pub fn new(name: &'static str, live: &Live) -> Rc<Node> {
        live.0.set(live.0.get() + 1);
        Rc::new(Node {
            name,
            parent: RefCell::new(None),
            weak_parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
            live: live.clone(),
        })
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.live.0.set(self.live.0.get() - 1);
    }
}

/// 부모–자식을 강한 참조로 양방향 연결한 트리를 만들고 버린다.
/// 반환값: 함수가 끝난 뒤에도 살아 있는(누수된) 노드 수.
pub fn strong_tree_leaks(n: usize) -> usize {
    let live = Live::default();
    {
        let root = Node::new("root", &live);
        for _ in 0..n {
            let c = Node::new("child", &live);
            *c.parent.borrow_mut() = Some(root.clone());
            root.children.borrow_mut().push(c);
        }
    }
    live.count()
}

/// 같은 트리를 부모 쪽은 약한 참조로 만든다.
pub fn weak_tree_leaks(n: usize) -> usize {
    let live = Live::default();
    {
        let root = Node::new("root", &live);
        for _ in 0..n {
            let c = Node::new("child", &live);
            *c.weak_parent.borrow_mut() = Rc::downgrade(&root);
            root.children.borrow_mut().push(c);
        }
        let c0 = root.children.borrow()[0].clone();
        let p = c0.weak_parent.borrow().upgrade();
        assert_eq!(p.map(|p| p.name), Some("root"));
    }
    live.count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_cycle_leaks_everything() {
        assert_eq!(strong_tree_leaks(3), 4);
        assert_eq!(strong_tree_leaks(0), 0); // 자식이 없으면 순환도 없다
    }

    #[test]
    fn weak_parent_frees_everything() {
        assert_eq!(weak_tree_leaks(3), 0);
        assert_eq!(weak_tree_leaks(1000), 0);
    }

    #[test]
    fn dangling_weak_upgrade_is_none() {
        let live = Live::default();
        let w = {
            let n = Node::new("x", &live);
            Rc::downgrade(&n)
        };
        assert!(w.upgrade().is_none()); // 해제 후 사용 대신 None
        assert_eq!(live.count(), 0);
    }
}
