// swarms/communication/src/serialization.rs
//
// Layer 10: was `pub struct MessageSerializer;` with no methods
// (confirmed directly). Real: genuine serde_json (de)serialization of
// AgentMessage — this crate already depends on serde_json for real
// (message.rs's payload field), this is just the missing wire-format
// boundary for actually sending an AgentMessage somewhere bytes are
// needed (a queue, a socket, a log line).

use crate::message::AgentMessage;
use crate::errors::CommunicationError;

pub struct MessageSerializer;

impl MessageSerializer {
    pub fn to_bytes(message: &AgentMessage) -> Result<Vec<u8>, CommunicationError> {
        serde_json::to_vec(message).map_err(|_| CommunicationError::SerializationError)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<AgentMessage, CommunicationError> {
        serde_json::from_slice(bytes).map_err(|_| CommunicationError::SerializationError)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;
    use crate::types::{MessageType, Priority};

    #[test]
    fn a_real_message_round_trips_through_real_serialization() {
        let original = AgentMessage {
            message_id: "m1".into(), mission_id: "mission-1".into(), swarm_id: "swarm-1".into(),
            sender: "a1".into(), receiver: "a2".into(), message_type: MessageType::Command,
            priority: Priority::High, payload: json!({"amount": 500}), timestamp: "2026-01-01T00:00:00Z".into(),
        };
        let bytes = MessageSerializer::to_bytes(&original).unwrap();
        let recovered = MessageSerializer::from_bytes(&bytes).unwrap();
        assert_eq!(recovered.message_id, original.message_id);
        assert_eq!(recovered.payload, original.payload);
    }

    #[test]
    fn malformed_bytes_really_fail_to_deserialize_not_panic() {
        assert!(MessageSerializer::from_bytes(b"not real json").is_err());
    }
}
