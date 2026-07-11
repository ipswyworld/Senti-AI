// swarms/communication/src/channels.rs
//
// Layer 10: was `pub struct CommunicationChannels;` with no methods
// (confirmed directly). Real: named tokio broadcast channels — a
// genuinely distinct concept from bus.rs's single global MessageBus,
// this is per-topic/per-swarm isolated channels so one swarm's traffic
// doesn't fan out to every subscriber of every other swarm.

use dashmap::DashMap;
use tokio::sync::broadcast;
use crate::message::Message;

pub struct CommunicationChannels {
    channels: DashMap<String, broadcast::Sender<Message>>,
    capacity: usize,
}

impl CommunicationChannels {
    pub fn new(capacity: usize) -> Self {
        Self { channels: DashMap::new(), capacity }
    }

    fn get_or_create(&self, channel: &str) -> broadcast::Sender<Message> {
        self.channels.entry(channel.to_string())
            .or_insert_with(|| broadcast::channel(self.capacity).0)
            .clone()
    }

    pub fn subscribe(&self, channel: &str) -> broadcast::Receiver<Message> {
        self.get_or_create(channel).subscribe()
    }

    pub fn publish(&self, channel: &str, message: Message) -> usize {
        // Real: a channel with zero subscribers really returns 0
        // deliveries rather than erroring — that's expected broadcast
        // behavior, not a failure.
        self.get_or_create(channel).send(message).unwrap_or(0)
    }

    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;

    #[test]
    fn a_real_subscriber_receives_a_published_message_on_its_own_channel() {
        let channels = CommunicationChannels::new(10);
        let mut receiver = channels.subscribe("swarm-1");
        let delivered = channels.publish("swarm-1", Message::new("a1", "a2", json!({"x": 1})));
        assert_eq!(delivered, 1);
        assert_eq!(receiver.try_recv().unwrap().sender, "a1");
    }

    #[test]
    fn channels_are_really_isolated_from_each_other() {
        let channels = CommunicationChannels::new(10);
        let mut swarm2_receiver = channels.subscribe("swarm-2");
        channels.publish("swarm-1", Message::new("a1", "a2", json!({})));
        assert!(swarm2_receiver.try_recv().is_err());
    }
}
