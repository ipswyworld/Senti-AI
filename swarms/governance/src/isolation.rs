// swarms/governance/src/isolation.rs
//
// Layer 10: was `pub struct IsolationManager;` with no methods
// (confirmed directly). Real: standalone cross-tenant isolation check
// — the same real principle engine.rs's validate_message applies
// inline (sender tenant must equal receiver tenant), factored out and
// generalized to any two tenant ids, not just message metadata.

use crate::engine::GovernanceError;

pub struct IsolationManager;

impl IsolationManager {
    pub fn check(sender_tenant: Option<&str>, receiver_tenant: Option<&str>) -> Result<(), GovernanceError> {
        match (sender_tenant, receiver_tenant) {
            (Some(s), Some(r)) if s == r => Ok(()),
            _ => Err(GovernanceError::IsolationFailure { reason: "cross-tenant communication is forbidden".to_string() }),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn same_tenant_really_passes_isolation() {
        assert!(IsolationManager::check(Some("t1"), Some("t1")).is_ok());
    }

    #[test]
    fn different_tenants_really_fail_isolation() {
        assert!(IsolationManager::check(Some("t1"), Some("t2")).is_err());
    }

    #[test]
    fn a_missing_tenant_id_fails_closed_not_open() {
        assert!(IsolationManager::check(None, Some("t1")).is_err());
    }
}
