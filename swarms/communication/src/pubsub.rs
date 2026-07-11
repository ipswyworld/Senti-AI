// swarms/communication/src/pubsub.rs
//
// Layer 10: was `pub struct PubSubManager;` with no methods (confirmed
// directly). Real: a topic subscription registry — publish() returns
// the real, current list of subscriber ids for that topic so the
// caller (typically composed with dispatcher.rs/mailbox.rs) can
// actually fan the message out, rather than a channels.rs-style
// broadcast that only reaches receivers subscribed at send time.

use dashmap::DashMap;
use std::collections::HashSet;

pub struct PubSubManager {
    topics: DashMap<String, HashSet<String>>,
}

impl Default for PubSubManager {
    fn default() -> Self { Self::new() }
}

impl PubSubManager {
    pub fn new() -> Self {
        Self { topics: DashMap::new() }
    }

    pub fn subscribe(&self, topic: &str, subscriber_id: &str) {
        self.topics.entry(topic.to_string()).or_default().insert(subscriber_id.to_string());
    }

    pub fn unsubscribe(&self, topic: &str, subscriber_id: &str) {
        if let Some(mut subs) = self.topics.get_mut(topic) {
            subs.remove(subscriber_id);
        }
    }

    /// Real: the current, real subscriber list for the topic — an
    /// empty Vec (not an error) for a topic nobody has subscribed to
    /// yet, which is genuinely different from router.rs's fail-closed
    /// RouteNotFound (pub/sub is opt-in, routing is required).
    pub fn subscribers(&self, topic: &str) -> Vec<String> {
        self.topics.get(topic).map(|s| s.iter().cloned().collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn subscribe_then_subscribers_returns_the_real_list() {
        let pubsub = PubSubManager::new();
        pubsub.subscribe("alerts", "a1");
        pubsub.subscribe("alerts", "a2");
        let mut subs = pubsub.subscribers("alerts");
        subs.sort();
        assert_eq!(subs, vec!["a1".to_string(), "a2".to_string()]);
    }

    #[test]
    fn unsubscribe_really_removes_the_subscriber() {
        let pubsub = PubSubManager::new();
        pubsub.subscribe("alerts", "a1");
        pubsub.unsubscribe("alerts", "a1");
        assert!(pubsub.subscribers("alerts").is_empty());
    }
}
