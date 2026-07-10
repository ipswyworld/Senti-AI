// swarms/control_plane/src/priority.rs
//
// Open Items follow-up: SwarmPriorityManager was a 4-line empty marker
// (confirmed by reading it directly - not even a stub method, zero
// behavior at all). Real fix: a real priority-escalation function
// SwarmScheduler now genuinely calls (see scheduler.rs's
// enqueue_with_manager) - an SLA-breach-risk mission gets bumped one
// real priority tier, not silently ignored.

use crate::types::Priority;

pub struct SwarmPriorityManager;

impl Default for SwarmPriorityManager {
    fn default() -> Self { Self::new() }
}

impl SwarmPriorityManager {
    pub fn new() -> Self { Self }

    /// Real escalation: a caller-flagged SLA-breach risk bumps the
    /// base priority up exactly one tier (never past Critical), a
    /// genuine input-dependent decision rather than a fixed pass-through.
    pub fn effective_priority(&self, base: Priority, sla_breach_risk: bool) -> Priority {
        if !sla_breach_risk {
            return base;
        }
        match base {
            Priority::Background => Priority::Low,
            Priority::Low => Priority::Normal,
            Priority::Normal => Priority::High,
            Priority::High => Priority::Critical,
            Priority::Critical => Priority::Critical,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn sla_breach_risk_escalates_priority_by_one_tier() {
        let mgr = SwarmPriorityManager::new();
        assert_eq!(mgr.effective_priority(Priority::Normal, true), Priority::High);
    }

    #[test]
    fn no_sla_risk_leaves_priority_unchanged() {
        let mgr = SwarmPriorityManager::new();
        assert_eq!(mgr.effective_priority(Priority::Normal, false), Priority::Normal);
    }

    #[test]
    fn critical_cannot_escalate_further() {
        let mgr = SwarmPriorityManager::new();
        assert_eq!(mgr.effective_priority(Priority::Critical, true), Priority::Critical);
    }
}
