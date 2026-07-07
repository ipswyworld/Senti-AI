// core/api/src/api/workspace.rs
// Layer 1: Adaptive Workspace — assembles UI composition per identity

use axum::{extract::{Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;
use crate::AppState;
use sqlx::Row;

#[derive(Deserialize)]
pub struct ComposeQuery {
    pub user_id: Uuid,
}

/// GET /api/v2/workspace/compose
/// Reads identity -> role(s) -> default_template -> active context, resolves template inheritance,
/// and returns the assembled workspace: components, nav sections, and capabilities.
pub async fn compose_workspace(
    State(state): State<AppState>,
    Query(q):  Query<ComposeQuery>,
) -> impl IntoResponse {
    let db = &state.pg;

    // 1. Resolve the member's roles and default templates
    let roles_rows = sqlx::query(
        r#"SELECT pr.role_key, pr.category, pr.default_template FROM team_role_assignments tra
           JOIN platform_roles pr ON pr.role_id = tra.role_id
           WHERE tra.user_id = $1 AND tra.is_active = TRUE"#,
    )
    .bind(q.user_id)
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
    .bind(q.user_id)
    .fetch_optional(db)
    .await
    .unwrap_or(None);

    let display_name = member_row.as_ref().and_then(|r| r.try_get::<String, _>("display_name").ok());
    let department = member_row.as_ref().and_then(|r| r.try_get::<String, _>("department").ok());

    let mut all_components: Vec<String> = vec![];
    let mut all_nav:        Vec<String> = vec![];
    let mut all_caps:       Vec<String> = vec![];
    let mut resolved_templates = HashSet::new();

    // 2. Traversal and resolution of template inheritance hierarchies
    for r in &roles {
        let mut current_template_key = r.2.clone();
        let mut depth = 0;

        while !current_template_key.is_empty() && depth < 6 {
            if resolved_templates.contains(&current_template_key) {
                break; // Prevent circular inheritance references
            }
            resolved_templates.insert(current_template_key.clone());

            let template_row = sqlx::query(
                r#"SELECT parent_template_key, components, nav_sections, capabilities
                   FROM workspace_templates
                   WHERE template_key = $1 AND is_active = TRUE"#,
            )
            .bind(&current_template_key)
            .fetch_optional(db)
            .await
            .unwrap_or(None);

            if let Some(row) = template_row {
                let comps: Vec<String> = row.try_get("components").unwrap_or_default();
                let navs: Vec<String> = row.try_get("nav_sections").unwrap_or_default();
                let caps: Vec<String> = row.try_get("capabilities").unwrap_or_default();

                all_components.extend(comps);
                all_nav.extend(navs);
                all_caps.extend(caps);

                current_template_key = row.try_get::<Option<String>, _>("parent_template_key").unwrap_or_default().unwrap_or_default();
            } else {
                break;
            }
            depth += 1;
        }
    }

    // 3. Fallback to default template if no roles resolved any templates
    if resolved_templates.is_empty() {
        let default_row = sqlx::query(
            r#"SELECT components, nav_sections, capabilities
               FROM workspace_templates
               WHERE template_key = 'default' AND is_active = TRUE"#,
        )
        .fetch_optional(db)
        .await
        .unwrap_or(None);

        if let Some(row) = default_row {
            let comps: Vec<String> = row.try_get("components").unwrap_or_default();
            let navs: Vec<String> = row.try_get("nav_sections").unwrap_or_default();
            let caps: Vec<String> = row.try_get("capabilities").unwrap_or_default();

            all_components.extend(comps);
            all_nav.extend(navs);
            all_caps.extend(caps);
        }
    }

    all_components.sort(); all_components.dedup();
    all_nav.sort();        all_nav.dedup();
    all_caps.sort();       all_caps.dedup();

    // 4. Contextual overlay — active incidents bump the incidents widget to top
    let active_incidents: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM incidents WHERE status IN ('open','acknowledged','investigating')"
    ).fetch_one(db).await.unwrap_or(0);

    let mut priority_boost = vec![];
    if active_incidents > 0 && !all_components.contains(&"incidents_widget".to_string()) {
        priority_boost.push("incidents_widget");
    }

    (StatusCode::OK, Json(json!({
        "user_id":        q.user_id,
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
