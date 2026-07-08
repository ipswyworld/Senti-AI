// core/api/src/response_composer.rs
//
// Track 2 Wave 2.11: Response Composer + Artifact Engine — first slice.
//
// The hard parts already exist and are real: 18 generator tools (Excel/
// Word/PDF/PPTX/Chart/CSV/Dashboard — `core::tools::registry::
// register_generator_tools`) and a working `ToolExecutor` that calls
// them. What was missing is the *composer*: given one request ("give me
// a board pack for Q3"), decide which of those 18 tools actually need to
// run and bundle their outputs into one coherent multi-artifact response,
// rather than the caller having to know and call each generator tool
// individually. This is genuinely close to done relative to its HIGH
// priority label in the backlog — this file is mostly orchestration.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use senti_core::tools::executor::ToolExecutor;
use senti_core::tools::schema::{ToolInput, ToolCaller, CreatedFile};
use crate::{AppState, error::AppError, auth::Claims};

/// A named bundle: one logical request ("board pack," "monthly close
/// pack") mapped to the ordered set of generator tools that produce it.
/// Shared params (tenant financials, period, etc.) are passed to every
/// constituent tool identically — a tool that doesn't need a given param
/// just ignores the extra key, matching how the existing generator tools
/// already read named fields out of a loose params map.
fn bundle_templates() -> HashMap<&'static str, Vec<&'static str>> {
    let mut m = HashMap::new();
    m.insert("board_pack", vec!["gen.excel_financial_model", "gen.chart_trend", "gen.pptx_board_pack"]);
    m.insert("monthly_close", vec!["gen.excel_budget", "gen.pdf_summary"]);
    m.insert("loan_offer", vec!["gen.excel_loan_schedule", "gen.pdf_offer_letter"]);
    m.insert("payroll_run", vec!["gen.excel_paye_schedule", "gen.pdf_payslip"]);
    m.insert("audit_package", vec!["gen.word_audit_report", "gen.csv_export"]);
    m.insert("executive_summary", vec!["gen.pptx_exec_summary", "gen.chart_bar"]);
    m
}

#[derive(Debug, Serialize)]
pub struct ComposedArtifact {
    pub tool_name:    String,
    pub success:       bool,
    pub created_file:  Option<CreatedFile>,
    pub error:         Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CompositionResult {
    pub bundle_name:  String,
    pub artifacts:     Vec<ComposedArtifact>,
    pub all_succeeded: bool,
}

pub async fn list_bundles() -> Json<Vec<serde_json::Value>> {
    Json(bundle_templates().into_iter().map(|(name, tools)| serde_json::json!({
        "bundle_name": name, "tools": tools,
    })).collect())
}

/// Run every generator tool in a named bundle, in order, with the same
/// shared params for each — sequential, not parallel, since some bundles
/// (e.g. board_pack's pptx) may eventually want to reference an earlier
/// artifact's output; keeping this ordered now avoids a harder refactor
/// later once that dependency actually gets used.
pub async fn compose(
    State(state): State<AppState>,
    _claims: Claims,
    Path(bundle_name): Path<String>,
    Json(params): Json<HashMap<String, serde_json::Value>>,
) -> Result<Json<CompositionResult>, AppError> {
    let templates = bundle_templates();
    let tools = templates.get(bundle_name.as_str())
        .ok_or_else(|| AppError::NotFound(format!("No composition bundle named '{}'. Known bundles: {}", bundle_name, templates.keys().cloned().collect::<Vec<_>>().join(", "))))?;

    let mut artifacts = Vec::new();
    let mut all_succeeded = true;

    for tool_name in tools {
        let tool_input = ToolInput {
            tool_name: tool_name.to_string(),
            params: params.clone(),
            caller: ToolCaller::User,
        };

        match ToolExecutor::execute(tool_input, Some(&state.pg)).await {
            Ok(output) => {
                if !output.success {
                    all_succeeded = false;
                }
                artifacts.push(ComposedArtifact {
                    tool_name: tool_name.to_string(),
                    success: output.success,
                    created_file: output.created_file,
                    error: output.error,
                });
            }
            Err(e) => {
                all_succeeded = false;
                artifacts.push(ComposedArtifact {
                    tool_name: tool_name.to_string(),
                    success: false,
                    created_file: None,
                    error: Some(e.to_string()),
                });
            }
        }
    }

    Ok(Json(CompositionResult { bundle_name, artifacts, all_succeeded }))
}
