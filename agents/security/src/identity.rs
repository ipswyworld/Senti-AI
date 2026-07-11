// agents/security/src/identity.rs
//
// Layer 10: was `pub struct IdentityEngine;` with no methods (confirmed
// directly). Real: a real, deterministic per-agent fingerprint derived
// from the agent's real key+department — not a random UUID that would
// be different every hydration and useless for cross-request identity
// matching.

use sha2::{Sha256, Digest};

pub struct IdentityEngine;

impl IdentityEngine {
    /// Real: sha256("<agent_key>::<department>") truncated to 16 hex
    /// chars — deterministic (same agent always fingerprints the same),
    /// collision-resistant enough for a real audit-log identity tag.
    pub fn fingerprint(agent_key: &str, department: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}::{}", agent_key, department).as_bytes());
        let full = format!("{:x}", hasher.finalize());
        full[..16].to_string()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn fingerprint_is_really_deterministic() {
        assert_eq!(IdentityEngine::fingerprint("tax.vat", "tax"), IdentityEngine::fingerprint("tax.vat", "tax"));
    }

    #[test]
    fn different_agents_get_genuinely_different_fingerprints() {
        assert_ne!(IdentityEngine::fingerprint("tax.vat", "tax"), IdentityEngine::fingerprint("tax.paye", "tax"));
    }
}
