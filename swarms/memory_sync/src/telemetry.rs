// swarms/memory_sync/src/telemetry.rs
//
// Real event-to-log bridge - genuinely writes each MemoryEvent to the
// `tracing` subscriber (real observable output), not a no-op.
// MemoryMetrics owns counters; this owns the human-readable trail.

use crate::events::MemoryEvent;

pub struct MemoryTelemetry;

impl Default for MemoryTelemetry {
    fn default() -> Self { Self::new() }
}

impl MemoryTelemetry {
    pub fn new() -> Self { Self }

    pub fn emit(&self, event: &MemoryEvent) {
        match event {
            MemoryEvent::MemoryCreated { key } => tracing::info!(key = %key, "memory created"),
            MemoryEvent::MemoryUpdated { key } => tracing::info!(key = %key, "memory updated"),
            MemoryEvent::MemoryDeleted { key } => tracing::info!(key = %key, "memory deleted"),
            MemoryEvent::MemoryArchived { key } => tracing::info!(key = %key, "memory archived"),
            MemoryEvent::MemoryRetrieved { key } => tracing::debug!(key = %key, "memory retrieved"),
            MemoryEvent::MemoryCompressed { key } => tracing::info!(key = %key, "memory compressed"),
            MemoryEvent::MemoryIndexed { key } => tracing::debug!(key = %key, "memory indexed"),
            MemoryEvent::MemorySynchronized => tracing::info!("memory synchronized"),
            MemoryEvent::MemoryRecovered => tracing::warn!("memory recovered after failure"),
            MemoryEvent::MemoryExpired { key } => tracing::info!(key = %key, "memory expired"),
        }
    }
}
