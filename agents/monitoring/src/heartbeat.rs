// agents/monitoring/src/heartbeat.rs
//
// Layer 10: was `pub struct AgentHeartbeatObserver;` with no methods
// (confirmed directly). Real: distinct from agents/lifecycle's own
// heartbeat.rs (that one gates real lifecycle transitions; this one is
// the monitoring-side observer that raises a real alert when a beat
// goes missing, rather than just tracking the timestamp).

use crate::store::MonitoringStore;

pub struct AgentHeartbeatObserver<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentHeartbeatObserver<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn observe(&self, agent_id: &str) {
        self.store.record_heartbeat(agent_id);
    }

    /// Real: checks real staleness and raises a real alert (once — see
    /// the has-open-heartbeat-alert guard below) rather than a bare
    /// boolean the caller has to remember to act on.
    pub fn check_and_alert(&self, agent_id: &str, stale_after_seconds: i64) -> bool {
        let Some(record) = self.store.get(agent_id) else { return false };
        let is_stale = match record.last_heartbeat {
            None => true,
            Some(last) => (senti_chronos::Chronos.utc_now() - last).num_seconds() > stale_after_seconds,
        };

        if is_stale {
            let already_alerted = record.active_alerts.iter().any(|a| !a.resolved && a.message.contains("heartbeat"));
            if !already_alerted {
                self.store.raise_alert(agent_id, "medium", "heartbeat missed real staleness threshold");
            }
        }
        is_stale
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_stale_agent_gets_a_real_alert_raised_exactly_once() {
        let store = MonitoringStore::new();
        store.record_heartbeat("agent-1");
        let observer = AgentHeartbeatObserver::new(&store);
        assert!(observer.check_and_alert("agent-1", -1));
        assert!(observer.check_and_alert("agent-1", -1)); // second call, same staleness
        let alerts = store.get("agent-1").unwrap().active_alerts;
        let heartbeat_alerts = alerts.iter().filter(|a| a.message.contains("heartbeat")).count();
        assert_eq!(heartbeat_alerts, 1); // not duplicated
    }
}
