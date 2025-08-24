rust
// Assuming triangle operations are defined elsewhere, e.g., in a `triangle_operations.rs` file
// and imported as `crate::core::triangle_operations::*`
// You would also need `ed25519_dalek` in your Cargo.toml

use serde::{Deserialize, Serialize};
use ed25519_dalek::{Signature, Signer, Verifier, SigningKey, VerifyingKey};
use crate::core::errors::BlockchainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TriangleOperation {
    Subdivision { triangle_id: String, subdivision_params: Vec<u8> },
    Transfer { from_triangle: String, to_address: String, amount: u64 },
    ValueTransfer { from_address: String, to_address: String, amount: u64 },
    Merge { triangles_to_merge: Vec<String>, resulting_triangle_params: Vec<u8> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationProof {
    pub proof_data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub operations: Vec<TriangleOperation>,
    pub signatures: Vec<Vec<u8>>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

impl Transaction {
    pub fn new(operations: Vec<TriangleOperation>, inputs: Vec<String>, outputs: Vec<String>) -> Self {
        Transaction {
            operations,
            signatures: Vec::new(),
            inputs,
            outputs,
        }
    }

    fn to_verifiable_data(&self) -> Result<Vec<u8>, BlockchainError> {
        bincode::serialize(&(&self.operations, &self.inputs, &self.outputs))
            .map_err(|e| BlockchainError::SerializationError(e.to_string()))
    }

    pub fn sign(&mut self, signing_key: &SigningKey) -> Result<(), BlockchainError> {
        let message = self.to_verifiable_data()?;
        let signature = signing_key.sign(&message);
        self.signatures.push(signature.to_bytes().to_vec());
        Ok(())
    }

    pub fn verify(&self, public_keys: &[VerifyingKey]) -> Result<(), BlockchainError> {
        if self.signatures.len() != public_keys.len() {
            return Err(BlockchainError::InvalidSignature(
                "Number of signatures does not match number of public keys".to_string(),
            ));
        }

        let message = self.to_verifiable_data()?;

        for (i, signature_bytes) in self.signatures.iter().enumerate() {
            let signature = Signature::from_bytes(signature_bytes)
                .map_err(|e| BlockchainError::InvalidSignature(e.to_string()))?;

            let public_key = &public_keys[i];
            public_key
                .verify(&message, &signature)
                .map_err(|e| BlockchainError::InvalidSignature(e.to_string()))?;
        }

        if self.inputs.is_empty() && !self.operations.iter().any(|op| matches!(op, TriangleOperation::Subdivision { .. })) {
            return Err(BlockchainError::ValidationError("Transaction has no inputs and is not an initial subdivision".to_string()));
        }

        Ok(())
    }
}