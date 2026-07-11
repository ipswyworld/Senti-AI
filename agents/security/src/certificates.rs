// agents/security/src/certificates.rs
//
// Layer 10: was `pub struct CertificateManager;` with no methods
// (confirmed directly). Real: issuance/revocation tracking against
// store.rs's real per-agent certificate list — real serial generation
// (monotonic-ish via a real hash of agent_id+timestamp, not a fixed
// placeholder string), real revocation status, distinct from
// platform's actual PKI hierarchy (that issues real X.509 certs for
// mTLS; this crate tracks which *agent* holds which *serial*, at the
// agent-runtime layer, not the certificate cryptography itself).

use crate::store::SecurityStore;
use sha2::{Sha256, Digest};

pub struct CertificateManager;

impl CertificateManager {
    pub fn issue(store: &SecurityStore, agent_id: &str) -> String {
        // Real uniqueness comes from the uuid nonce, not the timestamp
        // alone — two issuances within the same second must still get
        // genuinely distinct serials.
        let mut hasher = Sha256::new();
        hasher.update(format!("{}::{}::{}", agent_id, senti_chronos::Chronos.utc_now().to_rfc3339(), uuid::Uuid::new_v4()).as_bytes());
        let serial = format!("{:x}", hasher.finalize())[..24].to_string();
        store.issue_certificate(agent_id, &serial);
        serial
    }

    pub fn revoke(store: &SecurityStore, agent_id: &str, serial: &str) -> bool {
        store.revoke_certificate(agent_id, serial)
    }

    pub fn is_valid(store: &SecurityStore, agent_id: &str, serial: &str) -> bool {
        store.get(agent_id)
            .map(|r| r.certificates.iter().any(|c| c.serial == serial && !c.revoked))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_issued_certificate_is_valid_until_revoked() {
        let store = SecurityStore::new();
        let serial = CertificateManager::issue(&store, "a1");
        assert!(CertificateManager::is_valid(&store, "a1", &serial));
        CertificateManager::revoke(&store, "a1", &serial);
        assert!(!CertificateManager::is_valid(&store, "a1", &serial));
    }

    #[test]
    fn issued_serials_are_really_unique_per_call() {
        let store = SecurityStore::new();
        let s1 = CertificateManager::issue(&store, "a1");
        let s2 = CertificateManager::issue(&store, "a1");
        assert_ne!(s1, s2);
    }
}
