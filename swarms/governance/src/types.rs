// swarms/governance/src/types.rs
//
// Layer 10: was `pub struct PolicyType;` — a placeholder re-exported
// from lib.rs but never given a real shape (confirmed directly). Real:
// classifies what kind of policy a Policy record actually is, so
// enforcement.rs's caller can filter which policies apply to a given
// check (e.g. only evaluate AccessControl policies for an
// authorization decision).

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyType {
    AccessControl,
    Budget,
    RateLimit,
    Compliance,
    Isolation,
    DataRetention,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn policy_types_are_really_distinct_values() {
        assert_ne!(PolicyType::AccessControl, PolicyType::Budget);
    }
}
