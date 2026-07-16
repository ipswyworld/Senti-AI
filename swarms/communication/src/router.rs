// swarms/communication/src/router.rs
//
// Layer 10: was `pub struct MessageRouter;` with no methods (confirmed
// directly). Real: a routing table mapping a receiver id to the real
// swarm/mission scope it currently belongs to, resolved before
// dispatcher.rs hands a message to mailbox.rs — real
// CommunicationError::RouteNotFound for an unregistered receiver
// rather than silently dropping the message.

use dashmap::DashMap;
use crate::errors::CommunicationError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub swarm_id:   String,
    pub mission_id: String,
}

pub struct MessageRouter {
    routes: DashMap<String, Route>,
}

impl Default for MessageRouter {
    fn default() -> Self { Self::new() }
}

impl MessageRouter {
    pub fn new() -> Self {
        Self { routes: DashMap::new() }
    }

    pub fn register(&self, receiver_id: &str, swarm_id: &str, mission_id: &str) {
        self.routes.insert(receiver_id.to_string(), Route { swarm_id: swarm_id.to_string(), mission_id: mission_id.to_string() });
    }

    pub fn deregister(&self, receiver_id: &str) {
        self.routes.remove(receiver_id);
    }

    pub fn resolve(&self, receiver_id: &str) -> Result<Route, CommunicationError> {
        self.routes.get(receiver_id).map(|r| r.clone()).ok_or(CommunicationError::RouteNotFound)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_registered_receiver_resolves() {
        let router = MessageRouter::new();
        router.register("a1", "swarm-1", "mission-1");
        let route = router.resolve("a1").unwrap();
        assert_eq!(route.swarm_id, "swarm-1");
    }

    #[test]
    fn an_unregistered_receiver_really_fails_to_resolve() {
        let router = MessageRouter::new();
        assert_eq!(router.resolve("ghost"), Err(CommunicationError::RouteNotFound));
    }

    #[test]
    fn deregister_really_removes_the_route() {
        let router = MessageRouter::new();
        router.register("a1", "swarm-1", "mission-1");
        router.deregister("a1");
        assert!(router.resolve("a1").is_err());
    }
}
