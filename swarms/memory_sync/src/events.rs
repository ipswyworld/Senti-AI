// swarms/memory_sync/src/events.rs
// MemoryEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MemoryEvent {
    MemoryCreated { key: String },
    MemoryUpdated { key: String },
    MemoryDeleted { key: String },
    MemoryArchived { key: String },
    MemoryRetrieved { key: String },
    MemoryCompressed { key: String },
    MemoryIndexed { key: String },
    MemorySynchronized,
    MemoryRecovered,
    MemoryExpired { key: String },
}
