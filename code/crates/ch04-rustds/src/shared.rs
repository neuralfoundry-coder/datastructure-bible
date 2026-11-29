//! `Rc<RefCell<_>>`와 `Weak`로 만든 부모 포인터 트리.
//! 자식은 강한 참조(Rc), 부모는 약한 참조(Weak)로 가리켜
//! 참조 순환에 의한 누수를 막는다.
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// 트리 노드에 대한 공유 핸들.
pub type NodeRef<T> = Rc<TreeNode<T>>;

/// 값과 부모·자식 연결을 가진 노드.
pub struct TreeNode<T> {
    /// 내부 가변성으로 공유 중에도 값을 바꾼다.
    pub value: RefCell<T>,
    parent: RefCell<Weak<TreeNode<T>>>,
    children: RefCell<Vec<NodeRef<T>>>,
}

impl<T> TreeNode<T> {
    /// 부모 없는 새 노드. O(1).
    pub fn new(value: T) -> NodeRef<T> {
        Rc::new(TreeNode {
            value: RefCell::new(value),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    /// 부모를 업그레이드해 돌려준다(살아 있을 때만). O(1).
    pub fn parent(&self) -> Option<NodeRef<T>> {
        self.parent.borrow().upgrade()
    }

    /// 자식 수. O(1).
    pub fn child_count(&self) -> usize {
        self.children.borrow().len()
    }

    /// i번째 자식. O(1).
    pub fn child(&self, i: usize) -> Option<NodeRef<T>> {
        self.children.borrow().get(i).cloned()
    }
}

/// `child`를 `parent`의 마지막 자식으로 붙인다. O(1) 분할상환.
pub fn add_child<T>(parent: &NodeRef<T>, child: NodeRef<T>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(child);
}

/// 뿌리까지의 깊이. O(깊이).
pub fn depth<T>(node: &NodeRef<T>) -> usize {
    let mut d = 0;
    let mut cur = node.parent();
    while let Some(p) = cur {
        d += 1;
        cur = p.parent();
    }
    d
}

/// 서브트리 값의 합(전위 순회, 명시적 스택). O(n).
pub fn subtree_sum(root: &NodeRef<i64>) -> i64 {
    let mut stack = vec![Rc::clone(root)];
    let mut sum = 0;
    while let Some(n) = stack.pop() {
        sum += *n.value.borrow();
        stack.extend(n.children.borrow().iter().cloned());
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_links_and_counts() {
        let root = TreeNode::new(1i64);
        let a = TreeNode::new(2);
        let b = TreeNode::new(3);
        add_child(&root, Rc::clone(&a));
        add_child(&a, Rc::clone(&b));
        assert_eq!(depth(&b), 2);
        assert_eq!(subtree_sum(&root), 6);
        *b.value.borrow_mut() = 30;
        assert_eq!(subtree_sum(&root), 33);
        // root: 지역 변수 1 (자식들은 Weak로만 가리킨다)
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);
        // a: 지역 변수 + root의 자식 목록
        assert_eq!(Rc::strong_count(&a), 2);
    }

    #[test]
    fn no_leak_when_root_dropped() {
        let root = TreeNode::new(0i64);
        let leaf = TreeNode::new(1);
        add_child(&root, Rc::clone(&leaf));
        let weak_root = Rc::downgrade(&root);
        drop(root);
        // 부모가 해제되면 Weak 업그레이드는 None.
        assert!(weak_root.upgrade().is_none());
        assert!(leaf.parent().is_none());
        assert_eq!(Rc::strong_count(&leaf), 1);
    }

    #[test]
    #[should_panic]
    fn double_mutable_borrow_panics() {
        let n = TreeNode::new(5i64);
        let _g1 = n.value.borrow_mut();
        let _g2 = n.value.borrow_mut(); // 런타임 빌림 검사 실패
    }
}
