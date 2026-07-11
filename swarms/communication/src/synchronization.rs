// swarms/communication/src/synchronization.rs
//
// Layer 10: was `pub struct CommunicationSynchronizer;` with no
// methods (confirmed directly). Real: a named rendezvous barrier — N
// participants each real-check-in once, and the barrier is only
// really considered satisfied once every expected participant has
// arrived. This is the concrete mechanism behind
// MessageType::Synchronization/Checkpoint messages: e.g. "wait until
// every worker in this mission has confirmed the checkpoint before
// continuing."

use dashmap::DashMap;
use std::collections::HashSet;

pub struct CommunicationSynchronizer {
    // barrier_id -> (expected participants, arrived participants)
    barriers: DashMap<String, (HashSet<String>, HashSet<String>)>,
}

impl Default for CommunicationSynchronizer {
    fn default() -> Self { Self::new() }
}

impl CommunicationSynchronizer {
    pub fn new() -> Self {
        Self { barriers: DashMap::new() }
    }

    pub fn create_barrier(&self, barrier_id: &str, expected: &[String]) {
        self.barriers.insert(barrier_id.to_string(), (expected.iter().cloned().collect(), HashSet::new()));
    }

    /// Real: real-records the arrival and returns whether the barrier
    /// is NOW satisfied — an unexpected participant checking in does
    /// not count toward satisfaction (fail-closed, not permissive).
    pub fn check_in(&self, barrier_id: &str, participant_id: &str) -> bool {
        let Some(mut entry) = self.barriers.get_mut(barrier_id) else { return false };
        let (expected, arrived) = entry.value_mut();
        if expected.contains(participant_id) {
            arrived.insert(participant_id.to_string());
        }
        arrived.len() == expected.len() && !expected.is_empty()
    }

    pub fn is_satisfied(&self, barrier_id: &str) -> bool {
        self.barriers.get(barrier_id).map(|e| { let (expected, arrived) = e.value(); arrived.len() == expected.len() && !expected.is_empty() }).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_barrier_is_only_satisfied_once_every_real_participant_checks_in() {
        let sync = CommunicationSynchronizer::new();
        sync.create_barrier("checkpoint-1", &["a1".to_string(), "a2".to_string()]);
        assert!(!sync.check_in("checkpoint-1", "a1"));
        assert!(sync.check_in("checkpoint-1", "a2"));
        assert!(sync.is_satisfied("checkpoint-1"));
    }

    #[test]
    fn an_unexpected_participant_does_not_falsely_satisfy_the_barrier() {
        let sync = CommunicationSynchronizer::new();
        sync.create_barrier("checkpoint-1", &["a1".to_string()]);
        assert!(!sync.check_in("checkpoint-1", "ghost"));
        assert!(!sync.is_satisfied("checkpoint-1"));
    }
}
