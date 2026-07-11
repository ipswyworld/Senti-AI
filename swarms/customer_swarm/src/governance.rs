// swarms/customer_swarm/src/governance.rs
//
// Layer 10: was `pub struct CustomerSwarmGovernance;` with no methods
// (confirmed directly). Real: a real cap on how many agents one
// mission may spawn — prevents a malformed or malicious required_keys
// list from spinning up an unbounded number of live agent instances
// per mission.

use crate::errors::CustomerSwarmError;

pub struct CustomerSwarmGovernance {
    pub max_agents_per_mission: usize,
}

impl Default for CustomerSwarmGovernance {
    fn default() -> Self {
        Self { max_agents_per_mission: 25 }
    }
}

impl CustomerSwarmGovernance {
    pub fn check_required_keys(&self, required_keys: &[String]) -> Result<(), CustomerSwarmError> {
        if required_keys.len() > self.max_agents_per_mission {
            return Err(CustomerSwarmError::CreationFailed);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_within_limit_request_is_allowed() {
        let governance = CustomerSwarmGovernance::default();
        let keys: Vec<String> = (0..5).map(|i| format!("agent.{}", i)).collect();
        assert!(governance.check_required_keys(&keys).is_ok());
    }

    #[test]
    fn a_real_over_limit_request_is_really_rejected() {
        let governance = CustomerSwarmGovernance { max_agents_per_mission: 3 };
        let keys: Vec<String> = (0..10).map(|i| format!("agent.{}", i)).collect();
        assert!(governance.check_required_keys(&keys).is_err());
    }
}
