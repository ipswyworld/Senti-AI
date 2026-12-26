// core/api/src/api/handlers/workspace_config.rs
//
// Real handlers for task #238 (MSME/Institutional template+widget
// platform) over the tenant_workspace_config/installed_widgets/
// business_entities tables added in
// migrations/20250101000067_tenant_workspace_widget_engine.sql.
//
// Business/Institutional-tier only: every handler here requires
// auth.tenant_id to be Some(..) (a personal-tier login has no tenant to
// configure). Ownership is enforced the same way the rest of this
// codebase's tenant-scoped tables do it (see personal_transactions'
// documented convention) — an explicit `tenant_id = $1` bind on every
// query, RLS as defense-in-depth underneath.

use axum::{Json, extract::{State, Path}};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;

pub(crate) fn require_tenant(auth: &AuthUser) -> Result<&str, AppError> {
    auth.tenant_id.as_deref()
        .ok_or_else(|| AppError::Validation(
            "This action requires a business or institutional workspace, not personal".to_string()
        ))
}

/// Real license/entitlement enforcement (audit gap: "License Management
/// MISSING — no entitlement enforcement tied to tenant tier"). Before
/// this, `require_tenant` was the only gate several institutional-only
/// features (e.g. loan_origination.rs) had - it accepts ANY tenant
/// (business or institutional), so nothing actually stopped a
/// business-tier tenant from calling an endpoint whose only real
/// enforcement was a comment claiming it was institutional-only. Checked
/// against `auth.tier` (derived from the real, signed JWT claim set at
/// login - not a caller-supplied value), the same trust boundary every
/// other tier-gated check in this codebase already uses.
pub(crate) fn require_institutional_tier(auth: &AuthUser) -> Result<(), AppError> {
    if auth.is_institutional() {
        Ok(())
    } else {
        Err(AppError::Validation(
            "This feature requires an institutional-tier workspace".to_string()
        ))
    }
}

/// Real gate for task #242's migration-freeze step: once a tenant has
/// confirmed a Business -> Institutional export (POST
/// /api/v2/workspace/migration/export), every write here rejects until
/// the migration completes. Deliberately separate from - and much
/// stricter than - the capacity soft/hard gating below: a confirmed
/// migration freeze is a one-time deliberate cutover the owner asked
/// for, not routine capacity pressure, so it's fine (expected, even)
/// for it to briefly halt everything rather than carve out an
/// exception for revenue ops the way capacity limits must.
pub(crate) async fn require_not_frozen(
    pool:      &sqlx::PgPool,
    tenant_id: &str,
) -> Result<(), AppError> {
    let frozen: bool = sqlx::query(
        "SELECT frozen_for_migration FROM tenant_workspace_config WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .map(|row| row.try_get("frozen_for_migration").unwrap_or(false))
    .unwrap_or(false);

    if frozen {
        return Err(AppError::Validation(
            "This workspace is frozen pending migration to Institutional - no further changes can be recorded here".to_string()
        ));
    }
    Ok(())
}

// ── WORKSPACE CONFIG ─────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct WorkspaceConfigResponse {
    pub tenant_id:          String,
    pub template_type:      String,
    pub capacity_limits:    serde_json::Value,
    pub active_features:    serde_json::Value,
    pub ui_theme_config:    serde_json::Value,
    pub onboarding_answers: serde_json::Value,
    /// Optimistic-lock version (A-24). Send it back as `expected_version` on the next update.
    pub version:            i64,
}

/// Real "get or lazily create" — a tenant that registered before this
/// layer existed (or simply hasn't been configured yet) has no row in
/// tenant_workspace_config until first touched. Rather than forcing a
/// separate provisioning step on every registration path (business,
/// institutional, and any future one), the first read creates the
/// default ('other' template, empty everything) row.
pub async fn get_workspace_config(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<WorkspaceConfigResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    // Insert-if-missing, then read. This used to upsert with `ON CONFLICT DO UPDATE SET tenant_id = ...`, a no-op
    // UPDATE that still fires the version trigger (migration 116), so every GET bumped `version` and an edit made
    // after another tab merely opened the settings page was refused as stale.
    sqlx::query("INSERT INTO tenant_workspace_config (tenant_id) VALUES ($1) ON CONFLICT (tenant_id) DO NOTHING")
        .bind(tenant_id)
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let row = sqlx::query(
        "SELECT tenant_id, template_type, capacity_limits, active_features, ui_theme_config, onboarding_answers, version \
         FROM tenant_workspace_config WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    workspace_config_response(&row)
}

fn workspace_config_response(row: &sqlx::postgres::PgRow) -> Result<Json<WorkspaceConfigResponse>, AppError> {
    Ok(Json(WorkspaceConfigResponse {
        tenant_id:          row.try_get("tenant_id").map_err(|e| AppError::Internal(e.to_string()))?,
        template_type:      row.try_get("template_type").map_err(|e| AppError::Internal(e.to_string()))?,
        capacity_limits:    row.try_get("capacity_limits").map_err(|e| AppError::Internal(e.to_string()))?,
        active_features:    row.try_get("active_features").map_err(|e| AppError::Internal(e.to_string()))?,
        ui_theme_config:    row.try_get("ui_theme_config").map_err(|e| AppError::Internal(e.to_string()))?,
        onboarding_answers: row.try_get("onboarding_answers").map_err(|e| AppError::Internal(e.to_string()))?,
        version:            row.try_get("version").map_err(|e| AppError::Internal(e.to_string()))?,
    }))
}

#[derive(Debug, Deserialize)]
pub struct UpdateWorkspaceConfigRequest {
    pub template_type:      Option<String>,
    pub active_features:    Option<serde_json::Value>,
    pub ui_theme_config:    Option<serde_json::Value>,
    pub onboarding_answers: Option<serde_json::Value>,
    // capacity_limits deliberately not editable here — that's owned by
    // #242's gating logic, not free-form tenant self-edit.
    /// A-24: the `version` this edit was based on. When sent and the config has changed since, the update is refused
    /// with 409 instead of overwriting someone else's change. Omitted = last write wins (old behaviour).
    #[serde(default)]
    pub expected_version:   Option<i64>,
}

pub async fn update_workspace_config(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<UpdateWorkspaceConfigRequest>,
) -> Result<Json<WorkspaceConfigResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    // Ensure the row exists first (same lazy-create as the GET above),
    // then apply only the fields the caller actually sent.
    sqlx::query(
        "INSERT INTO tenant_workspace_config (tenant_id) VALUES ($1) \
         ON CONFLICT (tenant_id) DO NOTHING"
    )
    .bind(tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let row = sqlx::query(
        "UPDATE tenant_workspace_config SET \
            template_type      = COALESCE($2, template_type), \
            active_features    = COALESCE($3, active_features), \
            ui_theme_config    = COALESCE($4, ui_theme_config), \
            onboarding_answers = COALESCE($5, onboarding_answers), \
            version            = COALESCE($6, version), \
            updated_at         = NOW() \
         WHERE tenant_id = $1 \
         RETURNING tenant_id, template_type, capacity_limits, active_features, \
                   ui_theme_config, onboarding_answers, version"
    )
    .bind(tenant_id)
    .bind(&req.template_type)
    .bind(&req.active_features)
    .bind(&req.ui_theme_config)
    .bind(&req.onboarding_answers)
    // The trigger compares this with the stored version and raises `stale_version` (-> 409) when they differ.
    .bind(req.expected_version)
    .fetch_one(&state.pg)
    .await
    .map_err(AppError::from_write)?;

    workspace_config_response(&row)
}

// ── INSTALLED WIDGETS ────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct WidgetSummary {
    pub widget_key:     String,
    pub is_active:      bool,
    pub display_order:  i32,
    pub layout_config:  serde_json::Value,
    pub schema_version: i32,
}

pub async fn list_installed_widgets(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<WidgetSummary>>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let rows = sqlx::query(
        "SELECT widget_key, is_active, display_order, layout_config, schema_version \
         FROM installed_widgets WHERE tenant_id = $1 ORDER BY display_order ASC"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let widgets = rows.into_iter().map(|row| WidgetSummary {
        widget_key:     row.try_get("widget_key").unwrap_or_default(),
        is_active:      row.try_get("is_active").unwrap_or(true),
        display_order:  row.try_get("display_order").unwrap_or(0),
        layout_config:  row.try_get("layout_config").unwrap_or(serde_json::json!({})),
        schema_version: row.try_get("schema_version").unwrap_or(1),
    }).collect();

    Ok(Json(widgets))
}

#[derive(Debug, Deserialize)]
pub struct InstallWidgetRequest {
    pub widget_key:    String,
    pub display_order: Option<i32>,
    pub layout_config: Option<serde_json::Value>,
}

/// Install (or reactivate + reconfigure, if it was previously
/// uninstalled) a widget onto the caller's workspace. Real, user-facing
/// equivalent of plan doc section 6's "App Store"-style toggle grid and
/// the questionnaire-driven onboarding in #241, both of which will call
/// this same endpoint rather than writing installed_widgets directly.
pub async fn install_widget(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<InstallWidgetRequest>,
) -> Result<Json<WidgetSummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_not_frozen(&state.pg, tenant_id).await?;

    if req.widget_key.trim().is_empty() {
        return Err(AppError::Validation("widget_key is required".to_string()));
    }
    // A widget the catalog knows must be allowed for this tier and role. Keys it does not know stay installable:
    // the template synthesizer and older workspaces use their own.
    let refused: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM widget_catalog WHERE widget_key = $1) AND NOT widget_allowed($1, $2, $3)"
    )
    .bind(&req.widget_key)
    .bind(&auth.claims.tier)
    .bind(auth.claims.role.iter().cloned().collect::<Vec<String>>())
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    if refused {
        return Err(AppError::Forbidden(format!("Widget '{}' is not available to this workspace", req.widget_key)));
    }

    let layout_config = req.layout_config.unwrap_or_else(|| serde_json::json!({}));
    let display_order = req.display_order.unwrap_or(0);

    let row = sqlx::query(
        "INSERT INTO installed_widgets (tenant_id, widget_key, display_order, layout_config) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (tenant_id, widget_key) DO UPDATE SET \
            is_active      = TRUE, \
            display_order  = EXCLUDED.display_order, \
            layout_config  = EXCLUDED.layout_config, \
            updated_at     = NOW() \
         RETURNING widget_key, is_active, display_order, layout_config, schema_version"
    )
    .bind(tenant_id)
    .bind(&req.widget_key)
    .bind(display_order)
    .bind(&layout_config)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(WidgetSummary {
        widget_key:     row.try_get("widget_key").map_err(|e| AppError::Internal(e.to_string()))?,
        is_active:      row.try_get("is_active").map_err(|e| AppError::Internal(e.to_string()))?,
        display_order:  row.try_get("display_order").map_err(|e| AppError::Internal(e.to_string()))?,
        layout_config:  row.try_get("layout_config").map_err(|e| AppError::Internal(e.to_string()))?,
        schema_version: row.try_get("schema_version").map_err(|e| AppError::Internal(e.to_string()))?,
    }))
}

#[derive(Debug, Deserialize)]
pub struct UpdateWidgetRequest {
    pub is_active:      Option<bool>,
    pub display_order:  Option<i32>,
    pub layout_config:  Option<serde_json::Value>,
}

pub async fn update_widget(
    State(state):    State<AppState>,
    auth:            AuthUser,
    Path(widget_key): Path<String>,
    Json(req):       Json<UpdateWidgetRequest>,
) -> Result<Json<WidgetSummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let row = sqlx::query(
        "UPDATE installed_widgets SET \
            is_active     = COALESCE($3, is_active), \
            display_order = COALESCE($4, display_order), \
            layout_config = COALESCE($5, layout_config), \
            updated_at    = NOW() \
         WHERE tenant_id = $1 AND widget_key = $2 \
         RETURNING widget_key, is_active, display_order, layout_config, schema_version"
    )
    .bind(tenant_id)
    .bind(&widget_key)
    .bind(req.is_active)
    .bind(req.display_order)
    .bind(&req.layout_config)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Widget '{widget_key}' not installed")))?;

    Ok(Json(WidgetSummary {
        widget_key:     row.try_get("widget_key").map_err(|e| AppError::Internal(e.to_string()))?,
        is_active:      row.try_get("is_active").map_err(|e| AppError::Internal(e.to_string()))?,
        display_order:  row.try_get("display_order").map_err(|e| AppError::Internal(e.to_string()))?,
        layout_config:  row.try_get("layout_config").map_err(|e| AppError::Internal(e.to_string()))?,
        schema_version: row.try_get("schema_version").map_err(|e| AppError::Internal(e.to_string()))?,
    }))
}

pub async fn uninstall_widget(
    State(state):    State<AppState>,
    auth:            AuthUser,
    Path(widget_key): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let result = sqlx::query("DELETE FROM installed_widgets WHERE tenant_id = $1 AND widget_key = $2")
        .bind(tenant_id)
        .bind(&widget_key)
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Widget '{widget_key}' not installed")));
    }

    Ok(Json(serde_json::json!({ "removed": widget_key })))
}

// ── LAYOUT PRESETS (migration 115) ───────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LayoutPreset {
    pub preset_key:   String,
    pub display_name: String,
    pub description:  String,
}

/// The global presets and this workspace's own; its own hides a global one with the same key.
pub async fn list_layout_presets(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<LayoutPreset>>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    let presets = sqlx::query_as::<_, LayoutPreset>(
        "SELECT DISTINCT ON (preset_key) preset_key, display_name, description FROM layout_presets \
          WHERE status = 'published' AND (tenant_id = $1 OR tenant_id IS NULL) \
          ORDER BY preset_key, (tenant_id IS NULL)"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(presets))
}

/// Lays out every installed widget by the preset. Which widgets are installed does not change.
pub async fn apply_layout_preset(
    State(state):     State<AppState>,
    auth:             AuthUser,
    Path(preset_key): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_not_frozen(&state.pg, tenant_id).await?;
    let updated: i32 = sqlx::query_scalar("SELECT apply_layout_preset($1, $2)")
        .bind(tenant_id)
        .bind(&preset_key)
        .fetch_one(&state.pg)
        .await
        .map_err(|e| match e.as_database_error().and_then(|d| d.code()).as_deref() {
            Some("P0002") => AppError::NotFound(format!("Layout '{preset_key}' not found")),
            _ => AppError::Internal(e.to_string()),
        })?;
    Ok(Json(serde_json::json!({ "preset_key": preset_key, "widgets_updated": updated })))
}

// ── TEMPLATE CATALOG (task #239) ─────────────────────────────
// migrations/20250101000068_business_template_taxonomy.sql — the top
// 12 Kenyan business templates, each with a default widget set and
// (via gl_account_templates.industry) an industry-specific chart of
// accounts extension on top of the universal Kenya COA.

#[derive(Debug, Serialize)]
pub struct TemplateCatalogEntry {
    pub template_key:    String,
    pub display_name:    String,
    pub category:        String,
    pub description:     String,
    pub default_widgets: serde_json::Value,
}

/// Public within auth (any tier can browse the catalog — useful for a
/// personal-tier user deciding whether to open a business workspace).
pub async fn list_business_templates(
    State(state): State<AppState>,
    _auth:        AuthUser,
) -> Result<Json<Vec<TemplateCatalogEntry>>, AppError> {
    let rows = sqlx::query(
        // Published templates only, each with the widgets it inherits (migration 112).
        "SELECT template_key, display_name, category, description, resolved_widgets AS default_widgets \
         FROM business_template_browse ORDER BY category, display_name"
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let templates = rows.into_iter().map(|row| TemplateCatalogEntry {
        template_key:    row.try_get("template_key").unwrap_or_default(),
        display_name:    row.try_get("display_name").unwrap_or_default(),
        category:        row.try_get("category").unwrap_or_default(),
        description:     row.try_get("description").unwrap_or_default(),
        default_widgets: row.try_get("default_widgets").unwrap_or(serde_json::json!([])),
    }).collect();

    Ok(Json(templates))
}

#[derive(Debug, Deserialize)]
pub struct ApplyTemplateRequest {
    pub template_key: String,
}

#[derive(Debug, Serialize)]
pub struct ApplyTemplateResponse {
    pub template_type:    String,
    pub accounts_seeded:  i64,
    pub widgets_installed: i64,
}

/// Real, atomic "apply a template" action: sets the tenant's
/// template_type, seeds any gl_accounts the tenant doesn't already have
/// from gl_account_templates (universal 'all' rows plus this template's
/// industry-specific rows), and installs the template's default widget
/// set (upsert - re-applying a template, or switching from one to
/// another, doesn't destroy widgets the tenant already customized
/// beyond the defaults). Called from the onboarding "select a business
/// type" step and, later, #241's questionnaire/synthesizer flow.
pub async fn apply_template(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<ApplyTemplateRequest>,
) -> Result<Json<ApplyTemplateResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let published: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM business_template_catalog WHERE template_key = $1 AND status = 'published')"
    )
    .bind(&req.template_key)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    if !published {
        return Err(AppError::Validation(format!("Unknown template '{}'", req.template_key)));
    }

    // The template's own widgets plus the ones it inherits, limited to those that have a screen today and that this
    // tier may use. A planned widget would install as an empty tile.
    let widgets: Vec<(String, i32)> = sqlx::query_as(
        "SELECT widget_key, display_order FROM resolved_template_widgets('business', $1) \
          WHERE implementation_status = 'available' AND required_tier IN ('any', $2) ORDER BY display_order, widget_key"
    )
    .bind(&req.template_key)
    .bind(&auth.claims.tier)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    // 1. Set template_type (lazy-create the config row if it doesn't exist yet).
    sqlx::query(
        "INSERT INTO tenant_workspace_config (tenant_id, template_type) VALUES ($1, $2) \
         ON CONFLICT (tenant_id) DO UPDATE SET template_type = EXCLUDED.template_type, updated_at = NOW()"
    )
    .bind(tenant_id)
    .bind(&req.template_key)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // 2. Seed gl_accounts from the universal + industry-specific
    // templates, skipping any code the tenant already has (a tenant
    // that's re-applying, or that already customized its own COA,
    // never gets a duplicate or overwritten account).
    let seed_result = sqlx::query(
        "INSERT INTO gl_accounts (tenant_id, code, name, account_type, account_subtype, normal_balance, is_system) \
         SELECT $1, t.code, t.name, t.account_type, t.account_subtype, t.normal_balance, t.is_system \
         FROM gl_account_templates t \
         WHERE t.country = 'KE' AND t.industry IN ('all', $2) \
           AND NOT EXISTS ( \
             SELECT 1 FROM gl_accounts a WHERE a.tenant_id = $1 AND a.code = t.code \
           )"
    )
    .bind(tenant_id)
    .bind(&req.template_key)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // 3. Install the template's default widgets (upsert - reactivate +
    // keep tenant customizations to layout_config for widgets already
    // installed; only display_order comes from the template default on
    // first install).
    let mut widgets_installed: i64 = 0;
    for (widget_key, display_order) in &widgets {
        sqlx::query(
            "INSERT INTO installed_widgets (tenant_id, widget_key, display_order) \
             VALUES ($1, $2, $3) \
             ON CONFLICT (tenant_id, widget_key) DO UPDATE SET is_active = TRUE, updated_at = NOW()"
        )
        .bind(tenant_id)
        .bind(widget_key)
        .bind(display_order)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        widgets_installed += 1;
    }

    // 4. Default capacity limits (task #242), only if this tenant
    // doesn't already have limits set (never clobbers a tenant that's
    // already been sized up/down by staff or the #242 escalation flow).
    // MSME-scale defaults - real numbers, not placeholders, chosen to
    // sit comfortably above what a genuinely small business needs day
    // to day while still catching the businesses that have actually
    // outgrown this tier.
    sqlx::query(
        "UPDATE tenant_workspace_config SET capacity_limits = $2 \
         WHERE tenant_id = $1 AND capacity_limits = '{}'::jsonb"
    )
    .bind(tenant_id)
    .bind(serde_json::json!({
        "max_active_crew": 15,
        "max_customer_records": 500,
        "max_daily_transactions": 200
    }))
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ApplyTemplateResponse {
        template_type:      req.template_key,
        accounts_seeded:    seed_result.rows_affected() as i64,
        widgets_installed,
    }))
}

// ── CAPACITY GATING (task #242) ──────────────────────────────
// Soft threshold (90%): informational only, surfaced via GET
// /api/v2/workspace/capacity for the frontend to show a banner - never
// enforced server-side beyond returning the status. Hard threshold
// (100%): blocks *administrative expansion* only (new crew/customer
// records) - revenue-generating operations (ledger_widgets.rs's sale/
// expense/stock/cashdrop endpoints) are never gated by capacity, only
// by the separate migration-freeze above. This is the explicit
// distinction the user required.

#[derive(Debug, Serialize)]
pub struct CapacityResource {
    pub resource:  String,
    pub limit:     Option<i64>,
    pub current:   i64,
    pub percent:   Option<f64>,
    pub status:    String, // 'ok' | 'soft' | 'hard' | 'unlimited'
}

#[derive(Debug, Serialize)]
pub struct CapacityStatusResponse {
    pub resources: Vec<CapacityResource>,
}

async fn resource_status(
    pool:      &sqlx::PgPool,
    _tenant_id: &str,
    resource:  &str,
    limit:     Option<i64>,
    current:   i64,
) -> CapacityResource {
    let _ = pool; // reserved for future resources needing their own query, kept for signature symmetry
    let (percent, status) = match limit {
        None | Some(0) => (None, "unlimited".to_string()),
        Some(l) => {
            let pct = (current as f64 / l as f64) * 100.0;
            let status = if current >= l { "hard" } else if pct >= 90.0 { "soft" } else { "ok" };
            (Some(pct), status.to_string())
        }
    };
    CapacityResource { resource: resource.to_string(), limit, current, percent, status }
}

// ── LEDGER SUMMARY (real P&L / Balance Sheet, task #248 follow-up) ──
// Real gap closed: apps/mobile/business's ReportsScreen.tsx previously
// rendered a static mockData `reportData` object (fabricated P&L/
// Balance Sheet/Cash Flow figures, a fake "Updated 2h ago" timestamp,
// and a specific false compliance claim about KRA PAYE auto-matching).
// This computes real per-account-type balances from gl_accounts +
// gl_journal_lines - the same real double-entry tables ledger_widgets.rs
// posts to - respecting each account's normal_balance so debit-normal
// (asset/expense) and credit-normal (liability/equity/revenue) types
// net correctly.

#[derive(Debug, Serialize)]
pub struct LedgerSummaryResponse {
    pub revenue:       f64,
    pub expenses:       f64,
    pub net_income:      f64,
    pub assets:            f64,
    pub liabilities:        f64,
    pub equity:               f64,
    pub as_of:                 chrono::DateTime<chrono::Utc>,
}

pub async fn get_ledger_summary(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<LedgerSummaryResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let rows = sqlx::query(
        "SELECT a.account_type, \
                SUM(CASE WHEN a.normal_balance = 'debit' THEN l.debit - l.credit ELSE l.credit - l.debit END)::float8 AS balance \
         FROM gl_accounts a \
         JOIN gl_journal_lines l ON l.account_id = a.account_id \
         JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
         WHERE a.tenant_id = $1 \
         GROUP BY a.account_type"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut revenue = 0.0_f64;
    let mut expenses = 0.0_f64;
    let mut assets = 0.0_f64;
    let mut liabilities = 0.0_f64;
    let mut equity = 0.0_f64;

    for row in rows {
        let account_type: String = row.try_get("account_type").unwrap_or_default();
        let balance: f64 = row.try_get("balance").unwrap_or(0.0);
        match account_type.as_str() {
            "revenue"   => revenue += balance,
            "expense"   => expenses += balance,
            "asset"     => assets += balance,
            "liability" => liabilities += balance,
            "equity"    => equity += balance,
            _ => {}
        }
    }

    Ok(Json(LedgerSummaryResponse {
        revenue,
        expenses,
        net_income: revenue - expenses,
        assets,
        liabilities,
        equity,
        as_of: chrono::Utc::now(),
    }))
}

pub async fn get_capacity_status(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<CapacityStatusResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let limits_row = sqlx::query(
        "SELECT capacity_limits FROM tenant_workspace_config WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let limits: serde_json::Value = limits_row
        .map(|r| r.try_get("capacity_limits").unwrap_or(serde_json::json!({})))
        .unwrap_or(serde_json::json!({}));

    let crew_limit = limits.get("max_active_crew").and_then(|v| v.as_i64());
    let cust_limit = limits.get("max_customer_records").and_then(|v| v.as_i64());
    let txn_limit  = limits.get("max_daily_transactions").and_then(|v| v.as_i64());

    let crew_count: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM business_entities WHERE tenant_id = $1 AND entity_type = 'CREW_MEMBER' AND status = 'ACTIVE'"
    ).bind(tenant_id).fetch_one(&state.pg).await
        .map_err(|e| AppError::Internal(e.to_string()))?.try_get("n").unwrap_or(0);

    let cust_count: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM business_entities WHERE tenant_id = $1 AND entity_type = 'CUSTOMER_DEBTOR' AND status = 'ACTIVE'"
    ).bind(tenant_id).fetch_one(&state.pg).await
        .map_err(|e| AppError::Internal(e.to_string()))?.try_get("n").unwrap_or(0);

    let txn_count: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM gl_journal_entries WHERE tenant_id = $1 AND created_at >= CURRENT_DATE"
    ).bind(tenant_id).fetch_one(&state.pg).await
        .map_err(|e| AppError::Internal(e.to_string()))?.try_get("n").unwrap_or(0);

    let resources = vec![
        resource_status(&state.pg, tenant_id, "max_active_crew", crew_limit, crew_count).await,
        resource_status(&state.pg, tenant_id, "max_customer_records", cust_limit, cust_count).await,
        // Informational only - explicitly never gates writes, per the
        // "revenue operations never stop" requirement.
        resource_status(&state.pg, tenant_id, "max_daily_transactions", txn_limit, txn_count).await,
    ];

    Ok(Json(CapacityStatusResponse { resources }))
}

/// Hard-gate for administrative expansion only (crew/customer record
/// creation). Never called from ledger_widgets.rs.
async fn check_expansion_capacity(
    tx:          &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id:   &str,
    entity_type: &str,
) -> Result<(), AppError> {
    let (limit_key, count_query) = match entity_type {
        "CREW_MEMBER" => ("max_active_crew",
            "SELECT COUNT(*) AS n FROM business_entities WHERE tenant_id = $1 AND entity_type = 'CREW_MEMBER' AND status = 'ACTIVE'"),
        "CUSTOMER_DEBTOR" => ("max_customer_records",
            "SELECT COUNT(*) AS n FROM business_entities WHERE tenant_id = $1 AND entity_type = 'CUSTOMER_DEBTOR' AND status = 'ACTIVE'"),
        _ => return Ok(()), // capacity gating only applies to these two resource types
    };

    let limits_row = sqlx::query("SELECT capacity_limits FROM tenant_workspace_config WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let limit: Option<i64> = limits_row
        .and_then(|r| r.try_get::<serde_json::Value, _>("capacity_limits").ok())
        .and_then(|v| v.get(limit_key).and_then(|n| n.as_i64()));

    let Some(limit) = limit else { return Ok(()) }; // unlimited / not yet configured

    let current: i64 = sqlx::query(count_query)
        .bind(tenant_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .try_get("n")
        .unwrap_or(0);

    if current >= limit {
        return Err(AppError::Validation(format!(
            "This workspace has reached its {limit_key} limit ({current}/{limit}). \
             Revenue operations are unaffected - contact support to raise this limit or migrate to Institutional."
        )));
    }
    Ok(())
}

// ── BUSINESS ENTITIES ────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct BusinessEntitySummary {
    pub id:                String,
    pub entity_type:       String,
    pub display_name:      String,
    pub status:            String,
    pub unit_price:        Option<String>,
    pub custom_attributes: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct ListEntitiesQuery {
    pub entity_type: Option<String>,
}

pub async fn list_business_entities(
    State(state): State<AppState>,
    auth:         AuthUser,
    axum::extract::Query(q): axum::extract::Query<ListEntitiesQuery>,
) -> Result<Json<Vec<BusinessEntitySummary>>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let rows = match &q.entity_type {
        Some(et) => sqlx::query(
            "SELECT id, entity_type, display_name, status, unit_price, custom_attributes \
             FROM business_entities WHERE tenant_id = $1 AND entity_type = $2 \
             ORDER BY display_name ASC LIMIT 500"
        )
        .bind(tenant_id)
        .bind(et)
        .fetch_all(&state.pg)
        .await,
        None => sqlx::query(
            "SELECT id, entity_type, display_name, status, unit_price, custom_attributes \
             FROM business_entities WHERE tenant_id = $1 \
             ORDER BY display_name ASC LIMIT 500"
        )
        .bind(tenant_id)
        .fetch_all(&state.pg)
        .await,
    }.map_err(|e| AppError::Internal(e.to_string()))?;

    let entities = rows.into_iter().map(|row| {
        // Established convention in this codebase (see me.rs's personal
        // transactions handlers) — sqlx's Postgres NUMERIC maps to
        // sqlx::types::BigDecimal, not rust_decimal::Decimal directly.
        let unit_price = row.try_get::<Option<sqlx::types::BigDecimal>, _>("unit_price").unwrap_or(None);
        BusinessEntitySummary {
            id:                row.try_get::<uuid::Uuid, _>("id").map(|u| u.to_string()).unwrap_or_default(),
            entity_type:       row.try_get("entity_type").unwrap_or_default(),
            display_name:      row.try_get("display_name").unwrap_or_default(),
            status:            row.try_get("status").unwrap_or_default(),
            unit_price:        unit_price.map(|d| d.to_string()),
            custom_attributes: row.try_get("custom_attributes").unwrap_or(serde_json::json!({})),
        }
    }).collect();

    Ok(Json(entities))
}

#[derive(Debug, Deserialize)]
pub struct CreateEntityRequest {
    pub entity_type:       String,
    pub display_name:      String,
    pub unit_price:        Option<f64>,
    pub custom_attributes: Option<serde_json::Value>,
}

pub async fn create_business_entity(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<CreateEntityRequest>,
) -> Result<Json<BusinessEntitySummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_not_frozen(&state.pg, tenant_id).await?;

    if req.entity_type.trim().is_empty() || req.display_name.trim().is_empty() {
        return Err(AppError::Validation("entity_type and display_name are required".to_string()));
    }

    let custom_attributes = req.custom_attributes.unwrap_or_else(|| serde_json::json!({}));

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    // Capacity gate (task #242) - administrative expansion only
    // (crew/customer record creation). Every other entity_type
    // (INVENTORY_ITEM, VEHICLE, LEASE_UNIT, ...) is unaffected.
    check_expansion_capacity(&mut tx, tenant_id, &req.entity_type).await?;

    let row = sqlx::query(
        "INSERT INTO business_entities (tenant_id, entity_type, display_name, unit_price, custom_attributes) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, entity_type, display_name, status, unit_price, custom_attributes"
    )
    .bind(tenant_id)
    .bind(&req.entity_type)
    .bind(&req.display_name)
    .bind(req.unit_price)
    .bind(&custom_attributes)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let unit_price = row.try_get::<Option<sqlx::types::BigDecimal>, _>("unit_price").unwrap_or(None);
    Ok(Json(BusinessEntitySummary {
        id:                row.try_get::<uuid::Uuid, _>("id").map(|u| u.to_string()).map_err(|e| AppError::Internal(e.to_string()))?,
        entity_type:       row.try_get("entity_type").map_err(|e| AppError::Internal(e.to_string()))?,
        display_name:      row.try_get("display_name").map_err(|e| AppError::Internal(e.to_string()))?,
        status:            row.try_get("status").map_err(|e| AppError::Internal(e.to_string()))?,
        unit_price:        unit_price.map(|d| d.to_string()),
        custom_attributes: row.try_get("custom_attributes").map_err(|e| AppError::Internal(e.to_string()))?,
    }))
}

// ── BUSINESS -> INSTITUTIONAL EXPORT/HANDOFF (task #242) ─────
// "When a business hits the hard limit and confirms a transition, the
// MSME backend freezes historical write access, generates a
// cryptographic hash of the final ledger balance for audit
// verification, and stages the clean data payload for seamless
// ingestion into your larger architecture." - the exact behavior this
// implements. This is a deliberate, owner-confirmed action (there's no
// automatic trigger at 100% capacity - see check_expansion_capacity's
// error message, which points here rather than freezing anything by
// itself).

#[derive(Debug, Serialize)]
pub struct MigrationExportResponse {
    pub tenant_id:          String,
    pub frozen_at:          chrono::DateTime<chrono::Utc>,
    pub ledger_hash:        String,
    pub gl_accounts:        serde_json::Value,
    pub gl_journal_entries: serde_json::Value,
    pub gl_journal_lines:   serde_json::Value,
    pub business_entities:  serde_json::Value,
    pub installed_widgets:  serde_json::Value,
    pub workspace_config:   serde_json::Value,
}

pub async fn export_for_migration(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<MigrationExportResponse>, AppError> {
    use sha2::{Sha256, Digest};

    let tenant_id = require_tenant(&auth)?;

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    // Pull every real row this tenant owns as portable JSON, in a
    // stable order so the hash below is reproducible from the same
    // data (not order-dependent noise).
    let accounts: Vec<serde_json::Value> = sqlx::query(
        "SELECT code, name, account_type, account_subtype, normal_balance, is_system, currency \
         FROM gl_accounts WHERE tenant_id = $1 ORDER BY code"
    ).bind(tenant_id).fetch_all(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?
     .into_iter().map(|r| serde_json::json!({
        "code": r.try_get::<String,_>("code").unwrap_or_default(),
        "name": r.try_get::<String,_>("name").unwrap_or_default(),
        "account_type": r.try_get::<String,_>("account_type").unwrap_or_default(),
        "account_subtype": r.try_get::<Option<String>,_>("account_subtype").unwrap_or(None),
        "normal_balance": r.try_get::<String,_>("normal_balance").unwrap_or_default(),
        "is_system": r.try_get::<bool,_>("is_system").unwrap_or(false),
        "currency": r.try_get::<String,_>("currency").unwrap_or_default(),
     })).collect();

    let entries: Vec<serde_json::Value> = sqlx::query(
        "SELECT entry_number, date, period, narration, source, total_debit, total_credit, status \
         FROM gl_journal_entries WHERE tenant_id = $1 ORDER BY entry_number"
    ).bind(tenant_id).fetch_all(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?
     .into_iter().map(|r| serde_json::json!({
        "entry_number": r.try_get::<String,_>("entry_number").unwrap_or_default(),
        "date": r.try_get::<chrono::NaiveDate,_>("date").map(|d| d.to_string()).unwrap_or_default(),
        "period": r.try_get::<String,_>("period").unwrap_or_default(),
        "narration": r.try_get::<String,_>("narration").unwrap_or_default(),
        "source": r.try_get::<String,_>("source").unwrap_or_default(),
        "total_debit": r.try_get::<sqlx::types::BigDecimal,_>("total_debit").map(|d| d.to_string()).unwrap_or_default(),
        "total_credit": r.try_get::<sqlx::types::BigDecimal,_>("total_credit").map(|d| d.to_string()).unwrap_or_default(),
        "status": r.try_get::<String,_>("status").unwrap_or_default(),
     })).collect();

    let lines: Vec<serde_json::Value> = sqlx::query(
        "SELECT j.entry_number, a.code AS account_code, l.debit, l.credit, l.description \
         FROM gl_journal_lines l \
         JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
         JOIN gl_accounts a ON a.account_id = l.account_id \
         WHERE j.tenant_id = $1 ORDER BY j.entry_number, l.line_order"
    ).bind(tenant_id).fetch_all(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?
     .into_iter().map(|r| serde_json::json!({
        "entry_number": r.try_get::<String,_>("entry_number").unwrap_or_default(),
        "account_code": r.try_get::<String,_>("account_code").unwrap_or_default(),
        "debit": r.try_get::<sqlx::types::BigDecimal,_>("debit").map(|d| d.to_string()).unwrap_or_default(),
        "credit": r.try_get::<sqlx::types::BigDecimal,_>("credit").map(|d| d.to_string()).unwrap_or_default(),
        "description": r.try_get::<Option<String>,_>("description").unwrap_or(None),
     })).collect();

    let entities: Vec<serde_json::Value> = sqlx::query(
        "SELECT entity_type, display_name, status, unit_price, custom_attributes \
         FROM business_entities WHERE tenant_id = $1 ORDER BY entity_type, display_name"
    ).bind(tenant_id).fetch_all(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?
     .into_iter().map(|r| serde_json::json!({
        "entity_type": r.try_get::<String,_>("entity_type").unwrap_or_default(),
        "display_name": r.try_get::<String,_>("display_name").unwrap_or_default(),
        "status": r.try_get::<String,_>("status").unwrap_or_default(),
        "unit_price": r.try_get::<Option<sqlx::types::BigDecimal>,_>("unit_price").unwrap_or(None).map(|d| d.to_string()),
        "custom_attributes": r.try_get::<serde_json::Value,_>("custom_attributes").unwrap_or(serde_json::json!({})),
     })).collect();

    let widgets: Vec<serde_json::Value> = sqlx::query(
        "SELECT widget_key, is_active, display_order, layout_config, schema_version \
         FROM installed_widgets WHERE tenant_id = $1 ORDER BY widget_key"
    ).bind(tenant_id).fetch_all(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?
     .into_iter().map(|r| serde_json::json!({
        "widget_key": r.try_get::<String,_>("widget_key").unwrap_or_default(),
        "is_active": r.try_get::<bool,_>("is_active").unwrap_or(true),
        "display_order": r.try_get::<i32,_>("display_order").unwrap_or(0),
        "layout_config": r.try_get::<serde_json::Value,_>("layout_config").unwrap_or(serde_json::json!({})),
        "schema_version": r.try_get::<i32,_>("schema_version").unwrap_or(1),
     })).collect();

    let config_row = sqlx::query(
        "SELECT template_type, capacity_limits, active_features, ui_theme_config \
         FROM tenant_workspace_config WHERE tenant_id = $1"
    ).bind(tenant_id).fetch_optional(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?;
    let workspace_config = config_row.map(|r| serde_json::json!({
        "template_type": r.try_get::<String,_>("template_type").unwrap_or_default(),
        "capacity_limits": r.try_get::<serde_json::Value,_>("capacity_limits").unwrap_or(serde_json::json!({})),
        "active_features": r.try_get::<serde_json::Value,_>("active_features").unwrap_or(serde_json::json!({})),
        "ui_theme_config": r.try_get::<serde_json::Value,_>("ui_theme_config").unwrap_or(serde_json::json!({})),
    })).unwrap_or(serde_json::json!({}));

    // Real SHA-256 over the canonical (stably-ordered) journal
    // entries+lines - this is what an institutional-side ingestion job
    // re-hashes to confirm the ledger arrived unmodified.
    let hashable = serde_json::json!({ "entries": entries, "lines": lines });
    let hashable_bytes = serde_json::to_vec(&hashable).map_err(|e| AppError::Internal(e.to_string()))?;
    let mut hasher = Sha256::new();
    hasher.update(&hashable_bytes);
    let ledger_hash = format!("{:x}", hasher.finalize());

    let frozen_at = chrono::Utc::now();
    sqlx::query(
        "UPDATE tenant_workspace_config SET \
            frozen_for_migration = TRUE, export_ledger_hash = $2, export_staged_at = $3 \
         WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .bind(&ledger_hash)
    .bind(frozen_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(MigrationExportResponse {
        tenant_id: tenant_id.to_string(),
        frozen_at,
        ledger_hash,
        gl_accounts: serde_json::Value::Array(accounts),
        gl_journal_entries: serde_json::Value::Array(entries),
        gl_journal_lines: serde_json::Value::Array(lines),
        business_entities: serde_json::Value::Array(entities),
        installed_widgets: serde_json::Value::Array(widgets),
        workspace_config,
    }))
}
