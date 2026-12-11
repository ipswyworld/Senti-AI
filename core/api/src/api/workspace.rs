// core/api/src/api/workspace.rs
// Layer 1: Adaptive Workspace — assembles UI composition per identity

use axum::{extract::{Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;
use crate::AppState;
use sqlx::Row;

#[derive(Deserialize)]
pub struct ComposeQuery {
    /// Whose workspace to compose. Defaults to the caller; only staff may name someone else (A-60).
    pub user_id: Option<Uuid>,
}

/// GET /api/v2/workspace/compose
/// Reads identity -> role(s) -> default_template -> active context, resolves template inheritance,
/// and returns the assembled workspace: components, nav sections, and capabilities.
pub async fn compose_workspace(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    Query(q):  Query<ComposeQuery>,
) -> impl IntoResponse {
    let db = &state.pg;

    // A-60: this took `user_id` from the query string with no identity check, so any logged-in user could read
    // anyone's role assignments, department and team. The caller now composes their own workspace; staff (the
    // Control Centre) may still name another user to preview theirs.
    let own_id = Uuid::parse_str(&claims.sub).ok();
    let user_id = match (q.user_id, own_id) {
        (Some(asked), Some(own)) if asked == own => asked,
        (Some(asked), _) if claims.tier == "staff" => asked,
        (Some(_), _) => {
            return (StatusCode::FORBIDDEN, Json(json!({ "error": "you can only compose your own workspace" }))).into_response();
        }
        (None, Some(own)) => own,
        (None, None) => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "error": "user_id is required for this account" }))).into_response();
        }
    };

    // 1. Resolve the member's roles and default templates
    let roles_rows = sqlx::query(
        r#"SELECT pr.role_key, pr.category, pr.default_template FROM team_role_assignments tra
           JOIN platform_roles pr ON pr.role_id = tra.role_id
           WHERE tra.user_id = $1 AND tra.is_active = TRUE"#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
    .unwrap_or_default();

    let roles: Vec<(String, String, String)> = roles_rows
        .iter()
        .map(|row| {
            (
                row.try_get::<String, _>("role_key").unwrap_or_default(),
                row.try_get::<String, _>("category").unwrap_or_default(),
                row.try_get::<String, _>("default_template").unwrap_or_default(),
            )
        })
        .collect();

    let member_row = sqlx::query(
        "SELECT department, team, display_name FROM team_members WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(db)
    .await
    .unwrap_or(None);

    let display_name = member_row.as_ref().and_then(|r| r.try_get::<String, _>("display_name").ok());
    let department = member_row.as_ref().and_then(|r| r.try_get::<String, _>("department").ok());

    let mut all_components: Vec<String> = vec![];
    let mut all_nav:        Vec<String> = vec![];
    let mut all_caps:       Vec<String> = vec![];
    let mut resolved_templates = HashSet::new();

    // 2. Traversal and resolution of template inheritance hierarchies.
    // Previously issued one query per inheritance level per role (up to depth 6, N+1 against
    // the request's role count) - workspace_templates is a small, active-only catalog table
    // (roles/templates, not user data), so this now loads it once and walks the chain in memory.
    struct TemplateRow {
        parent_template_key: Option<String>,
        components:          Vec<String>,
        nav_sections:        Vec<String>,
        capabilities:        Vec<String>,
    }
    let template_catalog: HashMap<String, TemplateRow> = sqlx::query(
        r#"SELECT template_key, parent_template_key, components, nav_sections, capabilities
           FROM workspace_templates
           WHERE is_active = TRUE"#,
    )
    .fetch_all(db)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|row| {
        let key: String = row.try_get("template_key").unwrap_or_default();
        (key, TemplateRow {
            parent_template_key: row.try_get::<Option<String>, _>("parent_template_key").unwrap_or_default(),
            components:          row.try_get("components").unwrap_or_default(),
            nav_sections:        row.try_get("nav_sections").unwrap_or_default(),
            capabilities:        row.try_get("capabilities").unwrap_or_default(),
        })
    })
    .collect();

    for r in &roles {
        let mut current_template_key = r.2.clone();
        let mut depth = 0;

        while !current_template_key.is_empty() && depth < 6 {
            if resolved_templates.contains(&current_template_key) {
                break; // Prevent circular inheritance references
            }
            resolved_templates.insert(current_template_key.clone());

            match template_catalog.get(&current_template_key) {
                Some(tmpl) => {
                    all_components.extend(tmpl.components.clone());
                    all_nav.extend(tmpl.nav_sections.clone());
                    all_caps.extend(tmpl.capabilities.clone());
                    current_template_key = tmpl.parent_template_key.clone().unwrap_or_default();
                }
                None => break,
            }
            depth += 1;
        }
    }

    // 3. Fallback to default template if no roles resolved any templates
    if resolved_templates.is_empty() {
        if let Some(tmpl) = template_catalog.get("default") {
            all_components.extend(tmpl.components.clone());
            all_nav.extend(tmpl.nav_sections.clone());
            all_caps.extend(tmpl.capabilities.clone());
        }
    }

    all_components.sort(); all_components.dedup();
    all_nav.sort();        all_nav.dedup();
    all_caps.sort();       all_caps.dedup();

    // 4. Contextual overlay — active incidents bump the incidents widget to top
    // Platform incidents are an operator signal: only staff workspaces get the overlay (A-60).
    let active_incidents: i64 = if claims.tier == "staff" {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM incidents WHERE status IN ('open','acknowledged','investigating')"
        ).fetch_one(db).await.unwrap_or(0)
    } else {
        0
    };

    let mut priority_boost = vec![];
    if active_incidents > 0 && !all_components.contains(&"incidents_widget".to_string()) {
        priority_boost.push("incidents_widget");
    }

    (StatusCode::OK, Json(json!({
        "user_id":        user_id,
        "display_name":   display_name,
        "department":     department,
        "roles":          roles.iter().map(|r| &r.0).collect::<Vec<_>>(),
        "components":     all_components,
        "nav_sections":   all_nav,
        "capabilities":   all_caps,
        "priority_boost": priority_boost,
        "context": {
            "active_incidents": active_incidents,
        }
    }))).into_response()
}
