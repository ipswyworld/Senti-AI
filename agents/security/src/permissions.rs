// agents/security/src/permissions.rs
//
// Layer 10: was `pub struct SecurityPermissions;` with no methods
// (confirmed directly). Real: administers store.rs's real
// granted-scope set — the write side of authorization.rs's read-only
// check, kept as a separate module since granting/revoking is a
// distinct, more sensitive operation than checking.

use crate::store::SecurityStore;

pub struct SecurityPermissions;

impl SecurityPermissions {
    pub fn grant(store: &SecurityStore, agent_id: &str, scope: &str) {
        store.grant_scope(agent_id, scope);
    }

    pub fn revoke(store: &SecurityStore, agent_id: &str, scope: &str) {
        store.revoke_scope(agent_id, scope);
    }

    pub fn list_granted(store: &SecurityStore, agent_id: &str) -> Vec<String> {
        store.get(agent_id).map(|r| r.granted_scopes.into_iter().collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn grant_then_revoke_really_changes_the_real_granted_set() {
        let store = SecurityStore::new();
        SecurityPermissions::grant(&store, "a1", "accounting");
        assert_eq!(SecurityPermissions::list_granted(&store, "a1"), vec!["accounting".to_string()]);
        SecurityPermissions::revoke(&store, "a1", "accounting");
        assert!(SecurityPermissions::list_granted(&store, "a1").is_empty());
    }
}
