// swarms/platform_swarm/src/events.rs
// PlatformSwarmEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlatformSwarmEvent {
    PlatformStarted,
    PlatformRecovered,
    RuntimeScaled,
    ClusterScaled,
    MemoryUpdated,
    CacheInvalidated,
    RoutingChanged,
    SynchronizationStarted,
    SynchronizationCompleted,
    SecurityAlert,
    BillingUpdated,
    HealthRecovered,
}
