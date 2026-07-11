// agents/security/src/authorization.rs
//
// Layer 10: was `pub struct AuthorizationEngine;` with no methods
// (confirmed directly). Real: scope-based authorization checked
// against store.rs's real per-agent granted-scope set — distinct from
// agents/registry::RegistryPermissions (that's definition-level, "is
// this scope even declared for this agent type"; this is
// runtime-level, "has this specific live agent instance actually been
// granted this scope").

use crate::store::SecurityStore;
use crate::errors::SecurityError;

pub struct AuthorizationEngine;

impl AuthorizationEngine {
    pub fn authorize(store: &SecurityStore, agent_id: &str, scope: &str) -> Result<(), SecurityError> {
        if store.has_scope(agent_id, scope) {
            Ok(())
        } else {
            Err(SecurityError::AuthorizationDenied)
        }
    }

    pub fn authorize_all(store: &SecurityStore, agent_id: &str, scopes: &[&str]) -> Result<(), SecurityError> {
        for scope in scopes {
            Self::authorize(store, agent_id, scope)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn authorize_denies_a_real_ungranted_scope() {
        let store = SecurityStore::new();
        assert!(AuthorizationEngine::authorize(&store, "a1", "accounting").is_err());
    }

    #[test]
    fn authorize_all_fails_if_any_real_scope_is_missing() {
        let store = SecurityStore::new();
        store.grant_scope("a1", "accounting");
        assert!(AuthorizationEngine::authorize_all(&store, "a1", &["accounting", "legal"]).is_err());
        store.grant_scope("a1", "legal");
        assert!(AuthorizationEngine::authorize_all(&store, "a1", &["accounting", "legal"]).is_ok());
    }
}
