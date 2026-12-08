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
        pg: Option<&sqlx::PgPool>,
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

            // P0-3: chain steps run as Agent but do not pass through the approval gate, so a chain may never move
            // money, whoever started it.
            if super::money::needs_approved_agent_path(&step.tool_name) {
                return Err(CoreError::PermissionDenied(format!(
                    "agent chain '{}' step {} uses '{}', which moves money; chains cannot run money tools",
                    plan.agent_id, step.step_num, step.tool_name
                )));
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
            match ToolExecutor::execute(tool_input, pg).await {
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::tools::executor::ToolExecutor;
    use serde_json::json;
    use std::collections::HashMap;

    fn run(tool: &str, pairs: &[(&str, serde_json::Value)]) -> ToolInput {
        let params: HashMap<String, serde_json::Value> = pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        ToolInput { tool_name: tool.to_string(), params, caller: ToolCaller::User }
    }

    /// W1: `agent.*` chains used to be refused by the executor ("should be coordinated by the sequencer") and
    /// nothing ever handed them to the sequencer. agent.tax_filing's first three steps (fee.paye, fee.tot,
    /// fee.vat) are Rust, so they really run; step 4 is a Python document worker that is not running in a unit
    /// test, so the chain must stop THERE, say so, and say how far it got.
    #[tokio::test]
    async fn a_chain_tool_runs_its_local_steps_then_fails_cleanly_at_the_first_missing_worker() {
        let out = ToolExecutor::execute(
            run("agent.tax_filing", &[
                ("monthly_salary", json!(100000)), ("gross_salary", json!(100000)),
                ("turnover", json!(500000)), ("amount", json!(10000)),
            ]),
            None,
        ).await.unwrap();
        assert!(!out.success);
        let err = out.error.unwrap();
        assert!(!err.contains("should be coordinated"), "the old refusal must be gone: {err}");
        assert!(err.contains("agent chain 'agent.tax_filing' failed at step 4 of 5 after 3 step(s) completed"), "{err}");
    }

    #[tokio::test]
    async fn a_plain_tool_is_not_mistaken_for_a_chain() {
        let err = ToolSequencer::execute_agent("fee.paye", json!({}), None).await.unwrap_err().to_string();
        assert!(err.contains("is not an agent"), "{err}");
    }

    #[tokio::test]
    async fn an_unknown_chain_is_a_clear_error() {
        assert!(ToolSequencer::execute_agent("agent.does_not_exist", json!({}), None).await.is_err());
    }
}
