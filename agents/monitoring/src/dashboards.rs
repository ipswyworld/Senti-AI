// agents/monitoring/src/dashboards.rs
//
// Layer 10: was `pub struct DashboardManager;` with no methods
// (confirmed directly). Real: a fleet-wide real snapshot suitable for
// rendering a dashboard — every agent's real current health + open
// alert count, not per-agent detail (that's diagnostics.rs's job).

use crate::store::MonitoringStore;
use crate::health::AgentHealthMonitor;
use crate::types::HealthStatus;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DashboardRow {
    pub agent_id:  String,
    pub health:     HealthStatus,
    pub open_alerts: usize,
}

pub struct DashboardManager<'a> {
    store: &'a MonitoringStore,
}

impl<'a> DashboardManager<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn fleet_snapshot(&self, stale_after_seconds: i64) -> Vec<DashboardRow> {
        let health_monitor = AgentHealthMonitor::new(self.store);
        self.store.all_agent_ids().into_iter().map(|agent_id| {
            let health = health_monitor.evaluate(&agent_id, stale_after_seconds);
            let open_alerts = self.store.get(&agent_id).map(|r| r.active_alerts.iter().filter(|a| !a.resolved).count()).unwrap_or(0);
            DashboardRow { agent_id, health, open_alerts }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn fleet_snapshot_covers_every_real_known_agent() {
        let store = MonitoringStore::new();
        store.get_or_create("agent-1");
        store.raise_alert("agent-2", "high", "x");
        let dashboard = DashboardManager::new(&store);
        let snapshot = dashboard.fleet_snapshot(90);
        assert_eq!(snapshot.len(), 2);
        let agent2 = snapshot.iter().find(|r| r.agent_id == "agent-2").unwrap();
        assert_eq!(agent2.open_alerts, 1);
    }
}
