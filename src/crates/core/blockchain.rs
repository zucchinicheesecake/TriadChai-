rust
use super::block::Block;
use super::genesis::create_genesis_block;

pub struct Blockchain {
    pub blocks: Vec<Block>,
}

impl Blockchain {
    pub fn new() -> Self {
        Blockchain {
            blocks: vec![create_genesis_block()],
        }
    }

    pub fn add_block(&mut self, block: Block) -> Result<(), String> {
        self.validate_block(&block)?;
        self.blocks.push(block);
        Ok(())
    }

    pub fn validate_block(&self, block: &Block) -> Result<(), String> {
        if self.blocks.len() > 0 {
            let last_block = self.blocks.last().unwrap();
            if block.header.previous_hash != last_block.calculate_hash() {
                return Err("Previous hash does not match".to_string());
            }
        }
        // TODO: Validate transactions
        // TODO: Validate geometric proof
        Ok(())
    }

    pub fn validate_chain(&self) -> Result<(), String> {
        for (i, block) in self.blocks.iter().enumerate() {
            if i == 0 {
                // TODO: Genesis block validation
                continue;
            }
            let previous_block = &self.blocks[i - 1];
            if block.header.previous_hash != previous_block.calculate_hash() {
                return Err(format!("Chain invalid at block {}", i));
            }
        }
        Ok(())
    }
}