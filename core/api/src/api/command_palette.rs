// core/api/src/api/command_palette.rs
// Global Command Palette (Cmd+K) — fuzzy search over registered actions + universal search

use axum::{extract::{Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;
use crate::AppState;
use sqlx::Row;

#[derive(Deserialize)]
pub struct PaletteQuery {
    pub q:       String,
    pub user_id: Option<Uuid>,
}

/// GET /api/v2/command-palette/search
/// Returns matching registered actions (navigation/action/search) ranked by
/// keyword match, filtered by user capabilities.
pub async fn palette_search(
    State(state): State<AppState>,
    Query(q):  Query<PaletteQuery>,
) -> impl IntoResponse {
    let db = &state.pg;
    let query_lower = q.q.to_lowercase();

    // 1. Resolve user capabilities from template inheritance if user_id is provided
    let mut capabilities = vec![];
    if let Some(user_id) = q.user_id {
        let roles_rows = sqlx::query(
            r#"SELECT pr.default_template FROM team_role_assignments tra
               JOIN platform_roles pr ON pr.role_id = tra.role_id
               WHERE tra.user_id = $1 AND tra.is_active = TRUE"#,
        )
        .bind(user_id)
        .fetch_all(db)
        .await
        .unwrap_or_default();

        let roles: Vec<String> = roles_rows
            .iter()
            .map(|row| row.try_get::<String, _>("default_template").unwrap_or_default())
            .collect();

        let mut resolved_templates = HashSet::new();
        for r in &roles {
            let mut current_template_key = r.clone();
            let mut depth = 0;

            while !current_template_key.is_empty() && depth < 6 {
                if resolved_templates.contains(&current_template_key) {
                    break;
                }
                resolved_templates.insert(current_template_key.clone());

                let template_row = sqlx::query(
                    r#"SELECT parent_template_key, capabilities
                       FROM workspace_templates
                       WHERE template_key = $1 AND is_active = TRUE"#,
                )
                .bind(&current_template_key)
                .fetch_optional(db)
                .await
                .unwrap_or(None);

                if let Some(row) = template_row {
                    let caps: Vec<String> = row.try_get("capabilities").unwrap_or_default();
                    capabilities.extend(caps);
                    current_template_key = row.try_get::<Option<String>, _>("parent_template_key").unwrap_or_default().unwrap_or_default();
                } else {
                    break;
                }
                depth += 1;
            }
        }
    }

    // 2. Fetch matched actions from database
    let actions_rows = sqlx::query(
        r#"SELECT key, label, category, route, icon, required_capabilities FROM command_palette_actions
           WHERE is_active = TRUE
           AND (label ILIKE $1 OR $2 = ANY(keywords) OR EXISTS (
               SELECT 1 FROM unnest(keywords) kw WHERE kw ILIKE $1
           ))
           ORDER BY (label ILIKE $3) DESC
           LIMIT 8"#,
    )
    .bind(format!("%{}%", query_lower))
    .bind(&query_lower)
    .bind(format!("{}%", query_lower))
    .fetch_all(db)
    .await
    .unwrap_or_default();

    // 3. Filter actions against capabilities list
    let filtered_actions = actions_rows
        .into_iter()
        .filter(|row| {
            let req_caps: Vec<String> = row.try_get("required_capabilities").unwrap_or_default();
            if req_caps.is_empty() {
                true
            } else {
                req_caps.iter().all(|req_cap| capabilities.contains(req_cap))
            }
        })
        .map(|row| json!({
            "key": row.try_get::<String, _>("key").unwrap_or_default(),
            "label": row.try_get::<String, _>("label").unwrap_or_default(),
            "category": row.try_get::<String, _>("category").unwrap_or_default(),
            "route": row.try_get::<Option<String>, _>("route").unwrap_or_default(),
            "icon": row.try_get::<Option<String>, _>("icon").unwrap_or_default(),
        }))
        .collect::<Vec<_>>();

    // 4. Run universal search across multiple database entities
    let entities = if query_lower.len() >= 3 {
        universal_search_internal(db, &query_lower).await
    } else {
        vec![]
    };

    (StatusCode::OK, Json(json!({
        "actions": filtered_actions,
        "entities": entities,
    }))).into_response()
}

/// Universal Search — searches across tenants, employees, tickets, knowledge hub,
/// decisions, and agents in one query.
async fn universal_search_internal(db: &sqlx::PgPool, q: &str) -> Vec<serde_json::Value> {
    let pattern = format!("%{}%", q);
    let mut results = vec![];

    if let Ok(tenants) = sqlx::query(
        "SELECT tenant_id, name FROM tenants WHERE name ILIKE $1 LIMIT 5"
    ).bind(&pattern).fetch_all(db).await {
        for row in tenants {
            let tenant_id = row.try_get::<Uuid, _>("tenant_id").unwrap_or_default();
            let name = row.try_get::<String, _>("name").unwrap_or_default();
            results.push(json!({"type":"tenant","id":tenant_id,"label":name,"route":format!("/platform/tenants/{}",tenant_id)}));
        }
    }

    if let Ok(members) = sqlx::query(
        "SELECT user_id, display_name, work_email FROM team_members WHERE display_name ILIKE $1 OR work_email ILIKE $1 LIMIT 5"
    ).bind(&pattern).fetch_all(db).await {
        for row in members {
            let user_id = row.try_get::<Uuid, _>("user_id").unwrap_or_default();
            let display_name = row.try_get::<String, _>("display_name").unwrap_or_default();
            let work_email = row.try_get::<String, _>("work_email").unwrap_or_default();
            results.push(json!({"type":"employee","id":user_id,"label":display_name,"sub":work_email,"route":"/operations/team"}));
        }
    }

    if let Ok(articles) = sqlx::query(
        "SELECT article_id, title, category FROM knowledge_hub_articles WHERE title ILIKE $1 AND is_published = TRUE LIMIT 5"
    ).bind(&pattern).fetch_all(db).await {
        for row in articles {
            let article_id = row.try_get::<Uuid, _>("article_id").unwrap_or_default();
            let title = row.try_get::<String, _>("title").unwrap_or_default();
            let category = row.try_get::<String, _>("category").unwrap_or_default();
            results.push(json!({"type":"knowledge","id":article_id,"label":title,"sub":category,"route":format!("/knowledge/{}",article_id)}));
        }
    }

    if let Ok(decisions) = sqlx::query(
        "SELECT decision_id, title, category FROM decision_log WHERE title ILIKE $1 LIMIT 5"
    ).bind(&pattern).fetch_all(db).await {
        for row in decisions {
            let decision_id = row.try_get::<Uuid, _>("decision_id").unwrap_or_default();
            let title = row.try_get::<String, _>("title").unwrap_or_default();
            let category = row.try_get::<String, _>("category").unwrap_or_default();
            results.push(json!({"type":"decision","id":decision_id,"label":title,"sub":category,"route":format!("/decisions/{}",decision_id)}));
        }
    }

    if let Ok(agents_match) = sqlx::query(
        "SELECT key, display_name FROM agent_registry_cache WHERE display_name ILIKE $1 LIMIT 5"
    ).bind(&pattern).fetch_all(db).await {
        for row in agents_match {
            let key = row.try_get::<String, _>("key").unwrap_or_default();
            let display_name = row.try_get::<String, _>("display_name").unwrap_or_default();
            results.push(json!({"type":"agent","id":key,"label":display_name,"route":"/agents/control-center"}));
        }
    }

    results
}

/// GET /api/v2/search/universal — standalone universal search endpoint
pub async fn universal_search(
    State(state): State<AppState>,
    Query(q):  Query<PaletteQuery>,
) -> impl IntoResponse {
    let results = universal_search_internal(&state.pg, &q.q.to_lowercase()).await;
    (StatusCode::OK, Json(json!({ "results": results, "count": results.len() }))).into_response()
}
