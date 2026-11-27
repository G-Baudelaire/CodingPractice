use std::collections::HashMap;

struct TreeNode {
    children: HashMap<char, TreeNode>,
    is_terminal: bool,
}

impl TreeNode {
    pub fn new() -> Self {
        TreeNode {
            children: HashMap::new(),
            is_terminal: false,
        }
    }
}

struct PrefixTree {
    root: TreeNode,
}

impl PrefixTree {
    pub fn new() -> Self {
        PrefixTree {
            root: TreeNode::new(),
        }
    }

    pub fn insert(&mut self, word: String) {
        let mut current_node = &mut self.root;
        for char in word.chars() {
            current_node = current_node.children.entry(char).or_insert(TreeNode::new());
        }
        current_node.is_terminal = true;
    }

    pub fn search(&self, word: String) -> bool {
        let mut current_node = &self.root;
        for char in word.chars() {
            let node = current_node.children.get(&char);
            match node {
                Some(n) => current_node = n,
                None => return false,
            }
        }

        current_node.is_terminal
    }

    pub fn starts_with(&self, prefix: String) -> bool {
        let mut current_node = &self.root;
        for char in prefix.chars() {
            let node = current_node.children.get(&char);
            match node {
                Some(n) => current_node = n,
                None => return false,
            }
        }

        true
    }
}
