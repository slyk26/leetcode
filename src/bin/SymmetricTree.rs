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
use std::rc::Rc;

impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let Some(root) = root else {
            return true;
        };

        let (left, right) = {
            let node = root.borrow();
            (node.left.clone(), node.right.clone())
        };

        let mut stack = vec![(left, right)];

        while let Some((left, right)) = stack.pop() {
            match (left, right) {
                (None, None) => {}
                (Some(a), Some(b)) => {
                    let (a_left, a_right, a_val) = {
                        let node = a.borrow();
                        (node.left.clone(), node.right.clone(), node.val)
                    };
                    let (b_left, b_right, b_val) = {
                        let node = b.borrow();
                        (node.left.clone(), node.right.clone(), node.val)
                    };

                    if a_val != b_val {
                        return false;
                    }

                    stack.push((a_left, b_right));
                    stack.push((a_right, b_left));
                }
                _ => return false,
            }
        }

        true
    }
}
//IMPORTANT!! Submit Code Region End(Do not remove this line)