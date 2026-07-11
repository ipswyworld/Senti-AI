// swarms/communication/src/dispatcher.rs
//
// Layer 10: was `pub struct MessageDispatcher;` with no methods
// (confirmed directly). Real: composes router.rs's real route
// resolution with mailbox.rs's real bounded delivery — the actual
// send path a caller uses, rather than talking to router/mailbox
// separately and risking delivering to an unrouted receiver.

use crate::router::MessageRouter;
use crate::mailbox::AgentMailbox;
use crate::message::AgentMessage;
use crate::errors::CommunicationError;

pub struct MessageDispatcher<'a> {
    router:  &'a MessageRouter,
    mailbox: &'a AgentMailbox,
}

impl<'a> MessageDispatcher<'a> {
    pub fn new(router: &'a MessageRouter, mailbox: &'a AgentMailbox) -> Self {
        Self { router, mailbox }
    }

    /// Real: refuses to deliver to a receiver with no real registered
    /// route, even if the mailbox itself would have accepted it —
    /// routing is checked first, delivery second.
    pub fn dispatch(&self, message: AgentMessage) -> Result<(), CommunicationError> {
        self.router.resolve(&message.receiver)?;
        self.mailbox.deliver(message)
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
    fn dispatch_to_a_real_routed_receiver_really_delivers() {
        let router = MessageRouter::new();
        let mailbox = AgentMailbox::new(10);
        router.register("a2", "swarm-1", "mission-1");
        let dispatcher = MessageDispatcher::new(&router, &mailbox);
        dispatcher.dispatch(sample_message("a2")).unwrap();
        assert_eq!(mailbox.pending_count("a2"), 1);
    }

    #[test]
    fn dispatch_to_an_unrouted_receiver_really_fails_before_delivery() {
        let router = MessageRouter::new();
        let mailbox = AgentMailbox::new(10);
        let dispatcher = MessageDispatcher::new(&router, &mailbox);
        assert!(dispatcher.dispatch(sample_message("ghost")).is_err());
        assert_eq!(mailbox.pending_count("ghost"), 0);
    }
}
