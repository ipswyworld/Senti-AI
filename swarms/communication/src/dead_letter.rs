// swarms/communication/src/dead_letter.rs
//
// Layer 10: was `pub struct DeadLetterQueue;` with no methods
// (confirmed directly). Real: a bounded collection of messages that
// really failed final delivery (expired, exhausted retries, rejected)
// with the real reason attached — so a failed AgentMessage is
// inspectable rather than silently vanishing.

use std::sync::Mutex;
use crate::message::AgentMessage;

#[derive(Debug, Clone)]
pub struct DeadLetter {
    pub message: AgentMessage,
    pub reason:  String,
}

const MAX_RETAINED: usize = 500;

pub struct DeadLetterQueue {
    letters: Mutex<Vec<DeadLetter>>,
}

impl Default for DeadLetterQueue {
    fn default() -> Self { Self::new() }
}

impl DeadLetterQueue {
    pub fn new() -> Self {
        Self { letters: Mutex::new(Vec::new()) }
    }

    pub fn push(&self, message: AgentMessage, reason: &str) {
        let mut letters = self.letters.lock().unwrap_or_else(|e| e.into_inner());
        letters.push(DeadLetter { message, reason: reason.to_string() });
        if letters.len() > MAX_RETAINED {
            let overflow = letters.len() - MAX_RETAINED;
            letters.drain(0..overflow);
        }
    }

    pub fn drain_all(&self) -> Vec<DeadLetter> {
        let mut letters = self.letters.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *letters)
    }

    pub fn len(&self) -> usize {
        self.letters.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    fn msg() -> AgentMessage {
        AgentMessage {
            message_id: "m1".into(), mission_id: "m".into(), swarm_id: "s".into(),
            sender: "a1".into(), receiver: "a2".into(), message_type: MessageType::Command,
            priority: Priority::Normal, payload: json!({}), timestamp: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn a_real_pushed_message_is_really_retrievable_with_its_reason() {
        let dlq = DeadLetterQueue::new();
        dlq.push(msg(), "mailbox full after max retries");
        let letters = dlq.drain_all();
        assert_eq!(letters.len(), 1);
        assert_eq!(letters[0].reason, "mailbox full after max retries");
    }

    #[test]
    fn drain_all_really_empties_the_queue() {
        let dlq = DeadLetterQueue::new();
        dlq.push(msg(), "expired");
        dlq.drain_all();
        assert!(dlq.is_empty());
    }
}
