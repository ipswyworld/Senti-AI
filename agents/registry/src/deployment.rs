// agents/registry/src/deployment.rs
//
// Layer 10: was `pub struct DeploymentTracker;` with no methods
// (confirmed directly). Real: a real, thread-safe in-memory deployment
// event log — when a definition was (re)loaded and at what version, the
// actual audit trail a real "what changed and when" question needs.

use dashmap::DashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct DeploymentRecord {
    pub agent_key: String,
    pub version:   String,
    pub deployed_at: DateTime<Utc>,
}

pub struct DeploymentTracker {
    history: DashMap<String, Vec<DeploymentRecord>>,
}

impl Default for DeploymentTracker {
    fn default() -> Self { Self::new() }
}

impl DeploymentTracker {
    pub fn new() -> Self {
        Self { history: DashMap::new() }
    }

    pub fn record_deployment(&self, agent_key: &str, version: &str) {
        self.history.entry(agent_key.to_string()).or_default().push(DeploymentRecord {
            agent_key: agent_key.to_string(), version: version.to_string(), deployed_at: senti_chronos::Chronos.utc_now(),
        });
    }

    pub fn history_of(&self, agent_key: &str) -> Vec<DeploymentRecord> {
        self.history.get(agent_key).map(|r| r.clone()).unwrap_or_default()
    }

    pub fn current_version(&self, agent_key: &str) -> Option<String> {
        self.history.get(agent_key)?.last().map(|r| r.version.clone())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn deployment_history_records_real_ordered_versions() {
        let tracker = DeploymentTracker::new();
        tracker.record_deployment("t.a", "1.0.0");
        tracker.record_deployment("t.a", "1.1.0");
        assert_eq!(tracker.history_of("t.a").len(), 2);
        assert_eq!(tracker.current_version("t.a"), Some("1.1.0".to_string()));
    }
}
