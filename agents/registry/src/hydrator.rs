// agents/registry/src/hydrator.rs
// Bridges static AgentDefinition (TOML) to the live BaseAgent trait objects
// defined in agents/base. This is the single point where "config becomes agent."

use crate::definition::{AgentDefinition, AgentTemplateKind};
use senti_agent_base::{
    BaseAgent, AgentConfig,
    templates::{
        CustomerAgentTemplate, TeamAgentTemplate, PlatformAgentTemplate,
        SpecialistAgentTemplate, CoordinatorAgentTemplate, SupervisorAgentTemplate,
        PlannerAgentTemplate, ReviewerAgentTemplate,
    },
};
use anyhow::{Result, bail};

pub struct AgentHydrator;

impl AgentHydrator {
    /// Converts a static definition into a boxed live agent, ready for the
    /// runtime to call `.initialize()` on. Called by Swarm Builder whenever
    /// a swarm needs to instantiate one of its member agents.
    pub fn hydrate(def: &AgentDefinition) -> Result<Box<dyn BaseAgent>> {
        let config = AgentConfig {
            id:               def.id,
            key:              def.key.clone(),
            display_name:     def.display_name.clone(),
            department:       def.department.clone(),
            capabilities:     def.capabilities.clone(),
            tools:            def.tools.iter().map(|t| t.tool_key.clone()).collect(),
            workers:          def.workers.iter().map(|w| w.worker_key.clone()).collect(),
            memory_namespace: def.memory.namespace.clone(),
            permission_scopes:def.permissions.scopes.clone(),
            system_prompt_ref:def.system_prompt_ref.clone(),
            supervisor:       def.supervisor.clone(),
        };

        let agent: Box<dyn BaseAgent> = match def.template {
            AgentTemplateKind::Customer    => Box::new(CustomerAgentTemplate::new(config)),
            AgentTemplateKind::Team        => Box::new(TeamAgentTemplate::new(config)),
            AgentTemplateKind::Platform    => Box::new(PlatformAgentTemplate::new(config)),
            AgentTemplateKind::Specialist  => Box::new(SpecialistAgentTemplate::new(config)),
            AgentTemplateKind::Coordinator => Box::new(CoordinatorAgentTemplate::new(config)),
            AgentTemplateKind::Supervisor  => Box::new(SupervisorAgentTemplate::new(config)),
            AgentTemplateKind::Planner     => Box::new(PlannerAgentTemplate::new(config)),
            AgentTemplateKind::Reviewer    => Box::new(ReviewerAgentTemplate::new(config)),
        };

        if !def.is_active {
            bail!("Agent definition {} is marked inactive", def.key);
        }

        Ok(agent)
    }
}
