/// Agent execution orchestration.
/// Agents are autonomous sequences of tool calls.
/// Rust plans and validates. Python executes.

use crate::tools::registry::TOOL_REGISTRY;
use crate::tools::schema::{ToolInput, ToolOutput, ToolCaller};
use crate::error::CoreError;
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentPlan {
    pub agent_id:   String,
    pub agent_name: String,
    pub steps:      Vec<AgentStep>,
    pub total_steps:usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentStep {
    pub step_num:  u32,
    pub tool_name: String,
    pub inputs:    serde_json::Value,
    pub depends_on:Vec<u32>,
    pub optional:  bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentProgress {
    pub agent_id:     String,
    pub current_step: u32,
    pub total_steps:  u32,
    pub status:       AgentStatus,
    pub outputs:      Vec<ToolOutput>,
    pub final_output: Option<serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum AgentStatus {
    Planning,
    Running,
    Paused,    // Awaiting approval
    Complete,
    Failed { step: u32, reason: String },
}

impl AgentPlan {
    pub fn from_tool(
        agent_tool: &str,
        user_inputs: serde_json::Value,
    ) -> Result<Self, CoreError> {
        let def = TOOL_REGISTRY.get(agent_tool)
            .ok_or_else(|| CoreError::CapabilityNotFound(agent_tool.to_string()))?;

        let steps_tools = match &def.executor {
            crate::tools::registry::ExecutorKind::Agent { steps } => steps.clone(),
            _ => return Err(CoreError::Internal(format!("{} is not an agent", agent_tool))),
        };

        let steps: Vec<AgentStep> = steps_tools
            .iter()
            .enumerate()
            .map(|(i, tool_name)| AgentStep {
                step_num:  (i + 1) as u32,
                tool_name: tool_name.clone(),
                inputs:    user_inputs.clone(),
                depends_on:if i > 0 { vec![i as u32] } else { Vec::new() },
                optional:  false,
            })
            .collect();

        Ok(AgentPlan {
            agent_id:    Uuid::new_v4().to_string(),
            agent_name:  def.schema.description.clone(),
            total_steps: steps.len(),
            steps,
        })
    }

    pub fn next_executable(&self, completed: &[u32]) -> Option<&AgentStep> {
        self.steps.iter().find(|s| {
            !completed.contains(&s.step_num) &&
            s.depends_on.iter().all(|dep| completed.contains(dep))
        })
    }
}
