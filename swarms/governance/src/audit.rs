// swarms/governance/src/audit.rs
//
// Layer 10: was `pub struct AuditManager;` with no methods (confirmed
// directly). Real: bounded, per-tenant governance audit trail — same
// pattern established in agents/security::store's audit_log this same
// pass.

use dashmap::DashMap;
use chrono::{DateTime, Utc};

const MAX_ENTRIES_PER_TENANT: usize = 500;

pub struct AuditManager {
    log: DashMap<String, Vec<(String, DateTime<Utc>)>>,
}

impl Default for AuditManager {
    fn default() -> Self { Self::new() }
}

impl AuditManager {
    pub fn new() -> Self {
        Self { log: DashMap::new() }
    }

    pub fn record(&self, tenant_id: &str, message: &str) {
        let mut entries = self.log.entry(tenant_id.to_string()).or_default();
        entries.push((message.to_string(), senti_chronos::Chronos.utc_now()));
        if entries.len() > MAX_ENTRIES_PER_TENANT {
            let overflow = entries.len() - MAX_ENTRIES_PER_TENANT;
            entries.drain(0..overflow);
        }
    }

    pub fn trail(&self, tenant_id: &str) -> Vec<(String, DateTime<Utc>)> {
        self.log.get(tenant_id).map(|e| e.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn recorded_entries_are_really_retrievable_per_tenant() {
        let manager = AuditManager::new();
        manager.record("t1", "approval granted");
        manager.record("t2", "budget exceeded");
        assert_eq!(manager.trail("t1").len(), 1);
        assert_eq!(manager.trail("t1")[0].0, "approval granted");
        assert_eq!(manager.trail("t2").len(), 1);
    }
}
