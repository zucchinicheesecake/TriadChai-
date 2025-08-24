rust
// Network protocol message types.
// These messages will be serialized using serde for transmission over the network.

/// Message type for synchronizing triangle data between nodes.
/// Could contain new triangles, updates to existing triangles, or requests for triangle data.
// pub struct TriangleSyncMessage { /* ... */ }

/// Message type for propagating newly mined blocks across the network.
/// Contains the block data and potentially block announcements.
// pub struct BlockPropagationMessage { /* ... */ }

/// Message type for discovering and connecting with other peers on the network.
/// Could contain peer addresses or requests for peer lists.
// pub struct PeerDiscoveryMessage { /* ... */ }

/// Message type for sharing geometric proofs associated with blocks or transactions.
/// Contains the geometric proof data.
// pub struct GeometricProofMessage { /* ... */ }

// The overall wire protocol will define how these message types are framed and
// transmitted, likely using a length prefix and serializing the message payload
// using a format like bincode or JSON supported by serde.