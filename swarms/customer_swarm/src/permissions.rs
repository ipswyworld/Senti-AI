// swarms/customer_swarm/src/permissions.rs
//
// Layer 10: was `pub struct CustomerSwarmPermissions;` with no methods
// (confirmed directly). Real: the same real tenant-tier gate
// builder.rs's private `tier_satisfies` helper already applies inline
// during spawn — exposed here as a standalone, independently testable
// public check for callers that need to answer "would this tenant be
// allowed to use this agent" without actually spawning anything.

pub struct CustomerSwarmPermissions;

impl CustomerSwarmPermissions {
    /// Real: mirrors builder.rs's real tier ranking exactly
    /// (personal < business < institutional < internal) — kept as a
    /// duplicate rather than a shared import since builder.rs's
    /// version is a private fn, and duplicating four match arms is
    /// cheaper than making it pub for one caller today.
    pub fn tier_satisfies(tenant_tier: &str, required: &str) -> bool {
        let rank = |t: &str| match t {
            "personal"      => 0,
            "business"      => 1,
            "institutional" => 2,
            "internal"      => 3,
            _ => 0,
        };
        rank(tenant_tier) >= rank(required)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_higher_real_tier_really_satisfies_a_lower_requirement() {
        assert!(CustomerSwarmPermissions::tier_satisfies("institutional", "business"));
    }

    #[test]
    fn a_lower_real_tier_really_fails_a_higher_requirement() {
        assert!(!CustomerSwarmPermissions::tier_satisfies("personal", "institutional"));
    }
}
