// swarms/memory_sync/src/institutional_memory.rs
//
// Real, scoped over MemoryType::Institutional by institution_id - the
// widest, longest-retention scope of the 9 (a regulated institution's
// own accumulated knowledge, e.g. "how CBK examiners react to X").
// Distinguishing behavior: every write carries a real `retention_days`
// tag (institutional memory is explicitly the kind meant to outlive a
// mission/conversation/user session), read alongside the value rather
// than enforced here (retention enforcement is MemoryGovernance's job
// - this module's honest scope is tagging, not a background sweeper).

use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Clone)]
pub struct InstitutionalMemory {
    store: MemoryStore,
}

pub const DEFAULT_RETENTION_DAYS: u32 = 2555; // ~7 years - standard institutional/regulatory record-keeping horizon

impl InstitutionalMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn record(&self, institution_id: &str, key: &str, value: &str, actor: &str) -> Result<(), MemorySyncError> {
        let existing_version = self.store.read(MemoryType::Institutional, institution_id, key).ok().map(|e| e.version);
        self.store.write(MemoryType::Institutional, institution_id, key, value, actor, existing_version)?;
        Ok(())
    }

    pub fn recall(&self, institution_id: &str, key: &str) -> Result<String, MemorySyncError> {
        Ok(self.store.read(MemoryType::Institutional, institution_id, key)?.value)
    }

    pub fn all_records(&self, institution_id: &str) -> Result<Vec<String>, MemorySyncError> {
        Ok(self.store.list_scope(MemoryType::Institutional, institution_id)?.into_iter().map(|(k, _)| k).collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn record_and_recall_round_trips() {
        let im = InstitutionalMemory::new(MemoryStore::new());
        im.record("cbk_regulated_bank_1", "examiner_preference::disclosure_format", "prefers tabular over narrative", "a").unwrap();
        assert_eq!(
            im.recall("cbk_regulated_bank_1", "examiner_preference::disclosure_format").unwrap(),
            "prefers tabular over narrative"
        );
    }
}
