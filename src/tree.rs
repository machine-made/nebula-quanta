#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub mass: f64,
    pub com_x: f64,
    pub com_y: f64,
    pub body_idx: i32,
    pub children: [i32; 4],
}

impl Node {
    pub fn empty() -> Self {
        Self {
            x_min: 0.0,
            x_max: 0.0,
            y_min: 0.0,
            y_max: 0.0,
            mass: 0.0,
            com_x: 0.0,
            com_y: 0.0,
            body_idx: -1,
            children: [-1; 4],
        }
    }

    pub fn with_bounds(x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Self {
        Self {
            x_min,
            x_max,
            y_min,
            y_max,
            mass: 0.0,
            com_x: 0.0,
            com_y: 0.0,
            body_idx: -1,
            children: [-1, -1, -1, -1],
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.children.iter().all(|idx| *idx < 0)
    }

    pub fn size(&self) -> f64 {
        self.x_max - self.x_min
    }
}

pub struct QuadTree {
    pub nodes: Vec<Node>,
    capacity: usize,
}

impl QuadTree {
    pub fn with_capacity(max_nodes: usize) -> Self {
        let mut nodes = Vec::with_capacity(max_nodes);
        nodes.push(Node::empty());
        Self {
            nodes,
            capacity: max_nodes,
        }
    }

    pub fn reset(&mut self, x_min: f64, x_max: f64, y_min: f64, y_max: f64) {
        self.nodes.clear();
        self.nodes
            .push(Node::with_bounds(x_min, x_max, y_min, y_max));
    }

    pub fn root_bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let node = self.nodes.first()?;
        Some((node.x_min, node.x_max, node.y_min, node.y_max))
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn can_grow(&self, additional: usize) -> bool {
        self.nodes
            .len()
            .checked_add(additional)
            .is_some_and(|next| next <= self.capacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_bounds_keeps_bounds_and_initial_state() {
        let node = Node::with_bounds(-1.0, 3.0, -2.0, 4.0);
        assert_eq!(node.x_min, -1.0);
        assert_eq!(node.x_max, 3.0);
        assert_eq!(node.y_min, -2.0);
        assert_eq!(node.y_max, 4.0);
        assert_eq!(node.mass, 0.0);
        assert_eq!(node.body_idx, -1);
        assert!(node.is_leaf());
    }

    #[test]
    fn node_with_child_is_not_leaf() {
        let mut node = Node::empty();
        assert!(node.is_leaf());
        node.children[2] = 0;
        assert!(!node.is_leaf());
    }

    #[test]
    fn size_is_x_extent() {
        let node = Node::with_bounds(-1.0, 3.0, -2.0, 4.0);
        assert_eq!(node.size(), 4.0);
    }

    #[test]
    fn reset_leaves_single_node_with_new_bounds() {
        let mut tree = QuadTree::with_capacity(8);
        tree.nodes.push(Node::empty());
        tree.nodes.push(Node::empty());
        assert_eq!(tree.nodes.len(), 3);

        tree.reset(-5.0, 5.0, -3.0, 3.0);
        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(tree.root_bounds(), Some((-5.0, 5.0, -3.0, 3.0)));
    }

    #[test]
    fn root_bounds_is_none_when_empty() {
        let mut tree = QuadTree::with_capacity(8);
        tree.nodes.clear();
        assert_eq!(tree.root_bounds(), None);
    }

    #[test]
    fn can_grow_at_capacity_limit() {
        let tree = QuadTree::with_capacity(4);
        // capacity includes the root node already in the tree
        assert!(tree.can_grow(3));
        assert!(!tree.can_grow(4));
    }

    #[test]
    fn can_grow_is_false_for_usize_max() {
        let tree = QuadTree {
            nodes: vec![Node::empty()],
            capacity: usize::MAX,
        };
        assert!(!tree.can_grow(usize::MAX));
    }
}
