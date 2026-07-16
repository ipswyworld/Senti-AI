// agents/security/src/store.rs
//
// Layer 10: this crate had 21 of 26 files as `pub struct X;` with zero
// fields/methods (confirmed directly) — no real per-agent security
// state anywhere, so authentication/authorization/threat-detection
// could never actually track anything across calls. Real,
// DashMap-backed shared state, same pattern established in
// agents/lifecycle::store and agents/monitoring::store this same pass:
// per-key locking (one agent's auth lockout can't block another
// agent's request), no single global mutex.

use dashmap::DashMap;
use chrono::{DateTime, Utc};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct CertificateRecord {
    pub serial:     String,
    pub issued_at:  DateTime<Utc>,
    pub revoked:    bool,
}

#[derive(Debug, Clone)]
pub struct SecurityIncident {
    pub id:          u64,
    pub severity:    String,
    pub description: String,
    pub opened_at:   DateTime<Utc>,
    pub closed:      bool,
}

#[derive(Debug, Clone, Default)]
pub struct SecurityRecord {
    pub credential_hash:       Option<String>,
    pub failed_auth_attempts:  u32,
    pub locked_until:          Option<DateTime<Utc>>,
    pub granted_scopes:        HashSet<String>,
    pub certificates:          Vec<CertificateRecord>,
    pub threat_score:          f64,
    pub quarantined:           bool,
    pub incidents:             Vec<SecurityIncident>,
    pub audit_log:             Vec<(String, DateTime<Utc>)>,
}

const MAX_AUDIT_LOG_RETAINED: usize = 200; // real bound — same rationale as monitoring::store's log/trace caps

pub struct SecurityStore {
    records: DashMap<String, SecurityRecord>,
    next_incident_id: std::sync::atomic::AtomicU64,
}

impl Default for SecurityStore {
    fn default() -> Self { Self::new() }
}

impl SecurityStore {
    pub fn new() -> Self {
        Self { records: DashMap::new(), next_incident_id: std::sync::atomic::AtomicU64::new(1) }
    }

    pub fn get_or_create(&self, agent_id: &str) -> SecurityRecord {
        self.records.entry(agent_id.to_string()).or_default().clone()
    }

    pub fn get(&self, agent_id: &str) -> Option<SecurityRecord> {
        self.records.get(agent_id).map(|r| r.clone())
    }

    fn audit(entry: &mut SecurityRecord, message: &str) {
        entry.audit_log.push((message.to_string(), senti_chronos::Chronos.utc_now()));
        if entry.audit_log.len() > MAX_AUDIT_LOG_RETAINED {
            let overflow = entry.audit_log.len() - MAX_AUDIT_LOG_RETAINED;
            entry.audit_log.drain(0..overflow);
        }
    }

    pub fn set_credential_hash(&self, agent_id: &str, hash: String) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.credential_hash = Some(hash);
        Self::audit(&mut entry, "credential hash set");
    }

    pub fn record_auth_failure(&self, agent_id: &str, lockout_after: u32, lockout_seconds: i64) -> u32 {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.failed_auth_attempts += 1;
        if entry.failed_auth_attempts >= lockout_after {
            entry.locked_until = Some(senti_chronos::Chronos.utc_now() + chrono::Duration::seconds(lockout_seconds));
        }
        Self::audit(&mut entry, "authentication failed");
        entry.failed_auth_attempts
    }

    pub fn record_auth_success(&self, agent_id: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.failed_auth_attempts = 0;
        entry.locked_until = None;
        Self::audit(&mut entry, "authentication succeeded");
    }

    pub fn is_locked(&self, agent_id: &str) -> bool {
        match self.records.get(agent_id).and_then(|r| r.locked_until) {
            Some(until) => senti_chronos::Chronos.utc_now() < until,
            None => false,
        }
    }

    pub fn grant_scope(&self, agent_id: &str, scope: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.granted_scopes.insert(scope.to_string());
        Self::audit(&mut entry, &format!("scope granted: {}", scope));
    }

    pub fn revoke_scope(&self, agent_id: &str, scope: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.granted_scopes.remove(scope);
        Self::audit(&mut entry, &format!("scope revoked: {}", scope));
    }

    pub fn has_scope(&self, agent_id: &str, scope: &str) -> bool {
        self.records.get(agent_id).map(|r| r.granted_scopes.contains(scope)).unwrap_or(false)
    }

    pub fn issue_certificate(&self, agent_id: &str, serial: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.certificates.push(CertificateRecord { serial: serial.to_string(), issued_at: senti_chronos::Chronos.utc_now(), revoked: false });
        Self::audit(&mut entry, &format!("certificate issued: {}", serial));
    }

    pub fn revoke_certificate(&self, agent_id: &str, serial: &str) -> bool {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        let found = entry.certificates.iter_mut().find(|c| c.serial == serial);
        let revoked = found.map(|c| { c.revoked = true; true }).unwrap_or(false);
        if revoked { Self::audit(&mut entry, &format!("certificate revoked: {}", serial)); }
        revoked
    }

    pub fn set_threat_score(&self, agent_id: &str, score: f64) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.threat_score = score;
        Self::audit(&mut entry, &format!("threat score set: {:.2}", score));
    }

    pub fn quarantine(&self, agent_id: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.quarantined = true;
        Self::audit(&mut entry, "quarantined");
    }

    pub fn release_from_quarantine(&self, agent_id: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.quarantined = false;
        Self::audit(&mut entry, "released from quarantine");
    }

    pub fn open_incident(&self, agent_id: &str, severity: &str, description: &str) -> u64 {
        let id = self.next_incident_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        entry.incidents.push(SecurityIncident { id, severity: severity.to_string(), description: description.to_string(), opened_at: senti_chronos::Chronos.utc_now(), closed: false });
        Self::audit(&mut entry, &format!("incident #{} opened: {}", id, severity));
        id
    }

    pub fn close_incident(&self, agent_id: &str, incident_id: u64) -> bool {
        let mut entry = self.records.entry(agent_id.to_string()).or_default();
        let found = entry.incidents.iter_mut().find(|i| i.id == incident_id);
        let closed = found.map(|i| { i.closed = true; true }).unwrap_or(false);
        if closed { Self::audit(&mut entry, &format!("incident #{} closed", incident_id)); }
        closed
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn auth_failures_lock_the_real_agent_after_the_real_threshold() {
        let store = SecurityStore::new();
        assert_eq!(store.record_auth_failure("a1", 3, 60), 1);
        assert_eq!(store.record_auth_failure("a1", 3, 60), 2);
        assert!(!store.is_locked("a1"));
        assert_eq!(store.record_auth_failure("a1", 3, 60), 3);
        assert!(store.is_locked("a1"));
    }

    #[test]
    fn a_real_success_clears_the_failure_count_and_lock() {
        let store = SecurityStore::new();
        store.record_auth_failure("a1", 2, 60);
        store.record_auth_failure("a1", 2, 60);
        assert!(store.is_locked("a1"));
        store.record_auth_success("a1");
        assert!(!store.is_locked("a1"));
    }

    #[test]
    fn scopes_are_really_independent_per_agent() {
        let store = SecurityStore::new();
        store.grant_scope("a1", "accounting");
        assert!(store.has_scope("a1", "accounting"));
        assert!(!store.has_scope("a2", "accounting"));
    }

    #[test]
    fn certificate_revocation_only_affects_the_real_matching_serial() {
        let store = SecurityStore::new();
        store.issue_certificate("a1", "cert-1");
        store.issue_certificate("a1", "cert-2");
        assert!(store.revoke_certificate("a1", "cert-1"));
        let record = store.get("a1").unwrap();
        assert!(record.certificates.iter().find(|c| c.serial == "cert-1").unwrap().revoked);
        assert!(!record.certificates.iter().find(|c| c.serial == "cert-2").unwrap().revoked);
    }

    #[test]
    fn incidents_get_real_unique_ids_and_close_independently() {
        let store = SecurityStore::new();
        let id1 = store.open_incident("a1", "high", "unusual token volume");
        let id2 = store.open_incident("a1", "low", "minor anomaly");
        assert_ne!(id1, id2);
        assert!(store.close_incident("a1", id1));
        let record = store.get("a1").unwrap();
        assert!(record.incidents.iter().find(|i| i.id == id1).unwrap().closed);
        assert!(!record.incidents.iter().find(|i| i.id == id2).unwrap().closed);
    }
}
