// agents/registry/src/health.rs
//
// Layer 10: was `pub struct RegistryHealthTracker;` with no methods
// (confirmed directly). Real: tracks the registry's OWN health (did the
// last reload succeed, how many definitions failed real governance) —
// distinct from agents/monitoring (per-agent-INSTANCE health), this is
// "is the registry itself in a good state."

use std::sync::atomic::{AtomicU32, AtomicBool, Ordering};

pub struct RegistryHealthTracker {
    last_reload_succeeded: AtomicBool,
    last_reload_rejected_count: AtomicU32,
    total_reloads: AtomicU32,
}

impl Default for RegistryHealthTracker {
    fn default() -> Self { Self::new() }
}

impl RegistryHealthTracker {
    pub fn new() -> Self {
        Self {
            last_reload_succeeded: AtomicBool::new(true),
            last_reload_rejected_count: AtomicU32::new(0),
            total_reloads: AtomicU32::new(0),
        }
    }

    pub fn record_reload(&self, rejected_count: u32) {
        self.total_reloads.fetch_add(1, Ordering::SeqCst);
        self.last_reload_rejected_count.store(rejected_count, Ordering::SeqCst);
        self.last_reload_succeeded.store(rejected_count == 0, Ordering::SeqCst);
    }

    pub fn is_healthy(&self) -> bool {
        self.last_reload_succeeded.load(Ordering::SeqCst)
    }

    pub fn total_reloads(&self) -> u32 {
        self.total_reloads.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_reload_with_real_rejections_makes_the_tracker_unhealthy() {
        let tracker = RegistryHealthTracker::new();
        tracker.record_reload(2);
        assert!(!tracker.is_healthy());
        tracker.record_reload(0);
        assert!(tracker.is_healthy());
        assert_eq!(tracker.total_reloads(), 2);
    }
}
