rust
use serde::{Serialize, Deserialize};
use crate::core::transaction::Transaction;
use crate::core::geometry::GeometricProof;
use crate::core::hash::block_header_hash;

#[derive(Serialize, Deserialize, Debug)]
pub struct BlockHeader {
    pub previous_hash: String,
    pub merkle_root: String,
    pub timestamp: u64,
    pub nonce: u64,
    pub difficulty: u64,
    pub block_reward: u64, // Or a custom token amount type
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Block {
    pub header: BlockHeader,
    pub triangle_transactions: Vec<Transaction>,
    pub geometric_proof: GeometricProof,
}

impl Block {
    pub fn calculate_hash(&self) -> String {
        block_header_hash(&self.header).to_hex().to_string()
    }
}
