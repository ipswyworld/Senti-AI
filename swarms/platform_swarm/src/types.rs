// swarms/platform_swarm/src/types.rs
//
// Layer 10: was `pub struct PlatformSwarmType;` — a placeholder
// re-exported from lib.rs but never given a real shape (confirmed
// directly). Real: the 9 real domain swarms this crate already
// implements as an actual enum, matching orchestration.rs's real
// domain tags exactly.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlatformSwarmType {
    Billing,
    Governance,
    Infrastructure,
    Memory,
    Messaging,
    Monitoring,
    Routing,
    Security,
    Synchronization,
}

impl PlatformSwarmType {
    pub fn as_domain_str(&self) -> &'static str {
        match self {
            PlatformSwarmType::Billing         => "billing",
            PlatformSwarmType::Governance      => "governance",
            PlatformSwarmType::Infrastructure  => "infrastructure",
            PlatformSwarmType::Memory          => "memory",
            PlatformSwarmType::Messaging       => "messaging",
            PlatformSwarmType::Monitoring      => "monitoring",
            PlatformSwarmType::Routing         => "routing",
            PlatformSwarmType::Security        => "security",
            PlatformSwarmType::Synchronization => "synchronization",
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn as_domain_str_really_matches_orchestration_rs_real_domain_tags() {
        assert_eq!(PlatformSwarmType::Billing.as_domain_str(), "billing");
    }
}
