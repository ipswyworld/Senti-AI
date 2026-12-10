use std::collections::HashMap;
use std::time::Instant;
use serde_json::json;
use crate::error::CoreError;
use crate::types::Intent;
use super::schema::{ToolInput, ToolOutput, CreatedFile, FileFormat, ToolCaller};
use super::registry::{TOOL_REGISTRY, ExecutorKind};
use super::validator::ToolValidator;

pub struct ToolExecutor;

impl ToolExecutor {
    /// `pg` is optional because most existing tools (FEE calculators,
    /// generators, analytics) are pure compute with no database dependency.
    /// Tools that do need it (compliance.aml_screen, compliance.kyc_verify)
    /// return a clear CapabilityNotFound-style error if called without one,
    /// rather than silently succeeding against no data.
    pub async fn execute(input: ToolInput, pg: Option<&sqlx::PgPool>) -> Result<ToolOutput, CoreError> {
        let start_time = Instant::now();

        // 0. P0-3 backstop: a tool that moves money runs only through an approved agent action. Agent calls reach
        // this executor only after the approval gate (agent_governance.rs) has allowed them; the planner, the chat
        // pipeline and the response composer call as User with tool names chosen from model or planner output and
        // have no gate, so they are refused here.
        // W12 widened this from money tools to every registered Action-tier tool (SideEffect::External).
        if super::tiers::needs_approved_agent_path(&input.tool_name) && !matches!(input.caller, ToolCaller::Agent { .. }) {
            return Err(CoreError::PermissionDenied(format!(
                "'{}' moves money or acts outside Senti and can only run through an agent action a person has approved",
                input.tool_name
            )));
        }

        // 1. Resolve tool definition
        let tool_def = TOOL_REGISTRY.get(&input.tool_name)
            .ok_or_else(|| CoreError::CapabilityNotFound(input.tool_name.clone()))?;

        // 2. Validate input parameters
        ToolValidator::validate_input(&tool_def.schema, &input.params)?;

        let result = match &tool_def.executor {
            ExecutorKind::Rust => {
                Self::execute_rust_tool(&input.tool_name, &input.params, pg).await
            }
            ExecutorKind::Python { worker_port, endpoint } => {
                Self::execute_python_tool(*worker_port, endpoint, &input.params).await
            }
            ExecutorKind::Agent { steps: _ } => {
                // W1: the 9 `agent.*` chain tools were registered but nothing ran them; this arm used to return
                // an error saying the sequencer should coordinate, and no caller ever handed them to it. The
                // sequencer runs each step through this same executor, so the call is boxed (async recursion).
                let params_value = serde_json::Value::Object(
                    input.params.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
                );
                let progress = Box::pin(super::sequencer::ToolSequencer::execute_agent(&input.tool_name, params_value, pg)).await?;
                match progress.status {
                    super::agents::AgentStatus::Complete => Ok(json!({
                        "status": "complete",
                        "steps_run": progress.outputs.len(),
                        "total_steps": progress.total_steps,
                        "outputs": progress.outputs.iter().map(|o| json!({
                            "tool": o.tool_name, "success": o.success, "data": o.data, "error": o.error,
                        })).collect::<Vec<_>>(),
                        "final_output": progress.final_output,
                    })),
                    super::agents::AgentStatus::Failed { step, reason } => Err(CoreError::Internal(format!(
                        "agent chain '{}' failed at step {} of {} after {} step(s) completed: {}",
                        input.tool_name, step, progress.total_steps, progress.outputs.len(), reason
                    ))),
                    other => Err(CoreError::Internal(format!("agent chain '{}' stopped in state {:?}", input.tool_name, other))),
                }
            }
            ExecutorKind::Mcp { .. } => {
                Err(CoreError::Internal("MCP tool execution must be routed via the pipeline".to_string()))
            }
        };

        let latency_ms = start_time.elapsed().as_millis() as u64;

        match result {
            Ok(data) => {
                // If it is a file generator, extract CreatedFile info from data
                let mut created_file = None;
                if let Some(created_file_info) = data.as_object() {
                    if created_file_info.contains_key("filename") && created_file_info.contains_key("path") {
                        let format = match tool_def.schema.creates_file.as_ref().map(|f| f.format.clone()) {
                            Some(f) => f,
                            None => FileFormat::Json, // Default fallback
                        };
                        created_file = Some(CreatedFile {
                            format,
                            filename: created_file_info.get("filename").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            path: created_file_info.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            size_kb: created_file_info.get("size_kb").and_then(|v| v.as_u64()).unwrap_or(0),
                            download_url: created_file_info.get("download_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        });
                    }
                }

                // Validate output if success
                let validated = ToolValidator::validate_output(&tool_def.schema, &data).is_ok();

                Ok(ToolOutput {
                    tool_name: input.tool_name,
                    success: true,
                    data,
                    created_file,
                    error: None,
                    latency_ms,
                    validated,
                })
            }
            Err(e) => {
                Ok(ToolOutput {
                    tool_name: input.tool_name,
                    success: false,
                    data: serde_json::Value::Null,
                    created_file: None,
                    error: Some(e.to_string()),
                    latency_ms,
                    validated: false,
                })
            }
        }
    }

    async fn execute_rust_tool(
        tool_name: &str,
        params: &HashMap<String, serde_json::Value>,
        pg: Option<&sqlx::PgPool>,
    ) -> Result<serde_json::Value, CoreError> {
        // Handle custom Rust calculations or pass to FEE engine
        match tool_name {
            "payments.mpesa_stk_push" => {
                let phone_number = params.get("phone_number").and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError { field: "phone_number".into(), reason: "required".into() })?
                    .to_string();
                let amount = params.get("amount").and_then(|v| v.as_i64())
                    .ok_or_else(|| CoreError::ValidationError { field: "amount".into(), reason: "required".into() })?;
                let account_ref = params.get("account_ref").and_then(|v| v.as_str()).unwrap_or("Senti").to_string();
                let description = params.get("description").and_then(|v| v.as_str()).unwrap_or("Payment").to_string();
                let callback_url = params.get("callback_url").and_then(|v| v.as_str()).map(|s| s.to_string());

                let resp = crate::payments::execute_stk_push(crate::payments::STKPushRequest {
                    phone_number, amount, account_ref, description, callback_url,
                }).await.map_err(CoreError::Internal)?;

                serde_json::to_value(resp).map_err(|e| CoreError::Internal(e.to_string()))
            }
            "payments.mpesa_status" => {
                let transaction_id = params.get("transaction_id").and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError { field: "transaction_id".into(), reason: "required".into() })?
                    .to_string();
                let identifier_type = params.get("identifier_type").and_then(|v| v.as_i64()).map(|v| v as i32);

                crate::payments::execute_status(crate::payments::StatusRequest {
                    transaction_id, identifier_type,
                }).await.map_err(CoreError::Internal)
            }
            "compliance.aml_screen" => {
                let pg = pg.ok_or_else(|| CoreError::Internal("compliance.aml_screen requires database access".to_string()))?;
                let user_hash = params.get("user_hash").and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError { field: "user_hash".into(), reason: "required".into() })?;
                let name = params.get("name").and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError { field: "name".into(), reason: "required".into() })?;
                let tenant_id = params.get("tenant_id").and_then(|v| v.as_str());

                match crate::compliance::screen_user(user_hash, name, tenant_id, pg).await? {
                    Some(hit) => Ok(hit),
                    None => Ok(serde_json::json!({ "hit": false, "user_hash": user_hash })),
                }
            }
            "compliance.kyc_verify" => {
                let pg = pg.ok_or_else(|| CoreError::Internal("compliance.kyc_verify requires database access".to_string()))?;
                let user_hash = params.get("user_hash").and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError { field: "user_hash".into(), reason: "required".into() })?;
                let required: Vec<String> = params.get("required_doc_types")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_else(|| vec!["national_id".to_string(), "kra_pin".to_string()]);

                crate::compliance::verify_kyc(user_hash, &required, pg).await
            }
            "sacco.loan_decision" => {
                let principal = params.get("principal").or_else(|| params.get("amount")).and_then(|v| v.as_f64())
                    .ok_or_else(|| CoreError::ValidationError { field: "principal".into(), reason: "required".into() })?;
                let rate = params.get("rate").or_else(|| params.get("annual_rate_pct")).and_then(|v| v.as_f64()).unwrap_or(12.0);
                let months = params.get("months").and_then(|v| v.as_u64()).unwrap_or(12) as u32;
                let monthly_income = params.get("monthly_income").and_then(|v| v.as_f64())
                    .ok_or_else(|| CoreError::ValidationError { field: "monthly_income".into(), reason: "required".into() })?;
                let existing_debt = params.get("existing_monthly_debt").and_then(|v| v.as_f64()).unwrap_or(0.0);

                crate::compliance::sacco_loan_decision(principal, rate, months, monthly_income, existing_debt)
            }
            "fee.vat_split" => {
                let inclusive = params.get("inclusive")
                    .or_else(|| params.get("amount"))
                    .and_then(|v| v.as_f64())
                    .ok_or_else(|| CoreError::ValidationError {
                        field: "inclusive".to_string(),
                        reason: "Missing inclusive amount".to_string(),
                    })?;
                let rate = params.get("rate")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.16);
                let amount = inclusive / (1.0 + rate);
                let amount = (amount * 100.0).round() / 100.0;
                let vat = ((inclusive - amount) * 100.0).round() / 100.0;
                let res = serde_json::json!({
                    "amount": amount,
                    "vat": vat,
                    "total": inclusive,
                });
                Ok(res)
            }
            "fee.forex" => {
                let amount = params.get("amount")
                    .and_then(|v| v.as_f64())
                    .ok_or_else(|| CoreError::ValidationError {
                        field: "amount".to_string(),
                        reason: "Missing amount".to_string(),
                    })?;
                let from = params.get("from")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| CoreError::ValidationError {
                        field: "from".to_string(),
                        reason: "Missing from currency".to_string(),
                    })?;
                let rate = match from.to_uppercase().as_str() {
                    "USD" => 130.0,
                    "EUR" => 140.0,
                    "GBP" => 165.0,
                    "UGX" => 0.034,
                    "TZS" => 0.051,
                    _ => 1.0,
                };
                let kes_amount = if from.to_uppercase() == "KES" || from.to_uppercase() == "KSH" {
                    amount
                } else {
                    (amount * rate * 100.0).round() / 100.0
                };
                let note = if rate == 1.0 && from.to_uppercase() != "KES" && from.to_uppercase() != "KSH" {
                    "Currency not recognized — conversion not applied".to_string()
                } else if from.to_uppercase() == "KES" || from.to_uppercase() == "KSH" {
                    "Already in KES".to_string()
                } else {
                    "Default rate — use CBK daily rate in production".to_string()
                };
                let res = serde_json::json!({
                    "original_amount": amount,
                    "original_currency": from.to_uppercase(),
                    "kes_amount": kes_amount,
                    "rate_used": rate,
                    "note": note,
                });
                Ok(res)
            }
            "fee.chama_split" => {
                let debts_val = params.get("debts")
                    .and_then(|v| v.as_array())
                    .ok_or_else(|| CoreError::ValidationError {
                        field: "debts".to_string(),
                        reason: "Missing debts list".to_string(),
                    })?;
                let mut debts = Vec::new();
                for d in debts_val {
                    let from = d.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let to = d.get("to").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let amount = d.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    debts.push((from, to, amount));
                }
                use fee::Formula;
                let formula = fee::formulas::quantitative_finance::graph_flow::DebtMinimizationFormula;
                let input = fee::formulas::quantitative_finance::graph_flow::DebtInput {
                    debts: debts.into_iter().map(|(debtor, creditor, amount)| {
                        fee::formulas::quantitative_finance::graph_flow::DebtItem { debtor, creditor, amount }
                    }).collect(),
                };
                let out = formula.compute(&input).map_err(|e: fee::ComputeError| CoreError::Internal(e.to_string()))?;
                serde_json::to_value(out).map_err(|e| CoreError::Internal(format!("Failed to serialize debt minimization result: {}", e)))
            }
            // Track 2 [Backend] #58 — platform.*/team.* tool categories,
            // real dispatch bodies in platform_ops.rs/team_ops.rs.
            name if name.starts_with("platform.") => super::platform_ops::execute(name, params).await,
            name if name.starts_with("team.") => super::team_ops::execute(name, params, pg).await,
            _ => {
                // Map tool name to intent
                let intent_str = match tool_name {
                    "fee.paye" => "CheckTaxPaye",
                    "fee.tot" => "CheckTaxTot",
                    "fee.vat" => "CheckTaxVat",
                    "fee.nssf" => "CheckTaxNssf",
                    "fee.sha" => "CheckTaxSha",
                    "fee.housing_levy" => "CheckTaxHousingLevy",
                    "fee.emi" => "CalculateLoanEmi",
                    "fee.budget" => "BuildBudget",
                    "fee.par" => "CalculatePar",
                    "fee.runway" => "CashRunway",
                    _ => return Err(CoreError::CapabilityNotFound(tool_name.to_string())),
                };

                let intent = Intent::from_str(intent_str);
                
                // Reconstruct query or search for query parameter
                let query = if let Some(q) = params.get("query").and_then(|v| v.as_str()) {
                    q.to_string()
                } else {
                    // Try to formulate a generic string matching regex patterns
                    match tool_name {
                        "fee.paye" | "fee.nssf" | "fee.sha" | "fee.housing_levy" => {
                            let gross = params.get("gross").or_else(|| params.get("amount")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            format!("gross salary of KES {}", gross)
                        }
                        "fee.tot" => {
                            let rev = params.get("revenue").or_else(|| params.get("amount")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            format!("revenue of KES {}", rev)
                        }
                        "fee.vat" => {
                            let amt = params.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            format!("exclusive amount of KES {}", amt)
                        }
                        "fee.emi" => {
                            let principal = params.get("principal").or_else(|| params.get("amount")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let rate = params.get("rate").or_else(|| params.get("percentage")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let months = params.get("months").and_then(|v| v.as_u64()).unwrap_or(0);
                            format!("loan KES {} at {}% for {} months", principal, rate, months)
                        }
                        "fee.budget" => {
                            let income = params.get("income").or_else(|| params.get("amount")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let mut exp_str = String::new();
                            if let Some(exp_map) = params.get("expenses").and_then(|v| v.as_object()) {
                                for (k, val) in exp_map {
                                    if let Some(v) = val.as_f64() {
                                        exp_str.push_str(&format!(" {} {},", k, v));
                                    }
                                }
                            }
                            format!("income KES {}. expenses:{}", income, exp_str)
                        }
                        "fee.par" => {
                            let overdue = params.get("overdue").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let portfolio = params.get("portfolio").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            format!("overdue loans KES {}, total portfolio KES {}", overdue, portfolio)
                        }
                        "fee.runway" => {
                            let cash = params.get("cash").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let burn = params.get("burn").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            format!("cash KES {}, burn KES {}", cash, burn)
                        }
                        _ => String::new()
                    }
                };

                let fee_res = fee::engine::execute(&query, &intent, 1);
                if fee_res.is_complete {
                    serde_json::to_value(fee_res).map_err(|e| CoreError::Internal(format!("Failed to serialize FEE result: {}", e)))
                } else {
                    let msg = fee_res.answer.unwrap_or_else(|| "Execution incomplete".to_string());
                    Err(CoreError::FeeError(msg))
                }
            }
        }
    }

    async fn execute_python_tool(
        worker_port: u16,
        endpoint: &str,
        params: &HashMap<String, serde_json::Value>,
    ) -> Result<serde_json::Value, CoreError> {
        let client = reqwest::Client::new();
        let url = format!("http://127.0.0.1:{}{}", worker_port, endpoint);

        let response = client.post(&url)
            .json(params)
            .send()
            .await
            .map_err(|e| CoreError::InferenceError(format!("Failed to connect to Python worker at {}: {}", url, e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(CoreError::InferenceError(format!(
                "Python worker returned status {}: {}", status, body
            )));
        }

        let data = response.json::<serde_json::Value>()
            .await
            .map_err(|e| CoreError::InferenceError(format!("Failed to parse response from Python worker: {}", e)))?;

        Ok(data)
    }
}
