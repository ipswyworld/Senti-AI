// swarms/team_swarm/src/governance.rs
//
// Layer 10: was `pub struct SwarmGovernance;` with no methods
// (confirmed directly). Real: a real privileged-department gate —
// operations targeting executive/security/legal department agents
// require an explicit real approval flag, other departments don't;
// mirrors agents/lifecycle::governance's
// approval-gated pattern from this pass at the team-swarm layer.

use crate::errors::SwarmError;

const PRIVILEGED_DEPARTMENTS: [&str; 3] = ["executive", "security", "legal"];

pub struct SwarmGovernance;

impl SwarmGovernance {
    pub fn is_privileged(department: &str) -> bool {
        PRIVILEGED_DEPARTMENTS.contains(&department)
    }

    pub fn check(department: &str, approved: bool) -> Result<(), SwarmError> {
        if Self::is_privileged(department) && !approved {
            return Err(SwarmError::AssignmentFailed);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_non_privileged_department_needs_no_approval() {
        assert!(SwarmGovernance::check("engineering", false).is_ok());
    }

    #[test]
    fn a_real_privileged_department_is_really_blocked_without_approval() {
        assert!(SwarmGovernance::check("security", false).is_err());
        assert!(SwarmGovernance::check("security", true).is_ok());
    }
}
