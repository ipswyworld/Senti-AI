// swarms/customer_swarm/src/memory.rs
//
// Layer 10: was `pub struct CustomerSwarmMemory;` with no methods
// (confirmed directly). Real: bounded, per-mission memory record
// store — the concrete mechanism behind events.rs's real
// MemoryPersisted event, mission-scoped (not tenant-wide; a mission's
// memory is discarded/archived independently of its tenant's other
// missions).

use dashmap::DashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

const MAX_ENTRIES_PER_MISSION: usize = 300;

pub struct CustomerSwarmMemory {
    entries: DashMap<Uuid, Vec<(String, DateTime<Utc>)>>,
}

impl Default for CustomerSwarmMemory {
    fn default() -> Self { Self::new() }
}

impl CustomerSwarmMemory {
    pub fn new() -> Self {
        Self { entries: DashMap::new() }
    }

    pub fn persist(&self, mission_id: Uuid, entry: &str) {
        let mut log = self.entries.entry(mission_id).or_default();
        log.push((entry.to_string(), senti_chronos::Chronos.utc_now()));
        if log.len() > MAX_ENTRIES_PER_MISSION {
            let overflow = log.len() - MAX_ENTRIES_PER_MISSION;
            log.drain(0..overflow);
        }
    }

    pub fn recall(&self, mission_id: Uuid) -> Vec<(String, DateTime<Utc>)> {
        self.entries.get(&mission_id).map(|v| v.clone()).unwrap_or_default()
    }

    pub fn forget(&self, mission_id: Uuid) {
        self.entries.remove(&mission_id);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn persisted_entries_are_really_recallable_in_order() {
        let memory = CustomerSwarmMemory::new();
        let mission_id = Uuid::new_v4();
        memory.persist(mission_id, "gathered receipts");
        memory.persist(mission_id, "reconciled ledger");
        let recalled = memory.recall(mission_id);
        assert_eq!(recalled.len(), 2);
        assert_eq!(recalled[0].0, "gathered receipts");
    }

    #[test]
    fn forget_really_clears_the_missions_own_memory() {
        let memory = CustomerSwarmMemory::new();
        let mission_id = Uuid::new_v4();
        memory.persist(mission_id, "x");
        memory.forget(mission_id);
        assert!(memory.recall(mission_id).is_empty());
    }
}
