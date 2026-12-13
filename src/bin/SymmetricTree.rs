struct Solution;
type Node = Option<Rc<RefCell<TreeNode>>>;

fn main() {
    let mut a = make_node(1);
    let mut b = make_node(2);
    let mut c = make_node(2);

    add_left(&mut b, None);
    add_right(&mut b, make_node(3));

    add_left(&mut c, make_node(3));

    add_left(&mut a,b);
    add_right(&mut a,c);

    println!("{}", Solution::is_symmetric(a))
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

// Definition for a binary tree node.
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
      right: None
    }
  }
}

//IMPORTANT!! Submit Code Region Begin(Do not remove this line)

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let mut to_check : VecDeque<Option<Rc<RefCell<TreeNode>>>> = VecDeque::from([root]);

        while ! to_check.iter().all(|node| node.is_none()) {
            let mut children : VecDeque<Option<Rc<RefCell<TreeNode>>>> = VecDeque::new();

            while let Some(node) = to_check.pop_front() {
                if let Some(d) = node {
                    children.push_back(d.borrow().left.clone());
                    children.push_back(d.borrow().right.clone());
                } else {
                    children.push_back(None);
                    children.push_back(None);
                }
            }

            for i in 0..children.len() / 2 {

                match (children[i].clone(), children[children.len() -1 -i ].clone()) {
                    (None, None) => {},
                    (Some(_), None) | (None, Some(_)) => { return false }
                    (Some(a), Some(b)) => {
                        if a.borrow().val != b.borrow().val {
                            return false;
                        }
                    }

                    _ => return false
                }
            }
            to_check = children;

        }

        true
    }
}
//IMPORTANT!! Submit Code Region End(Do not remove this line)