// agents/monitoring/src/alerts.rs
//
// Layer 10: was `pub struct AlertManager;` with no methods (confirmed
// directly). Real: thin, purpose-named wrapper over MonitoringStore's
// real alert list.

use crate::store::{MonitoringStore, Alert};

pub struct AlertManager<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AlertManager<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn raise(&self, agent_id: &str, severity: &str, message: &str) -> u32 {
        self.store.raise_alert(agent_id, severity, message)
    }

    pub fn resolve(&self, agent_id: &str, alert_id: u32) -> bool {
        self.store.resolve_alert(agent_id, alert_id)
    }

    pub fn unresolved(&self, agent_id: &str) -> Vec<Alert> {
        self.store.get(agent_id).map(|r| r.active_alerts.into_iter().filter(|a| !a.resolved).collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn unresolved_only_lists_real_open_alerts() {
        let store = MonitoringStore::new();
        let manager = AlertManager::new(&store);
        let id1 = manager.raise("agent-1", "high", "a");
        manager.raise("agent-1", "low", "b");
        manager.resolve("agent-1", id1);
        let open = manager.unresolved("agent-1");
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].message, "b");
    }
}
