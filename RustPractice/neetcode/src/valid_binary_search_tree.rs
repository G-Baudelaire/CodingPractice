use std::cell::RefCell;
use std::rc::Rc;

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

struct Solution;

impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        Self::inner(&root, &mut None)
    }

    fn inner(optional_node: &Option<Rc<RefCell<TreeNode>>>, minimum: &mut Option<i32>) -> bool {
        let Some(reference) = optional_node else {
            return true;
        };
        let node = reference.borrow();

        if !Self::inner(&node.left, minimum) {
            return false;
        };

        if let Some(i) = *minimum
            && node.val <= i
        {
            return false;
        };

        *minimum = Some(node.val);

        if !Self::inner(&node.right, minimum) {
            return false;
        };

        true
    }
}
