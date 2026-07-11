// swarms/communication/src/mailbox.rs
//
// Layer 10: was `pub struct AgentMailbox;` with no fields/methods
// (confirmed directly). Real: a bounded, thread-safe per-agent inbox —
// real capacity enforcement (returns CommunicationError::MailboxFull
// rather than growing unbounded), real FIFO ordering.

use dashmap::DashMap;
use std::collections::VecDeque;
use crate::message::AgentMessage;
use crate::errors::CommunicationError;

pub struct AgentMailbox {
    inboxes:  DashMap<String, VecDeque<AgentMessage>>,
    capacity: usize,
}

impl AgentMailbox {
    pub fn new(capacity: usize) -> Self {
        Self { inboxes: DashMap::new(), capacity }
    }

    pub fn deliver(&self, message: AgentMessage) -> Result<(), CommunicationError> {
        let mut inbox = self.inboxes.entry(message.receiver.clone()).or_default();
        if inbox.len() >= self.capacity {
            return Err(CommunicationError::MailboxFull);
        }
        inbox.push_back(message);
        Ok(())
    }

    pub fn take_next(&self, agent_id: &str) -> Option<AgentMessage> {
        self.inboxes.get_mut(agent_id).and_then(|mut q| q.pop_front())
    }

    pub fn pending_count(&self, agent_id: &str) -> usize {
        self.inboxes.get(agent_id).map(|q| q.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    fn sample_message(receiver: &str) -> AgentMessage {
        AgentMessage {
            message_id: "m1".into(), mission_id: "mission-1".into(), swarm_id: "swarm-1".into(),
            sender: "a1".into(), receiver: receiver.into(), message_type: MessageType::Command,
            priority: Priority::Normal, payload: json!({}), timestamp: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn delivered_messages_are_really_retrievable_in_fifo_order() {
        let mailbox = AgentMailbox::new(10);
        mailbox.deliver(sample_message("a2")).unwrap();
        let mut second = sample_message("a2");
        second.message_id = "m2".into();
        mailbox.deliver(second).unwrap();

        assert_eq!(mailbox.take_next("a2").unwrap().message_id, "m1");
        assert_eq!(mailbox.take_next("a2").unwrap().message_id, "m2");
        assert!(mailbox.take_next("a2").is_none());
    }

    #[test]
    fn a_full_mailbox_really_rejects_further_delivery() {
        let mailbox = AgentMailbox::new(1);
        mailbox.deliver(sample_message("a2")).unwrap();
        assert_eq!(mailbox.deliver(sample_message("a2")), Err(CommunicationError::MailboxFull));
    }
}
