use crate::error::CoreError;
use super::agents::{AgentPlan, AgentProgress, AgentStatus};
use super::executor::ToolExecutor;
use super::schema::{ToolInput, ToolCaller};
use std::collections::HashMap;
use serde_json::Value;

pub struct ToolSequencer;

impl ToolSequencer {
    pub async fn execute_agent(
        agent_tool: &str,
        user_inputs: Value,
    ) -> Result<AgentProgress, CoreError> {
        let plan = AgentPlan::from_tool(agent_tool, user_inputs)?;
        
        let mut progress = AgentProgress {
            agent_id: plan.agent_id.clone(),
            current_step: 0,
            total_steps: plan.total_steps as u32,
            status: AgentStatus::Running,
            outputs: Vec::new(),
            final_output: None,
        };

        let mut completed_steps = Vec::new();
        let mut accumulated_context = match plan.steps.first() {
            Some(s) => s.inputs.as_object().cloned().unwrap_or_default(),
            None => serde_json::Map::new(),
        };

        while let Some(step) = plan.next_executable(&completed_steps) {
            progress.current_step = step.step_num;
            
            // Merge context from previous steps into current step inputs
            let mut step_params = accumulated_context.clone();
            if let Some(step_obj) = step.inputs.as_object() {
                for (k, v) in step_obj {
                    step_params.insert(k.clone(), v.clone());
                }
            }

            // Convert serde_json::Map to HashMap<String, Value>
            let mut params_map = HashMap::new();
            for (k, v) in step_params {
                params_map.insert(k, v);
            }

            let tool_input = ToolInput {
                tool_name: step.tool_name.clone(),
                params: params_map,
                caller: ToolCaller::Agent {
                    agent_id: plan.agent_id.clone(),
                    step: step.step_num,
                },
            };

            // Execute step. Agent chains (registered via `register_agents` in
            // core::tools::registry) are currently all pure-compute FEE/generator
            // tools, so no step here needs database access yet — if a future
            // agent chain step needs one (e.g. a compliance step), this will need
            // an actual pool threaded through `execute_agent`'s own signature.
            match ToolExecutor::execute(tool_input, None).await {
                Ok(output) => {
                    if output.success {
                        // Merge outputs into accumulated context
                        if let Some(obj) = output.data.as_object() {
                            for (k, v) in obj {
                                accumulated_context.insert(k.clone(), v.clone());
                            }
                        }
                        if let Some(file) = &output.created_file {
                            // Best-effort: this is a convenience field for chaining agent
                            // steps, not load-bearing for correctness — if it somehow can't
                            // serialize, skip storing it rather than aborting the whole
                            // multi-step agent run over one step's file metadata.
                            match serde_json::to_value(file) {
                                Ok(v) => { accumulated_context.insert("last_created_file".to_string(), v); }
                                Err(e) => tracing::warn!("Failed to serialize created_file for agent context: {}", e),
                            }
                        }
                        progress.outputs.push(output);
                        completed_steps.push(step.step_num);
                    } else if !step.optional {
                        progress.status = AgentStatus::Failed {
                            step: step.step_num,
                            reason: output.error.clone().unwrap_or_else(|| "Unknown error".to_string()),
                        };
                        return Ok(progress);
                    }
                }
                Err(e) => {
                    if !step.optional {
                        progress.status = AgentStatus::Failed {
                            step: step.step_num,
                            reason: e.to_string(),
                        };
                        return Ok(progress);
                    }
                }
            }
        }

        progress.status = AgentStatus::Complete;
        progress.final_output = Some(Value::Object(accumulated_context));
        
        Ok(progress)
    }
}
