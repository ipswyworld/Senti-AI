// swarms/communication/src/events.rs
// CommunicationEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommunicationEvent {
    MessageCreated { message_id: String },
    MessageQueued { message_id: String },
    MessageDispatched { message_id: String },
    MessageDelivered { message_id: String },
    MessageAcknowledged { message_id: String },
    MessageRetried { message_id: String },
    MessageExpired { message_id: String },
    MessageRejected { message_id: String, reason: String },
    MessageFailed { message_id: String, error_msg: String },
    BroadcastStarted,
    BroadcastCompleted,
    StreamStarted,
    StreamCompleted,
}
