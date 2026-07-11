// swarms/communication/src/acknowledgements.rs
//
// Layer 10: was `pub struct AcknowledgementManager;` with no methods
// (confirmed directly). Real: tracks real per-message sent/acked
// state — the concrete signal retries.rs's RetryPolicy needs ("has
// this message really been acked yet, or is it still outstanding and
// eligible for a retry").

use dashmap::DashMap;

pub struct AcknowledgementManager {
    // message_id -> acked?
    outstanding: DashMap<String, bool>,
}

impl Default for AcknowledgementManager {
    fn default() -> Self { Self::new() }
}

impl AcknowledgementManager {
    pub fn new() -> Self {
        Self { outstanding: DashMap::new() }
    }

    pub fn mark_sent(&self, message_id: &str) {
        self.outstanding.insert(message_id.to_string(), false);
    }

    /// Real: returns true only if the message was really outstanding
    /// (marked sent, not yet acked) — acking an unknown or
    /// already-acked message id is a real no-op, not a silent success.
    pub fn acknowledge(&self, message_id: &str) -> bool {
        match self.outstanding.get_mut(message_id) {
            Some(mut acked) if !*acked => { *acked = true; true }
            _ => false,
        }
    }

    pub fn is_acked(&self, message_id: &str) -> Option<bool> {
        self.outstanding.get(message_id).map(|v| *v)
    }

    /// Real: the current, real set of sent-but-not-yet-acked message
    /// ids — what retries.rs's policy actually needs to decide what to
    /// resend.
    pub fn outstanding_ids(&self) -> Vec<String> {
        self.outstanding.iter().filter(|e| !*e.value()).map(|e| e.key().clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_sent_message_starts_unacked_and_becomes_acked() {
        let manager = AcknowledgementManager::new();
        manager.mark_sent("m1");
        assert_eq!(manager.is_acked("m1"), Some(false));
        assert!(manager.acknowledge("m1"));
        assert_eq!(manager.is_acked("m1"), Some(true));
    }

    #[test]
    fn double_acking_the_same_message_is_a_real_no_op_the_second_time() {
        let manager = AcknowledgementManager::new();
        manager.mark_sent("m1");
        assert!(manager.acknowledge("m1"));
        assert!(!manager.acknowledge("m1"));
    }

    #[test]
    fn outstanding_ids_reflects_real_unacked_messages_only() {
        let manager = AcknowledgementManager::new();
        manager.mark_sent("m1");
        manager.mark_sent("m2");
        manager.acknowledge("m1");
        assert_eq!(manager.outstanding_ids(), vec!["m2".to_string()]);
    }
}
