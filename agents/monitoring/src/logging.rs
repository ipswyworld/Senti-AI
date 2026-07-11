// agents/monitoring/src/logging.rs
//
// Layer 10: was `pub struct AgentLogger;` with no methods (confirmed
// directly). Real: thin wrapper over MonitoringStore's real, bounded
// per-agent log buffer.

use crate::store::MonitoringStore;

pub struct AgentLogger<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentLogger<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn log(&self, agent_id: &str, message: &str) {
        self.store.append_log(agent_id, message);
        ::tracing::debug!(agent_id, message, "agent log"); // fully-qualified — see telemetry.rs's comment on why
    }

    pub fn recent_logs(&self, agent_id: &str) -> Vec<String> {
        self.store.get(agent_id).map(|r| r.logs.into_iter().map(|(msg, _)| msg).collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn logged_messages_are_really_retrievable_in_order() {
        let store = MonitoringStore::new();
        let logger = AgentLogger::new(&store);
        logger.log("agent-1", "starting task");
        logger.log("agent-1", "task complete");
        let logs = logger.recent_logs("agent-1");
        assert_eq!(logs, vec!["starting task".to_string(), "task complete".to_string()]);
    }
}
