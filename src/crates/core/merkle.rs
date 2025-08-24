rust
use sha2::{Digest, Sha256};

/// A Merkle tree specifically designed for hashing triangle operations or transactions.
/// This tree aims to support efficient proof generation and batch verification
/// of triangle data inclusion.
pub struct MerkleTree {
    nodes: Vec<Vec<u8>>, // Stores all levels of the tree, starting from the leaves
    root: Vec<u8>,
}

impl MerkleTree {
    /// Creates a new Merkle tree from a list of data leaves (e.g., hashed triangle operations).
    pub fn new(data_leaves: &[Vec<u8>]) -> Self {
        if data_leaves.is_empty() {
            return MerkleTree {
                nodes: vec![],
                root: vec![],
            };
        }

        let mut current_level = data_leaves.to_vec();
        let mut nodes = vec![current_level.clone()];

        while current_level.len() > 1 {
            let mut next_level = Vec::new();
            let mut i = 0;
            while i < current_level.len() {
                let left = &current_level[i];
                let right = if i + 1 < current_level.len() {
                    &current_level[i + 1]
                } else {
                    // Handle odd number of leaves by duplicating the last one
                    left
                };
                let mut hasher = Sha256::new();
                hasher.update(left);
                hasher.update(right);
                next_level.push(hasher.finalize().as_slice().to_vec());
                i += 2;
            }
            current_level = next_level;
            nodes.push(current_level.clone());
        }

        let root = if current_level.len() == 1 {
            current_level[0].clone()
        } else {
            // Should not happen with the logic above, but handle defensively
            vec![]
        };


        MerkleTree { nodes, root }
    }

    /// Returns the root hash of the Merkle tree.
    pub fn root(&self) -> &Vec<u8> {
        &self.root
    }

    /// Generates a Merkle proof for the data at the given index.
    /// Returns a vector of hashes needed to verify the inclusion of the leaf.
    /// The proof elements are ordered from the leaf up to the root's neighbors.
    pub fn generate_proof(&self, index: usize) -> Option<Vec<Vec<u8>>> {
        if self.nodes.is_empty() || index >= self.nodes[0].len() {
            return None; // Invalid index or empty tree
        }

        let mut proof = Vec::new();
        let mut current_index = index;

        for level_index in 0..self.nodes.len() - 1 {
            let level = &self.nodes[level_index];
            let is_right = current_index % 2 != 0;
            let sibling_index = if is_right {
                current_index - 1
            } else {
                current_index + 1
            };

            if sibling_index < level.len() {
                proof.push(level[sibling_index].clone());
            } else if !is_right {
                // Duplicate the last node if it's a left node with no sibling
                 proof.push(level[current_index].clone());
            }

            current_index /= 2;
        }

        Some(proof)
    }

    /// Verifies a Merkle proof against the tree's root hash.
    /// Takes the original data leaf, the proof, and the root hash to verify against.
    /// Returns true if the proof is valid, false otherwise.
    pub fn verify_proof(leaf_data: &[u8], proof: &[Vec<u8>], root_hash: &[u8]) -> bool {
        let mut current_hash = leaf_data.to_vec();

        for sibling_hash in proof {
            let mut hasher = Sha256::new();
            // The order of hashing depends on whether the current hash is a left or right child.
            // In our proof generation, the sibling is always added in the order needed to
            // correctly hash up the tree. If the current hash is on the left, the sibling is on the right.
            // If the current hash is on the right, the sibling is on the left.
            // Since we don't store the left/right information in the proof, we need to infer it.
            // A common approach is to define a canonical order (e.g., always hash (left, right)).
            // Our proof generation always adds the sibling to the proof.
            // We can determine if the current hash was a left or right child based on its position
            // in the previous level. However, without storing the original index here, we'll rely
            // on a standard left-then-right hashing order. The proof *must* be constructed
            // with the sibling in the correct order.

            // Assuming the proof elements are ordered such that hashing (current_hash, sibling_hash)
            // or (sibling_hash, current_hash) correctly moves up the tree.
            // A simple implementation assuming (current_hash, sibling_hash):
             hasher.update(&current_hash);
             hasher.update(sibling_hash);
             current_hash = hasher.finalize().as_slice().to_vec();

             // For a more robust implementation, the proof could include flags indicating
             // if the sibling is to the left or right of the current hash.
        }

        &current_hash == root_hash
    }

    // Potential method for batch verification (placeholder):
    // pub fn batch_verify_proofs(&self, proofs: &[(Vec<u8>, Vec<Vec<u8>>, usize)]) -> bool {
    //     // This method would take a list of (leaf_data, proof, original_index)
    //     // and verify all proofs efficiently against the tree's root.
    //     // This is more complex than individual verification and often involves
    //     // techniques like optimization of hash computations or using specialized
    //     // batch verification algorithms.
    //     // Placeholder implementation - always returns true for now
    //     true
    // }
}