rust
use blake3;
use crate::core::triangle::Triangle;
use crate::core::block::BlockHeader;

pub fn triangle_hash(triangle: &Triangle, nonce: u64) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(triangle.p1.x.to_string().as_bytes());
    hasher.update(triangle.p1.y.to_string().as_bytes());
    hasher.update(triangle.p2.x.to_string().as_bytes());
    hasher.update(triangle.p2.y.to_string().as_bytes());
    hasher.update(triangle.p3.x.to_string().as_bytes());
    hasher.update(triangle.p3.y.to_string().as_bytes());
    hasher.update(&nonce.to_le_bytes());
    hasher.finalize()
}

pub fn block_header_hash(header: &BlockHeader) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(header.previous_hash.as_bytes());
    hasher.update(header.merkle_root.as_bytes());
    hasher.update(&header.timestamp.to_le_bytes());
    hasher.update(&header.nonce.to_le_bytes());
    hasher.update(&header.difficulty.to_le_bytes());
    hasher.finalize()
}