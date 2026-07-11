// agents/security/src/compliance.rs
//
// Layer 10: was `pub struct ComplianceManager;` with no methods
// (confirmed directly). Real, narrow check distinct from
// platform-level compliance (jurisdictions/ rule packs, KYC/AML
// investigations, already real elsewhere in this codebase): this is
// agent-runtime-level — does this agent instance have a real,
// unrevoked certificate and a clean incident record, the minimum bar
// for "this agent is compliant to keep running."

use crate::store::SecurityStore;

#[derive(Debug, Clone, PartialEq)]
pub struct ComplianceReport {
    pub agent_id:          String,
    pub has_valid_certificate: bool,
    pub open_incidents:    usize,
    pub compliant:         bool,
}

pub struct ComplianceManager;

impl ComplianceManager {
    pub fn check(store: &SecurityStore, agent_id: &str) -> ComplianceReport {
        let record = store.get_or_create(agent_id);
        let has_valid_certificate = record.certificates.iter().any(|c| !c.revoked);
        let open_incidents = record.incidents.iter().filter(|i| !i.closed).count();
        ComplianceReport {
            agent_id: agent_id.to_string(),
            has_valid_certificate,
            open_incidents,
            compliant: has_valid_certificate && open_incidents == 0,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn an_agent_with_no_real_certificate_is_not_compliant() {
        let store = SecurityStore::new();
        assert!(!ComplianceManager::check(&store, "a1").compliant);
    }

    #[test]
    fn a_real_valid_certificate_and_no_open_incidents_is_compliant() {
        let store = SecurityStore::new();
        store.issue_certificate("a1", "cert-1");
        let report = ComplianceManager::check(&store, "a1");
        assert!(report.compliant);
    }

    #[test]
    fn an_open_incident_really_breaks_compliance() {
        let store = SecurityStore::new();
        store.issue_certificate("a1", "cert-1");
        store.open_incident("a1", "low", "x");
        assert!(!ComplianceManager::check(&store, "a1").compliant);
    }
}
