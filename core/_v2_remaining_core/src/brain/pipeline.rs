use crate::error::CoreError;
use crate::ports::{MemoryStore, InferenceClient, AuditSink};
use crate::self_model::{MetaState, ExecutionState};
use crate::brain::classifier::RequestClass;
use crate::brain::assembler::{StructuredResponse, FactSection, Warning, WarningSeverity, ResponseConfidence, ResponseType};
use crate::brain::safety::interceptor::{check as check_safety, SafetyResult};
use crate::brain::safety::policy_gate::{evaluate as check_policy_gate};
use crate::brain::intent::classify as classify_intent;
use crate::types::Intent;
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

pub struct PipelineResult {
    pub response: StructuredResponse,
    pub exec_state: ExecutionState,
    pub tool_calls: Vec<ToolCall>,
}

pub async fn process(
    conversation_id: Uuid,
    user_hash:  &str,
    query:      &str,
    meta:       &MetaState,
    memory:     &dyn MemoryStore,
    inference:  &dyn InferenceClient,
    audit:      &dyn AuditSink,
    pg:         &sqlx::PgPool,
    redis:      &deadpool_redis::Pool,
) -> Result<PipelineResult, CoreError> {
    let mut exec = ExecutionState::new(conversation_id, &meta.limits);
    let mut tool_calls = vec![];

    let mcp_tools = crate::mcp_client::loader::load_mcp_tools(
        user_hash,
        meta.tenant.as_ref().map(|t| t.tenant_id.as_str()),
        pg,
        redis,
    ).await;

    // 2. Merge MCP tools into the tool registry for this turn
    let mut tool_registry = crate::tools::registry::ToolRegistry::default();
    for mcp_tool in &mcp_tools {
        tool_registry.register_mcp_tool(mcp_tool.clone());
    }

    // 3. Detect and route MCP tool calls matching the mcp__ prefix
    let query_trimmed = query.trim();
    for mcp_tool in &mcp_tools {
        if query_trimmed.starts_with(&mcp_tool.tool_name) {
            let args_str = query_trimmed.strip_prefix(&mcp_tool.tool_name).unwrap().trim();
            let arguments = serde_json::from_str::<serde_json::Value>(args_str)
                .unwrap_or_else(|_| serde_json::json!({}));
            tool_calls.push(ToolCall {
                name: mcp_tool.tool_name.clone(),
                arguments,
            });
            break;
        }
    }

    // 4. Route the call if selected tool is an MCP tool
    if let Some(tool_call) = tool_calls.first() {
        if let Some(mcp_tool) = mcp_tools.iter().find(|t| t.tool_name == tool_call.name) {
            let mcp_result = crate::mcp_client::router::call_mcp_tool(
                mcp_tool,
                tool_call.arguments.clone(),
                pg,
                conversation_id,
                user_hash,
            ).await;

            let response = StructuredResponse {
                fact_section: Some(FactSection {
                    summary: if mcp_result.success {
                        let text = mcp_result.output.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        if text.is_empty() {
                            serde_json::to_string(&mcp_result.output).unwrap_or_default()
                        } else {
                            text
                        }
                    } else {
                        mcp_result.error.unwrap_or_default()
                    },
                    calculations: vec![],
                }),
                explanation: Some(format!("Executed MCP tool {} successfully.", mcp_result.tool_name)),
                warnings: vec![],
                confidence: ResponseConfidence {
                    overall: "exact".to_string(),
                    fee_used: false,
                    sources: vec![mcp_result.tool_name.clone()],
                },
                response_type: ResponseType::FactOnly,
            };

            return Ok(PipelineResult {
                response,
                exec_state: exec,
                tool_calls,
            });
        }
    }

    // 1. Safety check (interceptor)
    match check_safety(query) {
        SafetyResult::Refuse { message } => {
            let response = StructuredResponse::refusal(message);
            return Ok(PipelineResult { response, exec_state: exec, tool_calls });
        }
        SafetyResult::Jailbreak => {
            let message = "I am Senti AI — finance intelligence for Kenya. I do not take on other personas. How can I help you with finance?".to_string();
            let response = StructuredResponse::refusal(message);
            return Ok(PipelineResult { response, exec_state: exec, tool_calls });
        }
        SafetyResult::Distress { lang } => {
            let message = if lang == "sw" {
                "Tafadhali wasiliana na nambari ya usaidizi wa dharura kwa 0800 723 253 ili upate usaidizi."
            } else {
                "Please reach out to the emergency helpline at 0800 723 253 for support."
            }.to_string();
            let response = StructuredResponse::refusal(message);
            return Ok(PipelineResult { response, exec_state: exec, tool_calls });
        }
        SafetyResult::Safe => {}
    }

    // 2. Policy Gate check
    let gate_dec = check_policy_gate(query, meta);
    if !gate_dec.pass {
        let response = StructuredResponse::refusal(gate_dec.reason.unwrap_or_else(|| "Blocked by policy".to_string()));
        return Ok(PipelineResult { response, exec_state: exec, tool_calls });
    }

    // 3. Intent Classification
    let intent = classify_intent(query);
    let class = RequestClass::classify(query, intent.as_str());

    // 4. Memory Loading
    let mem_plan = crate::memory::manager::plan_loading(&class, &intent, meta);
    let _memory_ctx = crate::memory::manager::load(
        user_hash,
        meta,
        &mem_plan,
        memory,
        &exec,
    ).await;

    // 5. Execute FEE if needed
    if intent.requires_fee() {
        let fee_result = crate::fee::engine::execute(query, &intent, meta.fee_rate_version);
        
        let calculation_lines = fee_result.calculations.iter().map(|calc| {
            crate::brain::assembler::Calculation {
                label: calc.label.clone(),
                value: format!("{:.2}", calc.value),
                note: Some(calc.unit.clone()),
            }
        }).collect();

        // Check if fee execution failed or requires more data
        let (response_text, response_type) = if fee_result.is_complete {
            (
                fee_result.answer.clone().unwrap_or_default(),
                ResponseType::FactOnly
            )
        } else {
            (
                fee_result.answer.clone().unwrap_or_else(|| "More data needed".to_string()),
                ResponseType::Refusal
            )
        };

        let response = StructuredResponse {
            fact_section: Some(FactSection {
                summary: response_text,
                calculations: calculation_lines,
            }),
            explanation: Some(format!(
                "FEE calculation engine execution complete for intent: {}.",
                intent.as_str()
            )),
            warnings: vec![],
            confidence: ResponseConfidence {
                overall: "exact".to_string(),
                fee_used: fee_result.is_complete,
                sources: vec!["fee_engine".to_string()],
            },
            response_type,
        };

        exec.fee_result = Some(fee_result);

        return Ok(PipelineResult { response, exec_state: exec, tool_calls });
    }

    let self_desc = meta.describe_self();

    // Advisory or Conversational path
    let response = if class == RequestClass::Advisory {
        // Draft structured analysis
        let analysis_draft = match inference.draft_analysis(query, None, &self_desc).await {
            Ok(draft) => Some(draft),
            Err(e) => {
                tracing::warn!("Draft analysis failed, proceeding without: {}", e);
                None
            }
        };

        // Narrate answer
        let narration = inference.narrate(query, None, analysis_draft.as_ref(), &self_desc)
            .await
            .map_err(|e| CoreError::InferenceError(e.to_string()))?;

        let explanation = analysis_draft.as_ref().map(|d| d.justification.clone())
            .unwrap_or_else(|| narration.text.clone());

        StructuredResponse {
            fact_section: analysis_draft.as_ref().map(|d| FactSection {
                summary: d.decision_draft.clone(),
                calculations: vec![],
            }),
            explanation: Some(explanation),
            warnings: vec![],
            confidence: ResponseConfidence {
                overall: if analysis_draft.is_some() { "high".to_string() } else { "moderate".to_string() },
                fee_used: false,
                sources: vec!["rlm_worker".to_string(), "llm_worker".to_string()],
            },
            response_type: ResponseType::Conversational,
        }
    } else {
        // Conversational path
        // Retrieve narration directly
        let narration = inference.narrate(query, None, None, &self_desc)
            .await
            .map_err(|e| CoreError::InferenceError(e.to_string()))?;

        StructuredResponse {
            fact_section: None,
            explanation: Some(narration.text),
            warnings: vec![],
            confidence: ResponseConfidence {
                overall: "moderate".to_string(),
                fee_used: false,
                sources: vec!["llm_worker".to_string()],
            },
            response_type: ResponseType::Conversational,
        }
    };

    Ok(PipelineResult { response, exec_state: exec, tool_calls })
}
