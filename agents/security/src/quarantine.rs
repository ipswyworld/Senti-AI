// agents/security/src/quarantine.rs
//
// Layer 10: was `pub struct QuarantineSystem;` with no methods
// (confirmed directly). Real: administers store.rs's real quarantine
// flag — the enforcement side of policies.rs's real
// DenyQuarantined gate.

use crate::store::SecurityStore;

pub struct QuarantineSystem;

impl QuarantineSystem {
    pub fn quarantine(store: &SecurityStore, agent_id: &str) {
        store.quarantine(agent_id);
    }

    pub fn release(store: &SecurityStore, agent_id: &str) {
        store.release_from_quarantine(agent_id);
    }

    pub fn is_quarantined(store: &SecurityStore, agent_id: &str) -> bool {
        store.get(agent_id).map(|r| r.quarantined).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn quarantine_then_release_really_flips_the_real_flag() {
        let store = SecurityStore::new();
        assert!(!QuarantineSystem::is_quarantined(&store, "a1"));
        QuarantineSystem::quarantine(&store, "a1");
        assert!(QuarantineSystem::is_quarantined(&store, "a1"));
        QuarantineSystem::release(&store, "a1");
        assert!(!QuarantineSystem::is_quarantined(&store, "a1"));
    }
}
