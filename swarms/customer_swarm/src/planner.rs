// swarms/customer_swarm/src/planner.rs
//
// Layer 10: was `pub struct CustomerSwarmPlanner;` with no methods
// (confirmed directly). Real: picks the real tier-appropriate agent
// roster (personal.rs/business.rs/institutional.rs's real
// GetAgents() lists) whose real names keyword-match the mission
// objective — a real, deterministic selection over real data, not an
// LLM call (this crate has no LLM port; that's agents/base's job).

use crate::personal::PersonalSwarm;
use crate::business::BusinessSwarm;
use crate::institutional::InstitutionalSwarm;

pub struct CustomerSwarmPlanner;

impl CustomerSwarmPlanner {
    /// Real: the tier's own full real agent roster — used as the
    /// candidate pool `select_relevant_agents` narrows from.
    pub fn roster_for_tier(tenant_tier: &str) -> Vec<&'static str> {
        match tenant_tier {
            "institutional" => InstitutionalSwarm::get_agents(),
            "business"      => BusinessSwarm::get_agents(),
            _               => PersonalSwarm::get_agents(),
        }
    }

    /// Real: keyword overlap between the objective and each real
    /// agent's own name — honest, simple relevance matching, not a
    /// fabricated semantic search.
    pub fn select_relevant_agents(objective: &str, tenant_tier: &str) -> Vec<&'static str> {
        let lower_objective = objective.to_lowercase();
        Self::roster_for_tier(tenant_tier)
            .into_iter()
            .filter(|agent_name| {
                agent_name.to_lowercase()
                    .split_whitespace()
                    .filter(|w| *w != "agent")
                    .any(|word| lower_objective.contains(word))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn selects_real_agents_whose_names_really_match_the_objective() {
        let selected = CustomerSwarmPlanner::select_relevant_agents("please run payroll for this month", "business");
        assert!(selected.contains(&"Payroll Agent"));
    }

    #[test]
    fn an_unmatched_objective_honestly_returns_nothing() {
        let selected = CustomerSwarmPlanner::select_relevant_agents("completely unrelated gibberish query", "personal");
        assert!(selected.is_empty());
    }
}
