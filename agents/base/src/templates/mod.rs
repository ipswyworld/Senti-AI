// agents/base/src/templates/mod.rs
// Agent Templates Modules

pub mod customer_agent;
pub mod team_agent;
pub mod platform_agent;
pub mod specialist_agent;
pub mod coordinator_agent;
pub mod supervisor_agent;
pub mod planner_agent;
pub mod reviewer_agent;

// Re-exports
pub use customer_agent::CustomerAgentTemplate;
pub use team_agent::TeamAgentTemplate;
pub use platform_agent::PlatformAgentTemplate;
pub use specialist_agent::SpecialistAgentTemplate;
pub use coordinator_agent::CoordinatorAgentTemplate;
pub use supervisor_agent::SupervisorAgentTemplate;
pub use planner_agent::PlannerAgentTemplate;
pub use reviewer_agent::ReviewerAgentTemplate;
