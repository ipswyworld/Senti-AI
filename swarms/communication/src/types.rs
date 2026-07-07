// swarms/communication/src/types.rs
// MessageType and Priority enums definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageType {
    Command,
    Event,
    Request,
    Response,
    Broadcast,
    Notification,
    Status,
    Heartbeat,
    Checkpoint,
    Synchronization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Critical,
    High,
    Normal,
    Low,
    Background,
}
