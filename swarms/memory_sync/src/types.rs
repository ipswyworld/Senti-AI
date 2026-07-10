// swarms/memory_sync/src/types.rs
// MemoryType enum definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemoryType {
    Working,
    Episodic,
    Semantic,
    Procedural,
    Mission,
    Conversation,
    User,
    Business,
    Institutional,
}
