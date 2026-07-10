// swarms/memory_sync/src/lib.rs
// Senti Memory Integration Library

pub mod types;
pub mod store;
pub mod gateway;
pub mod manager;
pub mod working_memory;
pub mod episodic_memory;
pub mod semantic_memory;
pub mod procedural_memory;
pub mod mission_memory;
pub mod conversation_memory;
pub mod user_memory;
pub mod business_memory;
pub mod institutional_memory;
pub mod synchronization;
pub mod indexing;
pub mod retrieval;
pub mod compression;
pub mod summarization;
pub mod retention;
pub mod permissions;
pub mod governance;
pub mod metrics;
pub mod telemetry;
pub mod events;
pub mod config;
pub mod errors;

// Re-exports
pub use errors::MemorySyncError;
pub use events::MemoryEvent;
pub use types::MemoryType;
pub use store::{MemoryStore, MemoryEntry};
pub use gateway::MemoryGateway;
pub use manager::MemoryManager;
pub use working_memory::WorkingMemory;
pub use episodic_memory::EpisodicMemory;
pub use semantic_memory::SemanticMemory;
pub use procedural_memory::ProceduralMemory;
pub use mission_memory::MissionMemory;
pub use conversation_memory::ConversationMemory;
pub use user_memory::UserMemory;
pub use business_memory::BusinessMemory;
pub use institutional_memory::InstitutionalMemory;
pub use synchronization::MemorySynchronizer;
pub use indexing::MemoryIndexer;
pub use retrieval::MemoryRetriever;
pub use compression::MemoryCompressor;
pub use summarization::MemorySummarizer;
pub use retention::MemoryRetentionPolicy;
pub use permissions::MemoryPermissions;
pub use governance::MemoryGovernance;
pub use metrics::MemoryMetrics;
pub use telemetry::MemoryTelemetry;
pub use config::MemoryConfig;
