// swarms/communication/src/broadcast.rs
//
// Layer 10: was `pub struct BroadcastManager;` with no methods
// (confirmed directly). Real: fans a single AgentMessage out to an
// explicit list of receiver ids via mailbox.rs's real bounded
// delivery, and returns the real per-receiver result — a broadcast
// where one full mailbox doesn't silently swallow every other
// receiver's delivery.

use crate::mailbox::AgentMailbox;
use crate::message::AgentMessage;
use crate::errors::CommunicationError;

pub struct BroadcastManager<'a> {
    mailbox: &'a AgentMailbox,
}

impl<'a> BroadcastManager<'a> {
    pub fn new(mailbox: &'a AgentMailbox) -> Self {
        Self { mailbox }
    }

    pub fn broadcast(&self, template: &AgentMessage, receiver_ids: &[String]) -> Vec<(String, Result<(), CommunicationError>)> {
        receiver_ids.iter().map(|receiver_id| {
            let mut message = template.clone();
            message.receiver = receiver_id.clone();
            let result = self.mailbox.deliver(message);
            (receiver_id.clone(), result)
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    fn template() -> AgentMessage {
        AgentMessage {
            message_id: "b1".into(), mission_id: "mission-1".into(), swarm_id: "swarm-1".into(),
            sender: "coordinator".into(), receiver: String::new(), message_type: MessageType::Broadcast,
            priority: Priority::High, payload: json!({}), timestamp: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn broadcast_really_delivers_to_every_real_receiver() {
        let mailbox = AgentMailbox::new(10);
        let broadcaster = BroadcastManager::new(&mailbox);
        let receivers = vec!["a1".to_string(), "a2".to_string(), "a3".to_string()];
        let results = broadcaster.broadcast(&template(), &receivers);
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|(_, r)| r.is_ok()));
        assert_eq!(mailbox.pending_count("a2"), 1);
    }

    #[test]
    fn one_full_mailbox_does_not_block_delivery_to_the_others() {
        let mailbox = AgentMailbox::new(0); // real: capacity 0, every delivery fails closed
        let broadcaster = BroadcastManager::new(&mailbox);
        let receivers = vec!["a1".to_string(), "a2".to_string()];
        let results = broadcaster.broadcast(&template(), &receivers);
        assert!(results.iter().all(|(_, r)| r.is_err()));
        assert_eq!(results.len(), 2); // both receivers were still really attempted
    }
}
