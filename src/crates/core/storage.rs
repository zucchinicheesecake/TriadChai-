rust
// src/core/storage.rs

use crate::core::block::Block;
use crate::core::transaction::Transaction;
use std::collections::HashMap;

// Trait for storing, retrieving, and querying triangles.
pub trait TriangleStorage {
    // Stores a triangle, returning its unique identifier (e.g., a hash or ID).
    fn store_triangle(&mut self, triangle: Vec<f64>) -> String;

    // Retrieves a triangle by its identifier.
    fn get_triangle(&self, id: &str) -> Option<&Vec<f64>>;

    // Queries triangles based on certain criteria (e.g., within a specific area).
    // This is a placeholder; the actual query mechanism would depend on requirements.
    fn query_triangles(&self, query: &str) -> Vec<&Vec<f64>>;
}

// Trait for storing, retrieving, and querying blocks.
pub trait BlockStorage {
    // Stores a block, returning its hash.
    fn store_block(&mut self, block: Block) -> String;

    // Retrieves a block by its hash.
    fn get_block(&self, hash: &str) -> Option<&Block>;

    // Gets the latest block hash.
    fn get_latest_block_hash(&self) -> Option<String>;

    // Gets the block hash at a specific height.
    fn get_block_hash_at_height(&self, height: u64) -> Option<String>;

    // Gets the block at a specific height.
    fn get_block_at_height(&self, height: u64) -> Option<&Block>;
}

// Trait for indexing and retrieving transactions.
pub trait TransactionIndexing {
    // Indexes a transaction.
    fn index_transaction(&mut self, transaction: &Transaction, block_hash: &str);

    // Retrieves a transaction by its ID (e.g., a hash).
    fn get_transaction(&self, id: &str) -> Option<&Transaction>;

    // Retrieves transactions associated with a specific block.
    fn get_transactions_by_block(&self, block_hash: &str) -> Vec<&Transaction>;

    // Retrieves transactions related to a specific triangle ID.
    fn get_transactions_by_triangle(&self, triangle_id: &str) -> Vec<&Transaction>;
}

// Initial in-memory storage implementation.
pub struct InMemoryStorage {
    triangles: HashMap<String, Vec<f64>>,
    blocks: HashMap<String, Block>,
    block_heights: HashMap<u64, String>,
    latest_block_hash: Option<String>,
    transactions: HashMap<String, Transaction>, // Store transactions by their ID
    block_transaction_index: HashMap<String, Vec<String>>, // Block hash -> transaction IDs
    triangle_transaction_index: HashMap<String, Vec<String>>, // Triangle ID -> transaction IDs
}

impl InMemoryStorage {
    pub fn new() -> Self {
        InMemoryStorage {
            triangles: HashMap::new(),
            blocks: HashMap::new(),
            block_heights: HashMap::new(),
            latest_block_hash: None,
            transactions: HashMap::new(),
            block_transaction_index: HashMap::new(),
            triangle_transaction_index: HashMap::new(),
        }
    }
}

impl TriangleStorage for InMemoryStorage {
    fn store_triangle(&mut self, triangle: Vec<f64>) -> String {
        // In a real implementation, you'd generate a unique ID/hash for the triangle
        let id = format!("{:?}", triangle); // Simple placeholder ID
        self.triangles.insert(id.clone(), triangle);
        id
    }

    fn get_triangle(&self, id: &str) -> Option<&Vec<f64>> {
        self.triangles.get(id)
    }

    fn query_triangles(&self, _query: &str) -> Vec<&Vec<f64>> {
        // Placeholder implementation
        self.triangles.values().collect()
    }
}

impl BlockStorage for InMemoryStorage {
    fn store_block(&mut self, block: Block) -> String {
        let block_hash = block.calculate_hash(); // Assuming Block has this method
        let block_height = self.blocks.len() as u64; // Simple height based on insertion order

        self.blocks.insert(block_hash.clone(), block);
        self.block_heights.insert(block_height, block_hash.clone());
        self.latest_block_hash = Some(block_hash.clone());

        block_hash
    }

    fn get_block(&self, hash: &str) -> Option<&Block> {
        self.blocks.get(hash)
    }

    fn get_latest_block_hash(&self) -> Option<String> {
        self.latest_block_hash.clone()
    }

    fn get_block_hash_at_height(&self, height: u64) -> Option<String> {
        self.block_heights.get(&height).cloned()
    }

    fn get_block_at_height(&self, height: u64) -> Option<&Block> {
        self.get_block_hash_at_height(height)
            .and_then(|hash| self.get_block(&hash))
    }
}

impl TransactionIndexing for InMemoryStorage {
    fn index_transaction(&mut self, transaction: &Transaction, block_hash: &str) {
        // In a real implementation, the transaction would have a unique ID/hash
        let tx_id = format!("{:?}", transaction); // Simple placeholder ID

        // Store the transaction
        self.transactions.insert(tx_id.clone(), transaction.clone()); // Requires Transaction to be Clone

        // Index by block hash
        self.block_transaction_index
            .entry(block_hash.to_string())
            .or_default()
            .push(tx_id.clone());

        // Index by related triangle IDs (inputs and outputs)
        for input_id in &transaction.inputs {
            self.triangle_transaction_index
                .entry(input_id.to_string())
                .or_default()
                .push(tx_id.clone());
        }
        for output_id in &transaction.outputs {
            self.triangle_transaction_index
                .entry(output_id.to_string())
                .or_default()
                .push(tx_id.clone());
        }
    }

    fn get_transaction(&self, id: &str) -> Option<&Transaction> {
        self.transactions.get(id)
    }

    fn get_transactions_by_block(&self, block_hash: &str) -> Vec<&Transaction> {
        match self.block_transaction_index.get(block_hash) {
            Some(tx_ids) => tx_ids
                .iter()
                .filter_map(|id| self.transactions.get(id))
                .collect(),
            None => vec![],
        }
    }

    fn get_transactions_by_triangle(&self, triangle_id: &str) -> Vec<&Transaction> {
        match self.triangle_transaction_index.get(triangle_id) {
            Some(tx_ids) => tx_ids
                .iter()
                .filter_map(|id| self.transactions.get(id))
                .collect(),
            None => vec![],
        }
    }
}

// Plans for future database backends:
// Integrate SQLite or RocksDB for persistent storage and more efficient indexing
// of triangles, blocks, and transactions. This will require implementing the
// storage traits using database operations instead of in-memory data structures.