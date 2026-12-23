// agents/base/src/templates/mod.rs
//
// W17: one template. Customer, Team, Platform, Coordinator, Supervisor, Planner and Reviewer were copies of
// Specialist (same execute path through execution.rs's run_agent_turn, different comments) and no agent used them;
// agents/registry's hydrator maps every AgentTemplateKind to SpecialistAgentTemplate.

pub mod specialist_agent;

pub use specialist_agent::SpecialistAgentTemplate;
