// swarms/memory_sync/src/metrics.rs
//
// Real per-MemoryType operation counters - same real-counter pattern
// agents/runtime::MetricsManager already proved this session
// (Arc<Mutex<HashMap>>, genuinely incremented on real operations).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::errors::MemorySyncError;
use crate::types::MemoryType;

#[derive(Debug, Clone, Copy, Default)]
pub struct TypeCounters {
    pub writes:    u64,
    pub reads:       u64,
    pub deletes:        u64,
}

#[derive(Clone)]
pub struct MemoryMetrics {
    counters: Arc<Mutex<HashMap<MemoryType, TypeCounters>>>,
}

impl Default for MemoryMetrics {
    fn default() -> Self { Self::new() }
}

impl MemoryMetrics {
    pub fn new() -> Self {
        Self { counters: Arc::new(Mutex::new(HashMap::new())) }
    }

    pub fn record_write(&self, memory_type: MemoryType) -> Result<(), MemorySyncError> {
        let mut counters = self.counters.lock().map_err(|_| MemorySyncError::Internal)?;
        counters.entry(memory_type).or_default().writes += 1;
        Ok(())
    }

    pub fn record_read(&self, memory_type: MemoryType) -> Result<(), MemorySyncError> {
        let mut counters = self.counters.lock().map_err(|_| MemorySyncError::Internal)?;
        counters.entry(memory_type).or_default().reads += 1;
        Ok(())
    }

    pub fn record_delete(&self, memory_type: MemoryType) -> Result<(), MemorySyncError> {
        let mut counters = self.counters.lock().map_err(|_| MemorySyncError::Internal)?;
        counters.entry(memory_type).or_default().deletes += 1;
        Ok(())
    }

    pub fn get(&self, memory_type: MemoryType) -> Result<TypeCounters, MemorySyncError> {
        let counters = self.counters.lock().map_err(|_| MemorySyncError::Internal)?;
        Ok(counters.get(&memory_type).copied().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_increment_independently_per_type() {
        let metrics = MemoryMetrics::new();
        metrics.record_write(MemoryType::Working).unwrap();
        metrics.record_write(MemoryType::Working).unwrap();
        metrics.record_write(MemoryType::Semantic).unwrap();

        assert_eq!(metrics.get(MemoryType::Working).unwrap().writes, 2);
        assert_eq!(metrics.get(MemoryType::Semantic).unwrap().writes, 1);
    }
}
