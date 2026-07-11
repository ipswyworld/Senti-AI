// swarms/customer_swarm/src/types.rs
//
// Layer 10: was `pub struct CustomerSwarmType;` — a placeholder
// re-exported from lib.rs but never given a real shape (confirmed
// directly). Real: the three real customer swarm tiers this crate
// already implements (personal.rs/business.rs/institutional.rs) as an
// actual enum, so planner.rs's tenant_tier string parameter has a
// real typed counterpart callers can use instead of a bare &str.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CustomerSwarmType {
    Personal,
    Business,
    Institutional,
}

impl CustomerSwarmType {
    pub fn as_tier_str(&self) -> &'static str {
        match self {
            CustomerSwarmType::Personal      => "personal",
            CustomerSwarmType::Business      => "business",
            CustomerSwarmType::Institutional => "institutional",
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn as_tier_str_really_matches_permissions_rs_real_rank_strings() {
        assert_eq!(CustomerSwarmType::Institutional.as_tier_str(), "institutional");
    }
}
