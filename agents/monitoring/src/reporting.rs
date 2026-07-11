// agents/monitoring/src/reporting.rs
//
// Layer 10: was `pub struct AgentReporting;` with no methods (confirmed
// directly). Real: a human-readable real summary string composed from
// diagnostics.rs's real report — the "send this in a Slack alert" text
// form, distinct from DiagnosticReport's structured JSON form.

use crate::store::MonitoringStore;
use crate::diagnostics::AgentDiagnostics;

pub struct AgentReporting<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentReporting<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn summary_text(&self, agent_id: &str, stale_after_seconds: i64) -> String {
        let report = AgentDiagnostics::new(self.store).run(agent_id, stale_after_seconds);
        format!(
            "Agent '{}': health={:?}, {} unresolved alert(s), {} events recorded, last heartbeat: {}",
            report.agent_id, report.health, report.unresolved_alerts, report.total_events,
            report.last_heartbeat.map(|t| t.to_rfc3339()).unwrap_or_else(|| "never".to_string()),
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn summary_text_reflects_real_composed_diagnostics() {
        let store = MonitoringStore::new();
        store.raise_alert("agent-1", "high", "x");
        let reporting = AgentReporting::new(&store);
        let text = reporting.summary_text("agent-1", 90);
        assert!(text.contains("agent-1"));
        assert!(text.contains("1 unresolved alert"));
    }
}
