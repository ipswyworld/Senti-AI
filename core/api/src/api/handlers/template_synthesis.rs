// core/api/src/api/handlers/template_synthesis.rs
//
// Task #241: the "Other" business onboarding path. Per the user's
// explicit design correction earlier in this project's planning
// conversation: not an open-ended blank AI prompt by default (most
// non-technical merchants freeze up on that) - a structured multiple-
// choice questionnaire first, with real free-text AI synthesis as the
// fallback for genuinely novel businesses, and every synthesized
// workspace silently alerts the internal team (Team Centre) so
// recurring "Other" patterns can graduate into official templates
// (#239's catalog).
//
// Two entry points, one convergence point:
//   - questionnaire_synthesize: deterministic, no AI call, pure rule
//     table (payment method / what's sold / how workers are paid ->
//     widget keys). This is the primary, fast path.
//   - freetext_synthesize: for businesses the questionnaire doesn't
//     fit. Calls the real finance AI pipeline (the same
//     senti_core::brain::pipeline::process used by /api/v2/chat/message
//     - not a fabricated/stubbed response) with a prompt constrained to
//     the real widget catalog, then extracts widget keys the model
//     actually mentioned. Falls back to a minimal safe default (never
//     leaves a tenant with zero widgets) if the AI call fails or
//     returns nothing recognizable - documented, not hidden.
//
// Both call finalize_synthesis, which installs the widgets, records the
// template as 'other', and writes a real customer_success_signals row
// (the existing Customer Success Platform infra - see
// core/api/src/customer_success.rs - reused here as this task's "Team
// Centre telemetry loop" rather than inventing a parallel mechanism).

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use super::workspace_config::require_tenant;

/// The real widget catalog this platform currently understands (plan
/// doc section 4/6, and the set #240 actually wires to the GL engine).
/// Both synthesis paths only ever choose from this list - the AI
/// free-text path is constrained to it too, so a synthesized workspace
/// never references a widget nothing can render.
const KNOWN_WIDGETS: &[&str] = &[
    "POS_GRID", "DEBT_LEDGER", "STOCK_COUNTER", "QUOTATION_INVOICE",
    "RECIPE_BOM", "TABLE_TAB_MANAGER", "CONTAINER_DEPOSIT", "ROUTE_TRACKER",
    "SHIFT_CASHDROP", "COMMISSION_SPLIT", "BOOKING_SCHEDULER",
    "MPESA_FLOAT_GRID", "METER_READING", "MEMBER_LEDGER",
    "PAYROLL_VIBARUA", "PAYROLL_STANDARD", "RECURRING_BILLING",
];

async fn install_widgets(
    tx:         &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id:  &str,
    widgets:    &[String],
) -> Result<(), AppError> {
    for (i, key) in widgets.iter().enumerate() {
        sqlx::query(
            "INSERT INTO installed_widgets (tenant_id, widget_key, display_order) \
             VALUES ($1, $2, $3) \
             ON CONFLICT (tenant_id, widget_key) DO UPDATE SET is_active = TRUE, updated_at = NOW()"
        )
        .bind(tenant_id)
        .bind(key)
        .bind(i as i32)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

async fn finalize_synthesis(
    state:      &AppState,
    tenant_id:  &str,
    source:     &str,
    raw_input:  serde_json::Value,
    widgets:    Vec<String>,
) -> Result<SynthesisResponse, AppError> {
    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let onboarding_answers = serde_json::json!({
        "source": source,
        "input": raw_input,
        "chosen_widgets": widgets,
    });

    sqlx::query(
        "INSERT INTO tenant_workspace_config (tenant_id, template_type, onboarding_answers) \
         VALUES ($1, 'other', $2) \
         ON CONFLICT (tenant_id) DO UPDATE SET \
            template_type = 'other', onboarding_answers = EXCLUDED.onboarding_answers, updated_at = NOW()"
    )
    .bind(tenant_id)
    .bind(&onboarding_answers)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    install_widgets(&mut tx, tenant_id, &widgets).await?;

    // Team Centre telemetry loop (explicit user requirement): every
    // synthesized "Other" workspace alerts the internal team so
    // recurring unsupported-business patterns can be reviewed and
    // promoted into an official template (#239's catalog) rather than
    // every user re-synthesizing the same combination forever. Reuses
    // the real customer_success_signals table/pattern already built
    // for tenant health monitoring (core/api/src/customer_success.rs).
    let signal_id = uuid::Uuid::new_v4();
    let details = serde_json::json!({
        "template_type": "other",
        "source": source,
        "input": raw_input,
        "chosen_widgets": widgets,
    });
    sqlx::query(
        "INSERT INTO customer_success_signals (signal_id, tenant_id, signal_type, severity, details) \
         VALUES ($1, $2, 'unsupported_business_synthesized', 'low', $3)"
    )
    .bind(signal_id)
    .bind(tenant_id)
    .bind(&details)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(SynthesisResponse {
        template_type: "other".to_string(),
        widgets_installed: widgets,
        team_centre_signal_id: signal_id.to_string(),
    })
}

#[derive(Debug, Serialize)]
pub struct SynthesisResponse {
    pub template_type:         String,
    pub widgets_installed:     Vec<String>,
    pub team_centre_signal_id: String,
}

// ── PATH 1: STRUCTURED QUESTIONNAIRE (primary, no AI call) ──

#[derive(Debug, Deserialize)]
pub struct QuestionnaireRequest {
    /// 'cash_counter' | 'credit_later' | 'recurring_bills'
    pub payment_method: String,
    /// 'physical_goods' | 'made_from_ingredients' | 'services'
    pub what_selling:   String,
    /// 'daily_or_piece' | 'monthly_salary' | 'no_employees'
    pub worker_pay:     String,
}

pub async fn questionnaire_synthesize(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<QuestionnaireRequest>,
) -> Result<Json<SynthesisResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let mut widgets: Vec<String> = Vec::new();

    match req.payment_method.as_str() {
        "cash_counter"    => widgets.push("POS_GRID".to_string()),
        "credit_later"    => widgets.push("DEBT_LEDGER".to_string()),
        "recurring_bills" => widgets.push("RECURRING_BILLING".to_string()),
        other => return Err(AppError::Validation(format!(
            "Unknown payment_method '{other}' - expected 'cash_counter', 'credit_later', or 'recurring_bills'"
        ))),
    }

    match req.what_selling.as_str() {
        "physical_goods"       => widgets.push("STOCK_COUNTER".to_string()),
        "made_from_ingredients" => {
            widgets.push("RECIPE_BOM".to_string());
            widgets.push("STOCK_COUNTER".to_string());
        }
        "services" => widgets.push("BOOKING_SCHEDULER".to_string()),
        other => return Err(AppError::Validation(format!(
            "Unknown what_selling '{other}' - expected 'physical_goods', 'made_from_ingredients', or 'services'"
        ))),
    }

    match req.worker_pay.as_str() {
        "daily_or_piece" => widgets.push("PAYROLL_VIBARUA".to_string()),
        "monthly_salary" => widgets.push("PAYROLL_STANDARD".to_string()),
        "no_employees"   => {}
        other => return Err(AppError::Validation(format!(
            "Unknown worker_pay '{other}' - expected 'daily_or_piece', 'monthly_salary', or 'no_employees'"
        ))),
    }

    widgets.sort();
    widgets.dedup();

    let raw = serde_json::json!({
        "payment_method": req.payment_method,
        "what_selling": req.what_selling,
        "worker_pay": req.worker_pay,
    });

    let resp = finalize_synthesis(&state, tenant_id, "questionnaire", raw, widgets).await?;
    Ok(Json(resp))
}

// ── PATH 2: FREE-TEXT AI SYNTHESIS (fallback) ────────────────

#[derive(Debug, Deserialize)]
pub struct FreetextSynthesizeRequest {
    pub description: String,
}

pub async fn freetext_synthesize(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<FreetextSynthesizeRequest>,
) -> Result<Json<SynthesisResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    if req.description.trim().len() < 10 {
        return Err(AppError::Validation(
            "description is too short to synthesize a workspace from - describe what the business does, sells, and how it gets paid".to_string()
        ));
    }

    let widgets = ai_pick_widgets(&state, &auth, &req.description).await;

    let raw = serde_json::json!({ "description": req.description });
    let resp = finalize_synthesis(&state, tenant_id, "ai_freetext", raw, widgets).await?;
    Ok(Json(resp))
}

/// Real call into this project's own finance AI (senti_core::brain::
/// pipeline::process - the same engine /api/v2/chat/message uses), not
/// a stub. The AI is asked to name only widgets from KNOWN_WIDGETS; the
/// response text is scanned for those exact tokens. If the call fails
/// or nothing recognizable comes back, falls back to a minimal safe
/// default (POS_GRID + DEBT_LEDGER - the two most universally-needed
/// widgets, per plan doc section 8's "start with the core two" onboarding
/// guidance) rather than leaving the tenant with an empty workspace.
async fn ai_pick_widgets(state: &AppState, auth: &AuthUser, description: &str) -> Vec<String> {
    use std::sync::Arc;
    use senti_core::self_model::{meta_state::MetaState, operating_mode::OperatingMode};
    use senti_core::brain::pipeline;
    use crate::adapters::{PostgresRedisMemoryStore, PostgresAuditSink};

    let widget_list = KNOWN_WIDGETS.join(", ");
    let prompt = format!(
        "A merchant describes their business as: \"{description}\". \
         From this exact widget list, name only the widgets (using these \
         exact names) that this business genuinely needs to track money: \
         {widget_list}. Reply with just the widget names you'd install, \
         nothing else."
    );

    let mode = match auth.tier {
        senti_core::self_model::meta_state::UserTier::Institutional => OperatingMode::Institutional,
        _ => OperatingMode::Business,
    };

    let ctx = match crate::context_loader::load_context(
        &auth.user_hash, auth.tenant_id.as_deref(), None, mode, state,
    ).await {
        Ok(c) => c,
        Err(_) => return default_widgets(),
    };

    let meta = match MetaState::from_context(ctx) {
        Ok(m) => m,
        Err(_) => return default_widgets(),
    };

    let memory = PostgresRedisMemoryStore { pg: state.pg.clone(), redis: Arc::clone(&state.redis) };
    let audit  = PostgresAuditSink { pg: state.pg.clone() };
    let request_id = uuid::Uuid::new_v4();

    let result = pipeline::process(
        request_id, &auth.user_hash, &prompt, &meta, &memory,
        state.inference.as_ref(), &audit, &state.pg, state.redis.as_ref(),
    ).await;

    let response_text = match result {
        Ok(r) => r.response.fact_section.as_ref().map(|f| f.summary.clone())
            .or(r.response.explanation.clone())
            .unwrap_or_default(),
        Err(_) => return default_widgets(),
    };

    let upper = response_text.to_uppercase();
    let mut chosen: Vec<String> = KNOWN_WIDGETS.iter()
        .filter(|w| upper.contains(*w))
        .map(|w| w.to_string())
        .collect();

    if chosen.is_empty() {
        chosen = default_widgets();
    }
    chosen.sort();
    chosen.dedup();
    chosen
}

fn default_widgets() -> Vec<String> {
    vec!["POS_GRID".to_string(), "DEBT_LEDGER".to_string()]
}
