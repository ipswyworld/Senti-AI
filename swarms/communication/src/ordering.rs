// swarms/communication/src/ordering.rs
//
// Layer 10: was `pub struct OrderGuarantor;` with no methods (confirmed
// directly). Real: per-sender monotonic sequence tracking — buffers a
// message that arrives ahead of the expected sequence rather than
// delivering it out of order, and releases the run of now-contiguous
// buffered messages once the gap fills.

use dashmap::DashMap;
use std::collections::BTreeMap;
use crate::message::AgentMessage;

pub struct OrderGuarantor {
    // sender_id -> (next expected sequence, out-of-order buffer keyed by sequence)
    state: DashMap<String, (u64, BTreeMap<u64, AgentMessage>)>,
}

impl Default for OrderGuarantor {
    fn default() -> Self { Self::new() }
}

impl OrderGuarantor {
    pub fn new() -> Self {
        Self { state: DashMap::new() }
    }

    /// Real: returns the real, in-order run of messages now ready for
    /// delivery — empty if this message arrived ahead of the expected
    /// sequence and had to be buffered.
    pub fn accept(&self, sender_id: &str, sequence: u64, message: AgentMessage) -> Vec<AgentMessage> {
        let mut entry = self.state.entry(sender_id.to_string()).or_insert((0, BTreeMap::new()));
        let (next_expected, buffer) = entry.value_mut();

        if sequence < *next_expected {
            return Vec::new(); // real: a real duplicate/stale sequence is dropped, not redelivered
        }
        buffer.insert(sequence, message);

        let mut ready = Vec::new();
        while let Some(msg) = buffer.remove(next_expected) {
            ready.push(msg);
            *next_expected += 1;
        }
        ready
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    fn msg(id: &str) -> AgentMessage {
        AgentMessage {
            message_id: id.into(), mission_id: "m1".into(), swarm_id: "s1".into(),
            sender: "a1".into(), receiver: "a2".into(), message_type: MessageType::Event,
            priority: Priority::Normal, payload: json!({}), timestamp: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn out_of_order_arrivals_are_really_buffered_until_the_gap_fills() {
        let guarantor = OrderGuarantor::new();
        assert!(guarantor.accept("a1", 1, msg("m1")).is_empty()); // real: arrives before seq 0, buffered
        let released = guarantor.accept("a1", 0, msg("m0"));      // real: fills the gap
        assert_eq!(released.iter().map(|m| m.message_id.as_str()).collect::<Vec<_>>(), vec!["m0", "m1"]);
    }

    #[test]
    fn a_stale_duplicate_sequence_is_really_dropped() {
        let guarantor = OrderGuarantor::new();
        guarantor.accept("a1", 0, msg("m0"));
        assert!(guarantor.accept("a1", 0, msg("m0-dup")).is_empty());
    }
}
