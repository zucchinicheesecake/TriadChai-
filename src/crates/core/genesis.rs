use crate::core::block::{Block, BlockHeader};
use crate::core::geometry::GeometricProof;

pub fn create_genesis_block() -> Block {
    Block {
        header: BlockHeader {
            previous_hash: "0".to_string(),
            merkle_root: "0".to_string(),
            timestamp: 0,
            nonce: 0,
            difficulty: 0,
            block_reward: 0,
        },
        triangle_transactions: vec![],
        geometric_proof: GeometricProof {
            proof_data: vec![],
        },
    }
}