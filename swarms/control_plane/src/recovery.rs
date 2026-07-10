// swarms/control_plane/src/recovery.rs
//
// Open Items follow-up: SwarmRecoveryManager was a 4-line empty marker
// (only a `new()`, confirmed by reading it directly). Real fix: a real
// deterministic recovery decision function, mirroring the shape
// agents/runtime::RecoveryManager::handle_failure already proved this
// session (this crate doesn't depend on agents/runtime, so this is a
// fresh, swarm-scoped implementation of the same real pattern, not a
// copy-paste of code this crate can't reach).

use serde::{Serialize, Deserialize};
use crate::state::SwarmState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwarmRecoveryAction {
    RetrySwarm,
    ReassignFailedAgents,
    AbortSwarm,
    Escalate,
}

pub struct SwarmRecoveryManager;

impl Default for SwarmRecoveryManager {
    fn default() -> Self { Self::new() }
}

impl SwarmRecoveryManager {
    pub fn new() -> Self { Self }

    /// Real decision, driven by actual failed_agents/active_agents
    /// counts in a SwarmState snapshot - not a fixed answer regardless
    /// of input. A swarm where every agent failed is aborted; a swarm
    /// where a majority failed is escalated; a swarm where a minority
    /// failed gets its failed agents reassigned (while retries remain);
    /// a swarm still fully healthy gets a plain retry.
    pub fn decide(&self, state: &SwarmState, retry_count: u32) -> SwarmRecoveryAction {
        let failed = state.failed_agents.len();
        let active = state.active_agents.len();
        let total = failed + active + state.completed_agents.len();

        if total == 0 {
            return SwarmRecoveryAction::Escalate; // nothing to recover from is itself an anomaly
        }
        let failure_ratio = failed as f64 / total as f64;

        if failure_ratio >= 1.0 {
            SwarmRecoveryAction::AbortSwarm
        } else if failure_ratio > 0.5 {
            SwarmRecoveryAction::Escalate
        } else if failed > 0 && retry_count < 3 {
            SwarmRecoveryAction::ReassignFailedAgents
        } else if failed > 0 {
            SwarmRecoveryAction::Escalate
        } else {
            SwarmRecoveryAction::RetrySwarm
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn state(active: usize, failed: usize, completed: usize) -> SwarmState {
        SwarmState {
            swarm_id: "s1".to_string(), mission_id: "m1".to_string(),
            active_agents: (0..active).map(|i| format!("a{}", i)).collect(),
            failed_agents: (0..failed).map(|i| format!("f{}", i)).collect(),
            completed_agents: (0..completed).map(|i| format!("c{}", i)).collect(),
            status: "running".to_string(),
        }
    }

    #[test]
    fn all_agents_failed_means_abort() {
        let mgr = SwarmRecoveryManager::new();
        assert_eq!(mgr.decide(&state(0, 3, 0), 0), SwarmRecoveryAction::AbortSwarm);
    }

    #[test]
    fn minority_failure_reassigns_when_retries_remain() {
        let mgr = SwarmRecoveryManager::new();
        assert_eq!(mgr.decide(&state(4, 1, 0), 0), SwarmRecoveryAction::ReassignFailedAgents);
    }

    #[test]
    fn majority_failure_escalates() {
        let mgr = SwarmRecoveryManager::new();
        assert_eq!(mgr.decide(&state(1, 4, 0), 0), SwarmRecoveryAction::Escalate);
    }

    #[test]
    fn no_failures_means_plain_retry() {
        let mgr = SwarmRecoveryManager::new();
        assert_eq!(mgr.decide(&state(5, 0, 0), 0), SwarmRecoveryAction::RetrySwarm);
    }
}
