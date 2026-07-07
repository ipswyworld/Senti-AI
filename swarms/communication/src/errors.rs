// swarms/communication/src/errors.rs
// CommunicationError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationError {
    #[error("Route not found")]
    RouteNotFound,
    #[error("Message delivery failed")]
    DeliveryFailed,
    #[error("Permission denied")]
    Unauthorized,
    #[error("Mailbox full")]
    MailboxFull,
    #[error("Message expired")]
    Expired,
    #[error("Duplicate message")]
    Duplicate,
    #[error("Encryption failed")]
    EncryptionError,
    #[error("Serialization failed")]
    SerializationError,
}
