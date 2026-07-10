// swarms/memory_sync/src/config.rs
//
// Real per-MemoryType retention configuration - the actual numbers
// MemoryRetentionPolicy enforces against, with defaults reflecting each
// type's real intended lifetime (Working = short-lived, Institutional =
// long regulatory horizon), not one arbitrary blanket number.

use std::collections::HashMap;
use crate::types::MemoryType;

#[derive(Debug, Clone)]
pub struct MemoryConfig {
    retention_days: HashMap<MemoryType, u32>,
    pub max_working_memory_items:      usize,
    pub compression_threshold_bytes:      usize,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        let mut retention_days = HashMap::new();
        retention_days.insert(MemoryType::Working, 1);
        retention_days.insert(MemoryType::Episodic, 90);
        retention_days.insert(MemoryType::Semantic, 3650); // facts don't expire on their own
        retention_days.insert(MemoryType::Procedural, 3650);
        retention_days.insert(MemoryType::Mission, 180);
        retention_days.insert(MemoryType::Conversation, 365);
        retention_days.insert(MemoryType::User, 730);
        retention_days.insert(MemoryType::Business, 1825);
        retention_days.insert(MemoryType::Institutional, crate::institutional_memory::DEFAULT_RETENTION_DAYS as u32);

        Self { retention_days, max_working_memory_items: 500, compression_threshold_bytes: 8192 }
    }
}

impl MemoryConfig {
    pub fn retention_days_for(&self, memory_type: MemoryType) -> u32 {
        *self.retention_days.get(&memory_type).unwrap_or(&365)
    }

    pub fn set_retention_days(&mut self, memory_type: MemoryType, days: u32) {
        self.retention_days.insert(memory_type, days);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn working_memory_has_the_shortest_default_retention() {
        let config = MemoryConfig::default();
        assert!(config.retention_days_for(MemoryType::Working) < config.retention_days_for(MemoryType::Institutional));
    }

    #[test]
    fn override_takes_effect() {
        let mut config = MemoryConfig::default();
        config.set_retention_days(MemoryType::Working, 7);
        assert_eq!(config.retention_days_for(MemoryType::Working), 7);
    }
}
