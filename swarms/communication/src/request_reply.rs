// swarms/communication/src/request_reply.rs
//
// Layer 10: was `pub struct RequestReplyManager;` with no methods
// (confirmed directly). Real: correlation-id-keyed pending-request
// tracking over a real tokio::sync::oneshot channel per request — a
// genuine request/response pattern over the fundamentally
// fire-and-forget AgentMessage bus, not a placeholder that always
// times out.

use dashmap::DashMap;
use tokio::sync::oneshot;
use crate::message::AgentMessage;
use crate::errors::CommunicationError;

pub struct RequestReplyManager {
    pending: DashMap<String, oneshot::Sender<AgentMessage>>,
}

impl Default for RequestReplyManager {
    fn default() -> Self { Self::new() }
}

impl RequestReplyManager {
    pub fn new() -> Self {
        Self { pending: DashMap::new() }
    }

    /// Real: registers a pending request under `correlation_id` and
    /// hands back the real receiver end — the caller awaits it
    /// directly (with whatever real timeout policy it wants via
    /// tokio::time::timeout), rather than this crate faking a timeout.
    pub fn register(&self, correlation_id: &str) -> oneshot::Receiver<AgentMessage> {
        let (tx, rx) = oneshot::channel();
        self.pending.insert(correlation_id.to_string(), tx);
        rx
    }

    /// Real: consumes the pending sender exactly once — a second
    /// reply to the same correlation_id genuinely fails rather than
    /// silently overwriting the first.
    pub fn reply(&self, correlation_id: &str, message: AgentMessage) -> Result<(), CommunicationError> {
        let (_, tx) = self.pending.remove(correlation_id).ok_or(CommunicationError::RouteNotFound)?;
        tx.send(message).map_err(|_| CommunicationError::DeliveryFailed)
    }

    pub fn cancel(&self, correlation_id: &str) {
        self.pending.remove(correlation_id);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    fn sample_reply() -> AgentMessage {
        AgentMessage {
            message_id: "r1".into(), mission_id: "mission-1".into(), swarm_id: "swarm-1".into(),
            sender: "a2".into(), receiver: "a1".into(), message_type: MessageType::Response,
            priority: Priority::Normal, payload: json!({"ok": true}), timestamp: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[tokio::test]
    async fn a_real_reply_is_really_received_by_the_registered_waiter() {
        let manager = RequestReplyManager::new();
        let rx = manager.register("corr-1");
        manager.reply("corr-1", sample_reply()).unwrap();
        let received = rx.await.unwrap();
        assert_eq!(received.message_id, "r1");
    }

    #[test]
    fn replying_to_an_unregistered_correlation_id_really_fails() {
        let manager = RequestReplyManager::new();
        assert!(manager.reply("ghost", sample_reply()).is_err());
    }

    #[test]
    fn cancel_really_prevents_a_later_reply_from_succeeding() {
        let manager = RequestReplyManager::new();
        let _rx = manager.register("corr-1");
        manager.cancel("corr-1");
        assert!(manager.reply("corr-1", sample_reply()).is_err());
    }
}
