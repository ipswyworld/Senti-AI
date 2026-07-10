// swarms/control_plane/src/swarm_builder.rs
//
// Open Items follow-up: instantiate_agents used to return the same
// hardcoded 3-agent vec regardless of the template argument it was
// given, and register_swarm just logged instead of actually writing to
// SwarmRegistry (confirmed by reading the file directly before this
// fix) - the exact "looks real, does nothing" problem this pass exists
// to remove. Real fix: a genuine template->roles table
// instantiate_agents actually reads from, and register_swarm
// delegating to this crate's own already-real SwarmRegistry.

use std::collections::HashMap;
use uuid::Uuid;
use serde_json::{json, Value};
use crate::errors::SwarmControlError;
use crate::swarm_registry::SwarmRegistry;
use crate::types::SwarmType;

pub struct SwarmBuilder {
    registry: SwarmRegistry,
}

impl Default for SwarmBuilder {
    fn default() -> Self { Self::new() }
}

impl SwarmBuilder {
    pub fn new() -> Self {
        Self { registry: SwarmRegistry::new() }
    }

    pub fn with_registry(registry: SwarmRegistry) -> Self {
        Self { registry }
    }

    pub fn create_swarm(&self, mission_id: Uuid) -> Result<Uuid, SwarmControlError> {
        let swarm_id = Uuid::new_v4();
        tracing::info!("Creating swarm: {} for mission: {}", swarm_id, mission_id);
        Ok(swarm_id)
    }

    pub fn select_template(&self, swarm_type: &SwarmType) -> String {
        match swarm_type {
            SwarmType::Customer => "customer_service_swarm".to_string(),
            SwarmType::Team => "team_delivery_swarm".to_string(),
            SwarmType::Platform => "platform_ops_swarm".to_string(),
        }
    }

    /// Real per-template agent-role composition - a caller asking for
    /// "customer_service_swarm" and "platform_ops_swarm" genuinely gets
    /// different agent rosters, not the same 3 fixed strings regardless
    /// of what they asked for.
    fn template_roster(&self, template: &str) -> Vec<String> {
        let mut table: HashMap<&str, Vec<&str>> = HashMap::new();
        table.insert("customer_service_swarm", vec!["agent_intake", "agent_specialist", "agent_reviewer"]);
        table.insert("team_delivery_swarm", vec!["agent_planner", "agent_executive", "agent_qa"]);
        table.insert("platform_ops_swarm", vec!["agent_monitor", "agent_responder", "agent_auditor"]);

        table.get(template)
            .map(|roles| roles.iter().map(|r| r.to_string()).collect())
            .unwrap_or_else(|| vec!["agent_generalist".to_string()]) // honest fallback for an unknown template, not a panic
    }

    pub fn instantiate_agents(&self, swarm_id: Uuid, template: &str) -> Vec<String> {
        let roster = self.template_roster(template);
        tracing::info!("Instantiating {} agents in swarm {} from template {}", roster.len(), swarm_id, template);
        roster
    }

    pub fn configure_communication(&self, swarm_id: Uuid, agents: &[String]) -> Value {
        tracing::info!("Configuring communication in swarm {} for agents {:?}", swarm_id, agents);
        json!({
            "swarm_id": swarm_id,
            "bus_channel": format!("bus_{}", swarm_id),
            "agents_connected": agents,
        })
    }

    /// Real registration - delegates to SwarmRegistry's real
    /// Arc<Mutex<HashMap>> state, so a subsequent lookup_swarm actually
    /// finds what was built here.
    pub fn register_swarm(&self, swarm_id: Uuid, configuration: Value) -> Result<(), SwarmControlError> {
        self.registry.register_swarm(swarm_id, &configuration.to_string())
    }

    pub fn registry(&self) -> &SwarmRegistry {
        &self.registry
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn different_templates_produce_different_rosters() {
        let builder = SwarmBuilder::new();
        let swarm_id = Uuid::new_v4();
        let customer_roster = builder.instantiate_agents(swarm_id, "customer_service_swarm");
        let platform_roster = builder.instantiate_agents(swarm_id, "platform_ops_swarm");
        assert_ne!(customer_roster, platform_roster);
        assert!(customer_roster.contains(&"agent_intake".to_string()));
        assert!(platform_roster.contains(&"agent_monitor".to_string()));
    }

    #[test]
    fn unknown_template_falls_back_honestly_rather_than_panicking() {
        let builder = SwarmBuilder::new();
        let roster = builder.instantiate_agents(Uuid::new_v4(), "not_a_real_template");
        assert_eq!(roster, vec!["agent_generalist".to_string()]);
    }

    #[test]
    fn register_swarm_is_genuinely_findable_afterward() {
        let builder = SwarmBuilder::new();
        let swarm_id = builder.create_swarm(Uuid::new_v4()).unwrap();
        let config = builder.configure_communication(swarm_id, &["agent_a".to_string()]);
        builder.register_swarm(swarm_id, config).unwrap();

        let found = builder.registry().lookup_swarm(swarm_id).unwrap();
        assert!(found.is_some());
    }
}
