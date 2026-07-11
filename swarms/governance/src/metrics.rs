// swarms/governance/src/metrics.rs
//
// Layer 10: was `pub struct PolicyMetrics;` with no methods (confirmed
// directly). Real: atomic counters over the real GovernanceEvent
// lifecycle events.rs already models.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct PolicyMetrics {
    authorizations_granted: AtomicU64,
    authorizations_denied:  AtomicU64,
    policy_violations:      AtomicU64,
    budget_exceeded:        AtomicU64,
}

impl PolicyMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_authorization_granted(&self) { self.authorizations_granted.fetch_add(1, Ordering::Relaxed); }
    pub fn record_authorization_denied(&self)  { self.authorizations_denied.fetch_add(1, Ordering::Relaxed); }
    pub fn record_policy_violation(&self)      { self.policy_violations.fetch_add(1, Ordering::Relaxed); }
    pub fn record_budget_exceeded(&self)       { self.budget_exceeded.fetch_add(1, Ordering::Relaxed); }

    pub fn authorizations_granted(&self) -> u64 { self.authorizations_granted.load(Ordering::Relaxed) }
    pub fn authorizations_denied(&self) -> u64 { self.authorizations_denied.load(Ordering::Relaxed) }
    pub fn policy_violations(&self) -> u64 { self.policy_violations.load(Ordering::Relaxed) }
    pub fn budget_exceeded(&self) -> u64 { self.budget_exceeded.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_really_reflect_recorded_events() {
        let metrics = PolicyMetrics::new();
        metrics.record_authorization_granted();
        metrics.record_authorization_denied();
        metrics.record_authorization_denied();
        assert_eq!(metrics.authorizations_granted(), 1);
        assert_eq!(metrics.authorizations_denied(), 2);
    }
}
