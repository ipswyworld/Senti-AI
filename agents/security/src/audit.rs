// agents/security/src/audit.rs
//
// Layer 10: was `pub struct SecurityAudit;` with no methods (confirmed
// directly). Real: thin read wrapper over store.rs's real, bounded
// per-agent audit_log — every store mutation this pass (auth, scopes,
// certs, threat score, quarantine, incidents) already appends there;
// this is the read/query surface over it.

use crate::store::SecurityStore;
use chrono::{DateTime, Utc};

pub struct SecurityAudit;

impl SecurityAudit {
    pub fn trail(store: &SecurityStore, agent_id: &str) -> Vec<(String, DateTime<Utc>)> {
        store.get(agent_id).map(|r| r.audit_log).unwrap_or_default()
    }

    pub fn recent(store: &SecurityStore, agent_id: &str, n: usize) -> Vec<(String, DateTime<Utc>)> {
        let mut trail = Self::trail(store, agent_id);
        let start = trail.len().saturating_sub(n);
        trail.split_off(start)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn trail_reflects_real_store_mutations() {
        let store = SecurityStore::new();
        store.grant_scope("a1", "accounting");
        store.quarantine("a1");
        let trail = SecurityAudit::trail(&store, "a1");
        assert_eq!(trail.len(), 2);
        assert!(trail[0].0.contains("scope granted"));
        assert!(trail[1].0.contains("quarantined"));
    }

    #[test]
    fn recent_returns_only_the_real_last_n_entries() {
        let store = SecurityStore::new();
        store.grant_scope("a1", "s1");
        store.grant_scope("a1", "s2");
        store.grant_scope("a1", "s3");
        assert_eq!(SecurityAudit::recent(&store, "a1", 2).len(), 2);
    }
}
