//! Huffman Tree Implementation

use crate::huffman::frequency::FrequencyMap;

use super::priority_queue::PriorityQueue;

// ====================================================
// Node Struct
// ====================================================

/// A node in the Huffman tree.
#[derive(Debug, Clone)]
pub struct Node {
    /// The frequency weight of the node.
    pub weight: usize,

    /// The byte symbol for leaf nodes; `None` for internal nodes.
    pub symbol: Option<u8>,

    /// The index of the left child node; `None` if there is no left child.
    pub left:  Option<usize>,

    /// The index of the right child node; `None` if there is no right child.
    pub right: Option<usize>,
}

impl Node {
    /// Creates a new leaf node.
    ///
    /// # Arguments
    /// * `symbol` - The byte symbol for the leaf node.
    /// * `weight` - The frequency weight of the symbol.
    ///
    /// # Returns
    /// A new `Node` instance representing a leaf.
    pub fn new_leaf(symbol: u8, weight: usize) -> Self {
        Self {
            weight,
            symbol: Some(symbol),
            left:   None,
            right:  None
        }
    }

    /// Creates a new internal node.
    /// 
    /// # Arguments
    /// * `weight` - The combined frequency weight of the internal node.
    /// * `left` - The index of the left child node.
    /// * `right` - The index of the right child node.
    /// 
    /// # Returns
    /// A new `Node` instance representing an internal node.
    pub fn new_internal(weight: usize, left: usize, right: usize) -> Self {
        Self {
            weight,
            symbol: None,
            left: Some(left),
            right: Some(right),
        }
    }

    /// Checks if the node is a leaf node.
    pub fn is_leaf(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }

    /// Checks if the node has a left child.
    pub fn has_left_child(&self) -> bool {
        self.left.is_some()
    }
    
    /// Checks if the node has a right child.
    pub fn has_right_child(&self) -> bool {
        self.right.is_some()
    }
}

// ====================================================
// Huffman Node Pointer for Priority Queue 
// ===================================================

/// A pointer to a node in the Huffman tree used in the priority queue.
#[derive(Eq)]
pub struct NodePtr {
    // The frequency weight of the node.
    weight: usize,

    // The index of the node in the Huffman tree's nodes vector.
    index:  usize,
}

/// Implement ordering for NodePtr based on weight.
impl Ord for NodePtr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.weight.cmp(&other.weight)
            .then(self.index.cmp(&other.index)) // Tie-breaker to ensure consistent ordering
    }
}

/// Implement total ordering for NodePtr.
impl PartialOrd for NodePtr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Implement equality for NodePtr based on weight.
impl PartialEq for NodePtr {
    fn eq(&self, other: &Self) -> bool {
        self.weight == other.weight
    }
}

// ====================================================
// Huffman Tree Struct
// ====================================================

/// The Huffman tree structure.
pub struct HuffmanTree {
    /// The vector of nodes in the Huffman tree.
    pub nodes: Vec<Node>,

    /// The index of the root node in the nodes vector.
    pub root:  Option<usize>,
}

// ====================================================
// Huffman Tree Implementation
// ====================================================

impl HuffmanTree {
    /// Builds a Huffman tree from the given frequency map.
    /// 
    /// # Arguments
    /// * `freq_map` - A reference to a `FrequencyMap`.
    /// 
    /// # Returns
    /// A `HuffmanTree` constructed from the frequency map.
    pub fn build(freq_map: &FrequencyMap) -> Self {
        let mut nodes: Vec<Node> = Vec::new();
        let mut pq: PriorityQueue<NodePtr> = PriorityQueue::new();

        // Create leaf nodes for each byte in the frequency map
        let mut leaves: Vec<(&u8, &usize)> = freq_map.iter().collect();

        // Sort leaves by byte value to ensure consistent ordering
        leaves.sort_by(|a, b| a.0.cmp(b.0));

        // Insert leaf nodes into the priority queue
        for (&byte, &freq) in leaves { 
            let node = Node::new_leaf(byte, freq);
            nodes.push(node);

            pq.push(NodePtr {
                weight: freq,
                index: nodes.len() - 1,
            });
        }

        // Build the Huffman tree by combining the two nodes with the smallest weights
        while pq.len() > 1 {
            let x = pq.pop().unwrap();
            let y = pq.pop().unwrap();
            let new_weight = x.weight + y.weight;
            
            // Create a new internal node and add it to the nodes vector
            let parent = Node::new_internal(new_weight, x.index, y.index);
            nodes.push(parent);

            // Push the new internal node back into the priority queue
            pq.push(NodePtr {
                weight: new_weight,
                index: nodes.len() - 1,
            });
        }

        // The remaining node in the priority queue is the root of the Huffman tree
        let root = pq.pop().map(|ptr| ptr.index);
     
        Self { nodes, root }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_huffman_tree_build() {
        let mut freq_map = FrequencyMap::new();
        freq_map.insert(b'A', 5);
        freq_map.insert(b'B', 9);
        freq_map.insert(b'C', 12);
        freq_map.insert(b'D', 13);
        freq_map.insert(b'E', 16);
        freq_map.insert(b'F', 45);

        let tree = HuffmanTree::build(&freq_map);

        assert!(tree.root.is_some());
        assert_eq!(tree.nodes.len(), 11); // 6 leaves + 5 internal
    }

    #[test]
    fn test_huffman_tree_single_node() {
        let mut freq_map = FrequencyMap::new();
        freq_map.insert(b'A', 10);
        
        let tree = HuffmanTree::build(&freq_map);
        
        assert!(tree.root.is_some());
        assert_eq!(tree.nodes.len(), 1); // Only one leaf node
    }

    #[test]
    fn test_huffman_tree_empty() {
        let freq_map = FrequencyMap::new();
        let tree = HuffmanTree::build(&freq_map);
        
        assert!(tree.root.is_none());
        assert_eq!(tree.nodes.len(), 0); // No nodes
    }
}
