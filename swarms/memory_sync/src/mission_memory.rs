// swarms/memory_sync/src/mission_memory.rs
//
// Real, scoped over MemoryType::Mission by mission_id. Distinguishing
// behavior: named checkpoints a mission can resume from - the real
// "where was I" state a long-running mission needs, distinct from
// EpisodicMemory's append-only event log (a checkpoint is meant to be
// overwritten as the mission progresses, not accumulated).

use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Clone)]
pub struct MissionMemory {
    store: MemoryStore,
}

impl MissionMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn checkpoint(&self, mission_id: &str, name: &str, state_json: &str, actor: &str) -> Result<(), MemorySyncError> {
        let key = format!("checkpoint::{}", name);
        let existing_version = self.store.read(MemoryType::Mission, mission_id, &key).ok().map(|e| e.version);
        self.store.write(MemoryType::Mission, mission_id, &key, state_json, actor, existing_version)?;
        Ok(())
    }

    pub fn latest_checkpoint(&self, mission_id: &str, name: &str) -> Result<String, MemorySyncError> {
        Ok(self.store.read(MemoryType::Mission, mission_id, &format!("checkpoint::{}", name))?.value)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn checkpoint_overwrites_rather_than_accumulates() {
        let mm = MissionMemory::new(MemoryStore::new());
        mm.checkpoint("mission_1", "progress", "{\"step\":1}", "a").unwrap();
        mm.checkpoint("mission_1", "progress", "{\"step\":2}", "a").unwrap();
        assert_eq!(mm.latest_checkpoint("mission_1", "progress").unwrap(), "{\"step\":2}");
    }
}
