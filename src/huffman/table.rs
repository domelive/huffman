//! Module for encoding a Huffman tree into a code table.

use std::collections::HashMap;

use crate::huffman::tree::{HuffmanTree, Node};

/// A mapping from bytes to their corresponding Huffman codes represented as vectors of bits.
pub type CodeTable = HashMap<u8, Vec<bool>>;

/// Encodes the Huffman tree into a code table mapping bytes to their corresponding bit sequences.
///
/// # Arguments
/// * `tree` - A reference to the `HuffmanTree` to be encoded.
/// 
/// # Returns
/// A `CodeTable` where keys are bytes and values are their corresponding Huff
pub fn encode(tree: &HuffmanTree) -> CodeTable {
    if tree.root.is_none() {
        return HashMap::new();
    }

    let nodes         = &tree.nodes;
    let current_index = tree.root.unwrap();
    
    let mut code_buffer           = Vec::with_capacity(32);
    let mut code_table: CodeTable = HashMap::new();
    
    visit_tree(nodes, current_index, &mut code_buffer, &mut code_table);

    code_table
}

/// Recursively visits the Huffman tree to build the code table.
///
/// # Arguments
/// * `nodes` - A slice of `Node` representing the Huffman tree.
/// * `current_index` - The current index in the nodes slice.
/// * `code_buffer` - A mutable reference to a vector of bits representing the current code.
/// * `code_table` - A mutable reference to the `CodeTable` being built.
fn visit_tree(
    nodes: &[Node],
    current_index: usize,
    code_buffer: &mut Vec<bool>,
    code_table: &mut CodeTable
) {
    let node = &nodes[current_index];

    // If it's a leaf node, insert the code into the table
    if node.is_leaf() {
        let key = node.symbol.unwrap();
        code_table.insert(key, code_buffer.clone());
        return;
    }

    // Traverse left children
    if let Some(left_idx) = node.left {
        code_buffer.push(false);
        visit_tree(nodes, left_idx, code_buffer, code_table);
        code_buffer.pop(); // Backtrack after returning from recursion
    }
    
    // Traverse right children
    if let Some(right_idx) = node.right {
        code_buffer.push(true);
        visit_tree(nodes, right_idx, code_buffer, code_table);
        code_buffer.pop(); // Backtrack after returning from recursion
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::huffman::tree::HuffmanTree;

    #[test]
    fn test_encode_simple_tree() {
        // Construct a simple Huffman tree manually
        let nodes = vec![
            Node { symbol: None, weight: 5, left: Some(1), right: Some(2) }, // Root
            Node { symbol: Some(b'A'), weight: 2, left: None, right: None }, // Left leaf
            Node { symbol: Some(b'B'), weight: 3, left: None, right: None }, // Right leaf
        ];
        let tree = HuffmanTree { nodes, root: Some(0) };
        let code_table = encode(&tree);
        assert_eq!(code_table.get(&b'A'), Some(&vec![false]));
        assert_eq!(code_table.get(&b'B'), Some(&vec![true]));
    }

    #[test]
    fn test_encode_empty_tree() {
        let tree = HuffmanTree { nodes: vec![], root: None };
        let code_table = encode(&tree);
        assert!(code_table.is_empty());
    }
}
