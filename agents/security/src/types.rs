// agents/security/src/types.rs
//
// Layer 10: was `pub struct SecurityType;` — a placeholder name never
// referenced anywhere else in the crate (confirmed via grep). Real
// shared types this crate's modules actually need: a trust-level
// classification derived from policies.rs's real decision, and a
// bundled security context callers pass through the real pipeline
// (authenticate -> authorize -> policy-check) instead of threading
// four separate loose parameters.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustLevel {
    Trusted,
    Elevated,
    Restricted,
    Quarantined,
}

impl TrustLevel {
    /// Real derivation from a real threat score — matches
    /// policies.rs's real max_threat_score gate at the boundary.
    pub fn from_threat_score(score: f64) -> Self {
        match score {
            s if s >= 75.0 => TrustLevel::Quarantined,
            s if s >= 50.0 => TrustLevel::Restricted,
            s if s >= 25.0 => TrustLevel::Elevated,
            _ => TrustLevel::Trusted,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub agent_id:  String,
    pub tenant_id: Option<String>,
    pub scopes:    Vec<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn trust_level_thresholds_match_real_policy_boundaries() {
        assert_eq!(TrustLevel::from_threat_score(0.0), TrustLevel::Trusted);
        assert_eq!(TrustLevel::from_threat_score(30.0), TrustLevel::Elevated);
        assert_eq!(TrustLevel::from_threat_score(60.0), TrustLevel::Restricted);
        assert_eq!(TrustLevel::from_threat_score(80.0), TrustLevel::Quarantined);
    }
}
