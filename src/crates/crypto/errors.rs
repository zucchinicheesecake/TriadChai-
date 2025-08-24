rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SierpinskiError {
    #[error("Geometric error: {0}")]
    GeometricError(String),

    #[error("Subdivision failed: {0}")]
    SubdivisionError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Deserialization error: {0}")]
    DeserializationError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Cryptography error: {0}")]
    CryptographyError(String),

    #[error("Mining error: {0}")]
    MiningError(String),

    #[error("Wallet error: {0}")]
    WalletError(String),

    #[error("Consensus error: {0}")]
    ConsensusError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Other error: {0}")]
    Other(String),
}