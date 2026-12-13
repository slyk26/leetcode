struct Solution;

type Node = Option<Rc<RefCell<TreeNode>>>;

fn main() {
    let mut p = make_node(1);
    add_left(&mut p, make_node(2));
    add_right(&mut p, make_node(3));

    let mut q = make_node(1);
    add_left(&mut q, make_node(2));
    add_right(&mut q, make_node(3));

    println!("{}", Solution::is_same_tree(p, q))
}

fn make_node(value: i32) -> Node {
    Some(Rc::new(RefCell::new(TreeNode::new(value))))
}

fn add_left(p: &mut Node, q: Node) {
    p.as_deref().unwrap().borrow_mut().left = q;
}

fn add_right(p: &mut Node, q: Node) {
    p.as_deref().unwrap().borrow_mut().right = q;
}

//Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

//IMPORTANT!! Submit Code Region Begin(Do not remove this line)
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

type NodePair = (Option<Rc<RefCell<TreeNode>>>, Option<Rc<RefCell<TreeNode>>>);

impl Solution {
    pub fn is_same_tree(p: Option<Rc<RefCell<TreeNode>>>, q: Option<Rc<RefCell<TreeNode>>>, ) -> bool {
        let mut to_check: VecDeque<NodePair> = VecDeque::from([(p, q)]);

        while let Some((a, b)) = to_check.pop_front() {
            match (a, b) {
                (None, None) => {}
                (Some(a), Some(b)) => {
                    if a.borrow().val != b.borrow().val {
                        return false;
                    }
                    let left_a = a.borrow().left.clone();
                    let left_b = b.borrow().left.clone();

                    let right_a = a.borrow().right.clone();
                    let right_b = b.borrow().right.clone();

                    to_check.push_back((left_a, left_b));
                    to_check.push_back((right_a, right_b));
                }
                _ => return false,
            }
        }
        true
    }
}
//IMPORTANT!! Submit Code Region End(Do not remove this line)
