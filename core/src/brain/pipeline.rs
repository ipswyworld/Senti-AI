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

/// Track 2 [Backend] #52: Trust & Explainability, wired uniformly onto
/// every path through the pipeline. `process_inner` (below) has 8
/// distinct return points across ~450 lines - rather than editing each
/// one individually (real risk of missing one, or a copy-paste mistake
/// in a function this size), this thin wrapper is the single place
/// every path funnels through before reaching a caller, so the trust
/// assessment genuinely covers every response shape (refusal, FEE
/// fact, tool-result fact, MCP result, advisory, conversational) with
/// one call, not eight.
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
    let mut result = process_inner(conversation_id, user_hash, query, meta, memory, inference, audit, pg, redis).await?;

    let trust = result.response.trust_assessment();
    if trust.hallucination_risk == crate::brain::explainability::HallucinationRisk::High {
        result.response.warnings.push(Warning {
            severity: WarningSeverity::Info,
            message: trust.summary,
            rule_ref: Some("trust_and_explainability".to_string()),
        });
    }

    Ok(result)
}

async fn process_inner(
    conversation_id: Uuid,
    user_hash:  &str,
    query:      &str,
    meta:       &MetaState,
    memory:     &dyn MemoryStore,
    inference:  &dyn InferenceClient,
    _audit:      &dyn AuditSink,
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
        if let Some(rest) = query_trimmed.strip_prefix(&mcp_tool.tool_name) {
            let args_str = rest.trim();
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
                    model_version: None,
                },
                response_type: ResponseType::FactOnly,
                blocks: Vec::new(),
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

    let self_desc = meta.describe_self();

    // 5. Execute FEE if needed
    if intent.requires_fee() {
        let fee_result = fee::engine::execute(query, &intent, meta.fee_rate_version);

        let calculation_lines: Vec<crate::brain::assembler::Calculation> = fee_result.calculations.iter().map(|calc| {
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

        // Phase 2.10: narrate the computed numbers into a natural-language
        // explanation instead of returning a fixed-format placeholder
        // string. Only attempted when the FEE result is actually complete —
        // an incomplete result is already a clear, specific ask for more
        // data, and narrating "more data needed" adds nothing. If narration
        // fails (LLM worker down, timeout, etc.) fall back to the old
        // fixed-format string rather than failing the whole request — the
        // computed numbers in `fact_section` are already correct and
        // returned either way.
        let (explanation, challenge, model_version) = if fee_result.is_complete {
            match inference.narrate(query, Some(&fee_result), None, &self_desc).await {
                Ok(narration) => (narration.text, narration.challenge, Some(narration.model_version)),
                Err(e) => {
                    tracing::warn!("FEE narration failed, falling back to raw explanation: {}", e);
                    (format!("FEE calculation engine execution complete for intent: {}.", intent.as_str()), None, None)
                }
            }
        } else {
            (format!("FEE calculation engine execution complete for intent: {}.", intent.as_str()), None, None)
        };

        // R-5 Agent Challenge Loop: a confident dispute by Senti's own specialist agents turns the answer into a
        // refusal. The figures are withheld everywhere (fact section, table block, memory), not just from the prose;
        // the worker's `explanation` is already the refusal text. The claims stay in the worker's claim log.
        if let Some(v) = challenge.as_ref().filter(|v| v.is_challenged()) {
            tracing::warn!(run_id = ?v.run_id, reasons = ?v.reasons, intent = intent.as_str(),
                           "FEE result refused by the agent challenge loop");
            let mut response = StructuredResponse::refusal(explanation);
            response.warnings = v.reasons.iter().map(|r| Warning {
                severity: WarningSeverity::Refusal,
                message:  r.clone(),
                rule_ref: v.run_id.as_ref().map(|id| format!("agent_challenge:{id}")),
            }).collect();
            response.confidence.sources = vec!["fee_engine".to_string(), "agent_challenge".to_string()];
            response.confidence.model_version = model_version;
            // Not stored: the memory writer would otherwise keep a figure the user was never given.
            exec.fee_result = None;
            return Ok(PipelineResult { response, exec_state: exec, tool_calls });
        }
        let caveat_warnings: Vec<Warning> = challenge.as_ref().map(|v| v.caveats.iter().map(|c| Warning {
            severity: WarningSeverity::Info,
            message:  c.clone(),
            rule_ref: v.run_id.as_ref().map(|id| format!("agent_challenge:{id}")),
        }).collect()).unwrap_or_default();

        // Real block: when the FEE engine produced calculation rows,
        // surface them as a genuine `table` UIBlock too (not just prose in
        // fact_section.summary) - this is the same calculation data
        // already computed above, reshaped for a structured-content
        // renderer, not a new/fabricated source of numbers.
        let blocks = if !calculation_lines.is_empty() {
            vec![serde_json::json!({
                "kind": "table",
                "title": "Calculation breakdown",
                "columns": ["Label", "Value", "Note"],
                "rows": calculation_lines.iter().map(|c: &crate::brain::assembler::Calculation| {
                    serde_json::json!({
                        "Label": c.label,
                        "Value": c.value,
                        "Note": c.note.clone().unwrap_or_default(),
                    })
                }).collect::<Vec<_>>(),
            })]
        } else {
            Vec::new()
        };

        let response = StructuredResponse {
            fact_section: Some(FactSection {
                summary: response_text,
                calculations: calculation_lines,
            }),
            explanation: Some(explanation),
            warnings: caveat_warnings,
            confidence: ResponseConfidence {
                overall: "exact".to_string(),
                fee_used: fee_result.is_complete,
                sources: vec!["fee_engine".to_string()],
                model_version,
            },
            response_type,
            blocks,
        };

        exec.fee_result = Some(fee_result);

        return Ok(PipelineResult { response, exec_state: exec, tool_calls });
    }

    // 5b. Execute tool-backed intents (Phase 2.9): M-Pesa STK push/status,
    // AML/KYC screening, SACCO loan decisioning, open-banking balance —
    // these resolve via the live tool registry (core::tools::registry /
    // executor) rather than fee::engine. Free-text slot extraction here is
    // deliberately simple (regex/heuristic, see brain::intent::slots) —
    // when a required slot can't be found we ask for it explicitly rather
    // than guessing, the same posture fee::extractor takes for incomplete
    // FEE calculations above.
    if intent.requires_tool() {
        use crate::tools::executor::ToolExecutor;
        use crate::tools::schema::{ToolCaller, ToolInput};
        use crate::brain::intent::slots;
        use std::collections::HashMap;

        let tool_name = intent.tool_key()
            .expect("requires_tool() true implies tool_key() is Some");

        let mut params: HashMap<String, serde_json::Value> = HashMap::new();
        let mut missing: Option<&str> = None;

        match intent {
            Intent::InitiateMpesaPayment => {
                let fee_inputs = fee::extractor::extract(query);
                match (slots::extract_phone(query), fee_inputs.amounts.first()) {
                    (Some(phone), Some(amount)) => {
                        params.insert("phone_number".to_string(), serde_json::json!(phone));
                        params.insert("amount".to_string(), serde_json::json!(*amount as i64));
                    }
                    (None, _) => missing = Some("a phone number to send the M-Pesa request to (e.g. 0712345678)"),
                    (_, None) => missing = Some("the amount in KES to charge"),
                }
            }
            Intent::CheckMpesaStatus => {
                match slots::extract_transaction_id(query) {
                    Some(txn_id) => { params.insert("transaction_id".to_string(), serde_json::json!(txn_id)); }
                    None => missing = Some("the M-Pesa transaction/checkout request ID to check"),
                }
            }
            Intent::ScreenAmlKyc => {
                let name = slots::extract_name_after_triggers(
                    query,
                    &["screen customer", "aml screen", "kyc verify", "verify kyc",
                      "watchlist check", "sanctions check", "pep check", "screen", "hakiki mteja"],
                );
                match name {
                    Some(n) => {
                        params.insert("user_hash".to_string(), serde_json::json!(user_hash));
                        params.insert("name".to_string(), serde_json::json!(n));
                        if let Some(tenant) = meta.tenant.as_ref() {
                            params.insert("tenant_id".to_string(), serde_json::json!(tenant.tenant_id));
                        }
                    }
                    None => missing = Some("the customer's full name to screen"),
                }
            }
            Intent::RequestSaccoLoan => {
                let fee_inputs = fee::extractor::extract(query);
                match (fee_inputs.amounts.first(), fee_inputs.income) {
                    (Some(principal), Some(income)) => {
                        params.insert("principal".to_string(), serde_json::json!(*principal));
                        params.insert("monthly_income".to_string(), serde_json::json!(income));
                        if let Some(rate) = fee_inputs.percentage {
                            params.insert("rate".to_string(), serde_json::json!(rate));
                        }
                        if let Some(months) = fee_inputs.months {
                            params.insert("months".to_string(), serde_json::json!(months));
                        }
                    }
                    (None, _) => missing = Some("the loan amount you're requesting"),
                    (_, None) => missing = Some("your monthly income, to assess affordability"),
                }
            }
            Intent::CheckBankBalance => {
                let phone = slots::extract_phone(query);
                match slots::extract_account_number(query, phone.as_deref()) {
                    Some(account) => {
                        params.insert("account_number".to_string(), serde_json::json!(account));
                        if let Some(bank_code) = slots::extract_bank_code(query) {
                            params.insert("bank_code".to_string(), serde_json::json!(bank_code));
                        }
                    }
                    None => missing = Some("your account number"),
                }
            }
            _ => unreachable!("requires_tool() is only true for the intents matched above"),
        }

        if let Some(missing_desc) = missing {
            let response = StructuredResponse {
                fact_section: None,
                explanation: Some(format!("I need {} to do this — could you share that?", missing_desc)),
                warnings: vec![],
                confidence: ResponseConfidence {
                    overall: "low".to_string(),
                    fee_used: false,
                    sources: vec![],
                    model_version: None,
                },
                response_type: ResponseType::Refusal,
                blocks: Vec::new(),
            };
            return Ok(PipelineResult { response, exec_state: exec, tool_calls });
        }

        // Track 2 Wave 1.10: Policy Engine check. Runs after slot
        // extraction (so amount_kes is available for the step-up check)
        // and before the tool actually executes — a Deny/RequireApproval/
        // RequireStepUp verdict here means the tool call never happens at
        // all, not that it happens and gets flagged afterward.
        // User-level overrides aren't loaded anywhere yet (no per-user
        // deny-list/auth-level source exists in the request path today),
        // so this runs with an empty UserPermissions — tenant-layer and
        // runtime-layer checks are still fully enforced, the user-layer
        // is a no-op until that data source exists.
        let amount_kes = params.get("amount").and_then(|v| v.as_f64())
            .or_else(|| params.get("principal").and_then(|v| v.as_f64()));
        let policy_ctx = crate::policies::RuntimeContext {
            capability: tool_name.to_string(),
            amount_kes,
        };
        let user_permissions = crate::policies::UserPermissions {
            user_hash: user_hash.to_string(),
            ..Default::default()
        };
        match crate::policies::evaluate(&meta.policies, &user_permissions, &policy_ctx) {
            crate::policies::PolicyDecision::Allow => {}
            crate::policies::PolicyDecision::Deny { reason, .. } => {
                return Ok(PipelineResult {
                    response: StructuredResponse::refusal(format!("I can't do that: {}", reason)),
                    exec_state: exec,
                    tool_calls,
                });
            }
            crate::policies::PolicyDecision::RequireApproval { reason } => {
                return Ok(PipelineResult {
                    response: StructuredResponse::refusal(format!(
                        "This needs sign-off before it can go ahead ({}). Please route it through your approval queue.", reason
                    )),
                    exec_state: exec,
                    tool_calls,
                });
            }
            crate::policies::PolicyDecision::RequireStepUp { threshold_kes } => {
                return Ok(PipelineResult {
                    response: StructuredResponse::refusal(format!(
                        "This amount is above your KES {:.2} step-up threshold — please re-authenticate with a stronger method (passkey/hardware key) and try again.", threshold_kes
                    )),
                    exec_state: exec,
                    tool_calls,
                });
            }
        }

        let tool_input = ToolInput {
            tool_name: tool_name.to_string(),
            params,
            caller: ToolCaller::User,
        };

        let response = match ToolExecutor::execute(tool_input, Some(pg)).await {
            Ok(output) if output.success => {
                let raw_summary = serde_json::to_string_pretty(&output.data).unwrap_or_default();

                // Wrap the tool's raw JSON result in a natural-language
                // explanation the same way the FEE branch does — reuses
                // FeeResult purely as the narration carrier (it's the only
                // "structured facts" type InferenceClient::narrate accepts
                // today), not because this was actually a FEE calculation.
                let narration_carrier = fee::types::FeeResult {
                    intent:       intent.as_str().to_string(),
                    is_complete:  true,
                    answer:       Some(raw_summary.clone()),
                    calculations: Vec::new(),
                    formula_used: tool_name.to_string(),
                    rate_version: meta.fee_rate_version,
                    rule_version: None,
                    as_of: None,
                };
                let (explanation, model_version) = match inference.narrate(query, Some(&narration_carrier), None, &self_desc).await {
                    Ok(narration) => (narration.text, Some(narration.model_version)),
                    Err(e) => {
                        tracing::warn!("Tool-result narration failed for {}, falling back to raw data: {}", tool_name, e);
                        (format!("{} completed successfully.", tool_name), None)
                    }
                };

                StructuredResponse {
                    fact_section: Some(FactSection {
                        summary: raw_summary,
                        calculations: vec![],
                    }),
                    explanation: Some(explanation),
                    warnings: vec![],
                    confidence: ResponseConfidence {
                        overall: "exact".to_string(),
                        fee_used: false,
                        sources: vec![tool_name.to_string()],
                        model_version,
                    },
                    response_type: ResponseType::FactOnly,
                    blocks: Vec::new(),
                }
            }
            Ok(output) => StructuredResponse::refusal(
                output.error.unwrap_or_else(|| format!("{} did not complete successfully.", tool_name))
            ),
            Err(e) => {
                tracing::error!("Tool execution failed for {}: {}", tool_name, e);
                StructuredResponse::refusal(format!(
                    "I couldn't complete that right now ({}). Please try again shortly.",
                    tool_name
                ))
            }
        };

        return Ok(PipelineResult { response, exec_state: exec, tool_calls });
    }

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
                model_version: Some(match analysis_draft.as_ref() {
                    Some(d) if d.model_version != narration.model_version => format!("{} + {}", d.model_version, narration.model_version),
                    _ => narration.model_version,
                }),
            },
            response_type: ResponseType::Conversational,
            blocks: Vec::new(),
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
                model_version: Some(narration.model_version),
            },
            response_type: ResponseType::Conversational,
            blocks: Vec::new(),
        }
    };

    Ok(PipelineResult { response, exec_state: exec, tool_calls })
}
