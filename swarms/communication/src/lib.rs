// swarms/communication/src/lib.rs
// Senti Agent Communication Library

pub mod bus;
pub mod message;
pub mod router;
pub mod dispatcher;
pub mod mailbox;
pub mod channels;
pub mod events;
pub mod pubsub;
pub mod request_reply;
pub mod broadcast;
pub mod streaming;
pub mod synchronization;
pub mod ordering;
pub mod retries;
pub mod acknowledgements;
pub mod dead_letter;
pub mod serialization;
pub mod compression;
pub mod encryption;
pub mod metrics;
pub mod telemetry;
pub mod config;
pub mod types;
pub mod errors;

// Re-exports
pub use bus::MessageBus;
pub use message::{AgentMessage, Message};
pub use errors::CommunicationError;
pub use events::CommunicationEvent;
pub use types::{MessageType, Priority};
pub use retries::RetryPolicy;
pub use router::MessageRouter;
pub use dispatcher::MessageDispatcher;
pub use mailbox::AgentMailbox;
pub use channels::CommunicationChannels;
pub use pubsub::PubSubManager;
pub use request_reply::RequestReplyManager;
pub use broadcast::BroadcastManager;
pub use streaming::MessageStreamer;
pub use synchronization::CommunicationSynchronizer;
pub use ordering::OrderGuarantor;
pub use acknowledgements::AcknowledgementManager;
pub use dead_letter::DeadLetterQueue;
pub use serialization::MessageSerializer;
pub use compression::MessageCompressor;
pub use encryption::MessageEncryptor;
pub use metrics::CommunicationMetrics;
pub use telemetry::CommunicationTelemetry;
pub use config::CommunicationConfig;
