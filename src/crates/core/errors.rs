use thiserror::Error;

#[derive(Error, Debug)]
pub enum BlockchainError {
    #[error("Serialization error: {0}")]
    SerializationError(String),
    #[error("Invalid signature: {0}")]
    InvalidSignature(String),
    #[error("Validation error: {0}")]
    ValidationError(String),
}
