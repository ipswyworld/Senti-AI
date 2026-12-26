// core/api/src/platform_ops.rs
//
// Phases 5-9: the staff dashboards that had no backend. Everything under /api/v2/admin/ is staff-only by prefix.
//
//   connectors            GET/POST /api/v2/admin/connectors, DELETE .../:key, POST .../:key/sync
//   releases and tests    GET /api/v2/admin/ci-runs            (filled by a github_actions connector)
//   roadmap               GET/POST /api/v2/admin/roadmap, PATCH .../:id
//   support               GET /api/v2/admin/support/tickets, PATCH .../:id
//                         customers: GET/POST /api/v2/support/tickets
//   data and AI quality   GET /api/v2/admin/data-quality, GET /api/v2/admin/ai-quality
//   financial risk        GET /api/v2/admin/financial-intelligence
//   announcements         GET /api/v2/announcements             (what staff published, for the signed-in customer)
//
// A connector makes this server fetch a URL, so its host must be listed in CONNECTOR_ALLOWED_HOSTS (comma
// separated), redirects are not followed, and nothing of the response body is stored for http_health.
// CONNECTOR_SYNC_SECS sets the sync interval (default 300, 0 turns it off); GITHUB_CONNECTOR_TOKEN is optional and
// only raises GitHub's rate limit for public repositories.

use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use std::time::Duration;
use uuid::Uuid;

use crate::auth::{extractor::AuthUser, Claims};
use crate::error::AppError;
use crate::AppState;

fn db(e: sqlx::Error) -> AppError {
    AppError::Internal(e.to_string())
}

/// Rows of a query as a JSON array, built by Postgres so timestamps, UUIDs and numbers need no mapping here.
async fn rows_json(pg: &PgPool, select: &str) -> Result<Value, AppError> {
    sqlx::query_scalar(&format!("SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM ({select}) t"))
        .fetch_one(pg)
        .await
        .map_err(db)
}

fn text(v: &str, what: &str, max: usize) -> Result<String, AppError> {
    let v = v.trim();
    if v.is_empty() || v.chars().count() > max {
        return Err(AppError::Validation(format!("{what} is needed, up to {max} characters.")));
    }
    Ok(v.to_string())
}

// ── connectors ────────────────────────────────────────────────

/// Is this connector address acceptable? `allowed` is the CONNECTOR_ALLOWED_HOSTS list.
fn check_address(kind: &str, base_url: &str, allowed: &str) -> Result<(), String> {
    match kind {
        "github_actions" => {
            let ok = |s: &str| !s.is_empty() && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            match base_url.split_once('/') {
                Some((owner, repo)) if ok(owner) && ok(repo) => Ok(()),
                _ => Err("Give the repository as owner/name.".into()),
            }
        }
        "http_health" => {
            let url = url::Url::parse(base_url).map_err(|_| "That is not a valid URL.".to_string())?;
            if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
                return Err("Use an http or https address without a username or password.".into());
            }
            let host = url.host_str().unwrap_or_default();
            if allowed.split(',').map(str::trim).any(|h| !h.is_empty() && h.eq_ignore_ascii_case(host)) {
                Ok(())
            } else {
                Err(format!("{host} is not in CONNECTOR_ALLOWED_HOSTS."))
            }
        }
        _ => Err("Unknown connector kind.".into()),
    }
}

fn allowed_hosts() -> String {
    std::env::var("CONNECTOR_ALLOWED_HOSTS").unwrap_or_default()
}

pub async fn list_connectors(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let connectors = rows_json(
        &state.pg_owner,
        "SELECT c.*, (SELECT value FROM connector_metrics m WHERE m.connector_key = c.connector_key AND metric = 'latency_ms'
                       ORDER BY recorded_at DESC LIMIT 1) AS latency_ms
           FROM connectors c ORDER BY category, display_name",
    )
    .await?;
    Ok(Json(json!({ "connectors": connectors })))
}

#[derive(Debug, Deserialize)]
pub struct NewConnector {
    pub connector_key: String,
    pub display_name: String,
    pub category: String,
    pub kind: String,
    pub base_url: String,
    pub open_url: Option<String>,
}

pub async fn save_connector(State(state): State<AppState>, claims: Claims, Json(c): Json<NewConnector>) -> Result<Json<Value>, AppError> {
    let key = text(&c.connector_key, "A key", 60)?;
    if !key.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-') {
        return Err(AppError::Validation("Use lowercase letters, digits and dashes in the key.".into()));
    }
    let base_url = text(&c.base_url, "An address", 500)?;
    check_address(&c.kind, &base_url, &allowed_hosts()).map_err(AppError::Validation)?;
    // Rendered as a link in the Control Centre, so javascript: and friends must not get in.
    let open_url = c.open_url.as_deref().map(str::trim).filter(|u| !u.is_empty());
    if open_url.is_some_and(|u| !u.starts_with("https://") && !u.starts_with("http://")) {
        return Err(AppError::Validation("The open link must start with http:// or https://.".into()));
    }
    sqlx::query(
        "INSERT INTO connectors (connector_key, display_name, category, kind, base_url, open_url, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (connector_key) DO UPDATE SET display_name = EXCLUDED.display_name, category = EXCLUDED.category,
             kind = EXCLUDED.kind, base_url = EXCLUDED.base_url, open_url = EXCLUDED.open_url,
             health_status = 'unknown', last_error = NULL",
    )
    .bind(&key)
    .bind(text(&c.display_name, "A name", 100)?)
    .bind(text(&c.category, "A category", 60)?)
    .bind(&c.kind)
    .bind(&base_url)
    .bind(open_url)
    .bind(&claims.sub)
    .execute(&state.pg_owner)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "connector_key": key })))
}

pub async fn delete_connector(State(state): State<AppState>, _claims: Claims, Path(key): Path<String>) -> Result<Json<Value>, AppError> {
    let done = sqlx::query("DELETE FROM connectors WHERE connector_key = $1").bind(&key).execute(&state.pg_owner).await.map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound("Connector not found".into()));
    }
    Ok(Json(json!({ "deleted": key })))
}

pub async fn sync_connector(State(state): State<AppState>, _claims: Claims, Path(key): Path<String>) -> Result<Json<Value>, AppError> {
    let row = sqlx::query("SELECT kind, base_url FROM connectors WHERE connector_key = $1")
        .bind(&key)
        .fetch_optional(&state.pg_owner)
        .await
        .map_err(db)?
        .ok_or_else(|| AppError::NotFound("Connector not found".into()))?;
    let kind: String = row.try_get("kind").map_err(db)?;
    let base_url: String = row.try_get("base_url").map_err(db)?;
    let outcome = sync_one(&state.pg_owner, &key, &kind, &base_url).await.map_err(db)?;
    Ok(Json(json!({ "connector_key": key, "healthy": outcome.is_none(), "error": outcome })))
}

/// Contact one connector and store the result. Returns what went wrong with the tool, if anything.
async fn sync_one(pg: &PgPool, key: &str, kind: &str, base_url: &str) -> Result<Option<String>, sqlx::Error> {
    let started = std::time::Instant::now();
    // Checked again here: the allow-list may have been tightened since the connector was saved.
    let result = match check_address(kind, base_url, &allowed_hosts()) {
        Err(e) => Err(e),
        Ok(()) if kind == "github_actions" => fetch_ci_runs(base_url).await,
        Ok(()) => fetch_health(base_url).await.map(|()| Vec::new()),
    };
    let latency = started.elapsed().as_millis() as f64;
    let error = match result {
        Err(e) => Some(e.chars().take(300).collect::<String>()),
        Ok(runs) => {
            for r in &runs {
                store_run(pg, key, r).await?;
            }
            sqlx::query("INSERT INTO connector_metrics (connector_key, metric, value) VALUES ($1, 'latency_ms', $2)")
                .bind(key)
                .bind(latency)
                .execute(pg)
                .await?;
            None
        }
    };
    sqlx::query("UPDATE connectors SET health_status = $2, last_error = $3, last_sync_at = NOW() WHERE connector_key = $1")
        .bind(key)
        .bind(if error.is_none() { "healthy" } else { "failing" })
        .bind(&error)
        .execute(pg)
        .await?;
    Ok(error)
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("connector-sync")
        .build()
        .map_err(|e| e.to_string())
}

async fn fetch_health(url: &str) -> Result<(), String> {
    let resp = client()?.get(url).send().await.map_err(|e| e.without_url().to_string())?;
    if resp.status().is_success() { Ok(()) } else { Err(format!("answered {}", resp.status())) }
}

async fn fetch_ci_runs(repo: &str) -> Result<Vec<Value>, String> {
    let mut req = client()?
        .get(format!("https://api.github.com/repos/{repo}/actions/runs?per_page=50"))
        .header("Accept", "application/vnd.github+json");
    if let Some(t) = std::env::var("GITHUB_CONNECTOR_TOKEN").ok().filter(|t| !t.is_empty()) {
        req = req.bearer_auth(t);
    }
    let resp = req.send().await.map_err(|e| e.without_url().to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GitHub answered {}", resp.status()));
    }
    let body: Value = resp.json().await.map_err(|e| e.without_url().to_string())?;
    body["workflow_runs"].as_array().cloned().ok_or_else(|| "GitHub's answer had no workflow_runs".into())
}

async fn store_run(pg: &PgPool, key: &str, r: &Value) -> Result<(), sqlx::Error> {
    let s = |f: &str| r[f].as_str();
    let (Some(id), Some(workflow), Some(sha), Some(status), Some(started), Some(updated)) =
        (r["id"].as_i64(), s("name"), s("head_sha"), s("status"), s("run_started_at"), s("updated_at"))
    else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO ci_runs (connector_key, run_id, workflow, branch, commit_sha, title, event, status, conclusion, url, started_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::TIMESTAMPTZ, $12::TIMESTAMPTZ)
         ON CONFLICT (connector_key, run_id) DO UPDATE SET status = EXCLUDED.status, conclusion = EXCLUDED.conclusion,
             started_at = EXCLUDED.started_at, updated_at = EXCLUDED.updated_at",
    )
    .bind(key)
    .bind(id)
    .bind(workflow)
    .bind(s("head_branch"))
    .bind(sha)
    .bind(s("display_title"))
    .bind(s("event"))
    .bind(status)
    .bind(s("conclusion"))
    .bind(s("html_url").filter(|u| u.starts_with("https://github.com/")))
    .bind(started)
    .bind(updated)
    .execute(pg)
    .await?;
    Ok(())
}

pub async fn run_connector_loop(pg: PgPool) {
    let secs: u64 = std::env::var("CONNECTOR_SYNC_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    if secs == 0 {
        return;
    }
    let mut interval = tokio::time::interval(Duration::from_secs(secs.max(60)));
    loop {
        interval.tick().await;
        let rows = match sqlx::query("SELECT connector_key, kind, base_url FROM connectors WHERE enabled").fetch_all(&pg).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!("connectors: could not list them: {e}");
                continue;
            }
        };
        for r in &rows {
            let (Ok(key), Ok(kind), Ok(url)) =
                (r.try_get::<String, _>("connector_key"), r.try_get::<String, _>("kind"), r.try_get::<String, _>("base_url"))
            else {
                continue;
            };
            if let Err(e) = sync_one(&pg, &key, &kind, &url).await {
                tracing::error!(connector = %key, "connectors: could not store a sync: {e}");
            }
        }
        if let Err(e) = sqlx::query("DELETE FROM connector_metrics WHERE recorded_at < NOW() - INTERVAL '30 days'").execute(&pg).await {
            tracing::warn!("connectors: could not trim old metrics: {e}");
        }
    }
}

pub async fn ci_runs(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let runs = rows_json(&state.pg_owner, "SELECT * FROM ci_runs ORDER BY started_at DESC LIMIT 100").await?;
    let workflows = rows_json(
        &state.pg_owner,
        "SELECT workflow, COUNT(*) FILTER (WHERE conclusion = 'success') AS passed,
                COUNT(*) FILTER (WHERE conclusion IN ('failure', 'timed_out', 'startup_failure')) AS failed,
                ROUND(AVG(EXTRACT(EPOCH FROM updated_at - started_at)) FILTER (WHERE conclusion = 'success') / 60, 1) AS avg_minutes
           FROM ci_runs WHERE started_at > NOW() - INTERVAL '30 days' GROUP BY workflow ORDER BY failed DESC, workflow",
    )
    .await?;
    Ok(Json(json!({ "runs": runs, "workflows": workflows })))
}

// ── roadmap ───────────────────────────────────────────────────

const STAGES: &[&str] = &["idea", "planned", "building", "released", "dropped"];

pub async fn roadmap(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let items = rows_json(
        &state.pg_owner,
        "SELECT * FROM roadmap_items ORDER BY array_position(ARRAY['building','planned','idea','released','dropped'], stage),
                target_date NULLS LAST, updated_at DESC LIMIT 500",
    )
    .await?;
    let feedback = rows_json(
        &state.pg_owner,
        "SELECT feedback_type, COUNT(*) AS responses, ROUND(AVG(score), 1) AS avg_score,
                COUNT(*) FILTER (WHERE comment IS NOT NULL AND comment <> '') AS comments
           FROM user_feedback WHERE created_at > NOW() - INTERVAL '90 days' GROUP BY feedback_type ORDER BY responses DESC",
    )
    .await?;
    Ok(Json(json!({ "items": items, "feedback_90_days": feedback })))
}

#[derive(Debug, Deserialize)]
pub struct RoadmapItem {
    pub title: Option<String>,
    pub detail: Option<String>,
    pub area: Option<String>,
    pub stage: Option<String>,
    pub target_date: Option<chrono::NaiveDate>,
}

fn check_stage(stage: Option<&str>) -> Result<(), AppError> {
    match stage {
        Some(s) if !STAGES.contains(&s) => Err(AppError::Validation(format!("Unknown stage '{s}'."))),
        _ => Ok(()),
    }
}

pub async fn add_roadmap_item(State(state): State<AppState>, claims: Claims, Json(r): Json<RoadmapItem>) -> Result<Json<Value>, AppError> {
    check_stage(r.stage.as_deref())?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO roadmap_items (title, detail, area, stage, target_date, created_by)
         VALUES ($1, $2, COALESCE($3, 'general'), COALESCE($4, 'idea'), $5, $6) RETURNING item_id",
    )
    .bind(text(r.title.as_deref().unwrap_or_default(), "A title", 200)?)
    .bind(r.detail.as_deref())
    .bind(r.area.as_deref())
    .bind(r.stage.as_deref())
    .bind(r.target_date)
    .bind(&claims.sub)
    .fetch_one(&state.pg_owner)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "item_id": id })))
}

pub async fn update_roadmap_item(
    State(state): State<AppState>,
    _claims: Claims,
    Path(id): Path<Uuid>,
    Json(r): Json<RoadmapItem>,
) -> Result<Json<Value>, AppError> {
    check_stage(r.stage.as_deref())?;
    let title = r.title.as_deref().map(|t| text(t, "A title", 200)).transpose()?;
    let done = sqlx::query(
        "UPDATE roadmap_items SET title = COALESCE($2, title), detail = COALESCE($3, detail), area = COALESCE($4, area),
                stage = COALESCE($5, stage), target_date = COALESCE($6, target_date), updated_at = NOW() WHERE item_id = $1",
    )
    .bind(id)
    .bind(title)
    .bind(r.detail.as_deref())
    .bind(r.area.as_deref())
    .bind(r.stage.as_deref())
    .bind(r.target_date)
    .execute(&state.pg_owner)
    .await
    .map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound("Roadmap item not found".into()));
    }
    Ok(Json(json!({ "item_id": id })))
}

// ── support ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct NewTicket {
    pub subject: String,
    pub body: String,
}

pub async fn open_ticket(State(state): State<AppState>, auth: AuthUser, Json(t): Json<NewTicket>) -> Result<Json<Value>, AppError> {
    let subject = text(&t.subject, "A subject", 200)?;
    let body = text(&t.body, "A description", 5000)?;
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM support_tickets WHERE user_hash = $1 AND status <> 'resolved'")
        .bind(&auth.user_hash)
        .fetch_one(&state.pg)
        .await
        .map_err(db)?;
    if open >= 20 {
        return Err(AppError::RateLimited("You already have 20 open requests. We will answer those first.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO support_tickets (user_hash, tenant_id, subject, body) VALUES ($1, $2, $3, $4) RETURNING ticket_id",
    )
    .bind(&auth.user_hash)
    .bind(auth.tenant_id.as_deref())
    .bind(subject)
    .bind(body)
    .fetch_one(&state.pg)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "ticket_id": id, "status": "open" })))
}

pub async fn my_tickets(State(state): State<AppState>, auth: AuthUser) -> Result<Json<Value>, AppError> {
    let tickets: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM (
             SELECT ticket_id, subject, body, status, reply, created_at, updated_at FROM support_tickets
              WHERE user_hash = $1 ORDER BY created_at DESC LIMIT 50) t",
    )
    .bind(&auth.user_hash)
    .fetch_one(&state.pg)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "tickets": tickets })))
}

pub async fn ticket_queue(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let tickets = rows_json(
        &state.pg_owner,
        "SELECT * FROM support_tickets WHERE status <> 'resolved' OR resolved_at > NOW() - INTERVAL '7 days'
          ORDER BY (status = 'resolved'), array_position(ARRAY['urgent','high','normal','low'], priority), created_at LIMIT 300",
    )
    .await?;
    let summary = rows_json(
        &state.pg_owner,
        "SELECT COUNT(*) FILTER (WHERE status <> 'resolved') AS open,
                COUNT(*) FILTER (WHERE first_reply_at IS NULL AND status <> 'resolved') AS unanswered,
                ROUND(AVG(EXTRACT(EPOCH FROM first_reply_at - created_at))
                      FILTER (WHERE created_at > NOW() - INTERVAL '30 days') / 3600, 1) AS avg_first_reply_hours
           FROM support_tickets",
    )
    .await?;
    Ok(Json(json!({ "tickets": tickets, "summary": summary[0] })))
}

#[derive(Debug, Deserialize)]
pub struct TicketUpdate {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub reply: Option<String>,
    #[serde(default)]
    pub assign_to_me: bool,
}

pub async fn update_ticket(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(u): Json<TicketUpdate>,
) -> Result<Json<Value>, AppError> {
    if u.status.as_deref().is_some_and(|s| !["open", "in_progress", "waiting_on_customer", "resolved"].contains(&s))
        || u.priority.as_deref().is_some_and(|p| !["low", "normal", "high", "urgent"].contains(&p))
    {
        return Err(AppError::Validation("Unknown status or priority.".into()));
    }
    let reply = u.reply.as_deref().map(|r| text(r, "A reply", 5000)).transpose()?;
    let done = sqlx::query(
        "UPDATE support_tickets SET status = COALESCE($2, status), priority = COALESCE($3, priority), reply = COALESCE($4, reply),
                assigned_to = CASE WHEN $5 THEN $6 ELSE assigned_to END,
                first_reply_at = CASE WHEN $4 IS NOT NULL THEN COALESCE(first_reply_at, NOW()) ELSE first_reply_at END,
                resolved_at = CASE WHEN $2 = 'resolved' THEN NOW() WHEN $2 IS NOT NULL THEN NULL ELSE resolved_at END,
                updated_at = NOW()
          WHERE ticket_id = $1",
    )
    .bind(id)
    .bind(u.status.as_deref())
    .bind(u.priority.as_deref())
    .bind(reply)
    .bind(u.assign_to_me)
    .bind(&claims.sub)
    .execute(&state.pg_owner)
    .await
    .map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound("Ticket not found".into()));
    }
    Ok(Json(json!({ "ticket_id": id })))
}

// ── read-only dashboards over existing engines ────────────────

pub async fn data_quality(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let pg = &state.pg_owner;
    let checks = rows_json(
        pg,
        "SELECT d.dataset_name, q.check_name, q.rule_type, q.last_result, q.last_failure_count, q.last_run_at
           FROM data_quality_checks q JOIN data_catalog d USING (dataset_id)
          ORDER BY (q.last_result = 'pass') NULLS FIRST, q.last_run_at NULLS FIRST LIMIT 300",
    )
    .await?;
    let feeds = rows_json(
        pg,
        "SELECT source, issue_type, COUNT(*) AS open_issues, MAX(detected_at) AS latest FROM data_quality_log
          WHERE NOT resolved GROUP BY source, issue_type ORDER BY open_issues DESC LIMIT 100",
    )
    .await?;
    let lineage = rows_json(
        pg,
        "SELECT source_type, output_type, COUNT(*) AS records, COUNT(*) FILTER (WHERE is_verified) AS verified
           FROM data_lineage WHERE created_at > NOW() - INTERVAL '30 days'
          GROUP BY source_type, output_type ORDER BY records DESC LIMIT 100",
    )
    .await?;
    Ok(Json(json!({ "checks": checks, "feed_issues": feeds, "lineage_30_days": lineage })))
}

pub async fn ai_quality(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let pg = &state.pg_owner;
    let workers = rows_json(
        pg,
        "SELECT worker, COALESCE(model_version, 'unknown') AS model_version, COUNT(*) AS calls,
                COUNT(*) FILTER (WHERE status <> 'ok') AS failed, SUM(tokens_used) AS tokens,
                ROUND(PERCENTILE_CONT(0.95) WITHIN GROUP (ORDER BY latency_ms)) AS p95_latency_ms
           FROM ai_inference_log WHERE occurred_at > NOW() - INTERVAL '7 days'
          GROUP BY 1, 2 ORDER BY calls DESC LIMIT 100",
    )
    .await?;
    let tools = rows_json(
        pg,
        "SELECT tool_source, tool_name, COUNT(*) AS calls, COUNT(*) FILTER (WHERE NOT success) AS failed
           FROM ai_tool_calls WHERE called_at > NOW() - INTERVAL '7 days'
          GROUP BY 1, 2 ORDER BY failed DESC, calls DESC LIMIT 100",
    )
    .await?;
    let drift = rows_json(pg, "SELECT worker, metric, baseline_value, current_value, pct_change, detected_at FROM ai_drift_alerts ORDER BY detected_at DESC LIMIT 50").await?;
    Ok(Json(json!({ "workers": workers, "tools": tools, "drift_alerts": drift })))
}

pub async fn financial_intelligence(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let pg = &state.pg_owner;
    let fraud = rows_json(
        pg,
        "SELECT rule_name, severity, COUNT(*) AS detections, COUNT(DISTINCT tenant_id) AS workspaces, MAX(detected_at) AS latest
           FROM sentinel_detections WHERE detected_at > NOW() - INTERVAL '30 days'
          GROUP BY 1, 2 ORDER BY array_position(ARRAY['critical','high','medium','low'], severity), detections DESC",
    )
    .await?;
    let cases = rows_json(
        pg,
        "SELECT case_type, status, COUNT(*) AS cases, MIN(opened_at) AS oldest FROM compliance_cases
          WHERE status <> 'closed' GROUP BY 1, 2 ORDER BY cases DESC",
    )
    .await?;
    let kyc = rows_json(pg, "SELECT status, COUNT(*) AS customers FROM customer_onboarding GROUP BY status ORDER BY customers DESC").await?;
    let watchlist = rows_json(pg, "SELECT list_type, COUNT(*) AS waiting FROM watchlist_entries WHERE status = 'pending_review' GROUP BY list_type").await?;
    let books = rows_json(
        pg,
        "SELECT checker, severity, COUNT(*) AS findings, COUNT(DISTINCT tenant_id) AS workspaces FROM countercheck_findings
          WHERE status IN ('open', 'acknowledged') GROUP BY 1, 2
          ORDER BY array_position(ARRAY['critical','high','medium','low'], severity), findings DESC",
    )
    .await?;
    Ok(Json(json!({ "fraud_30_days": fraud, "open_cases": cases, "kyc": kyc, "watchlist": watchlist, "countercheck": books })))
}

/// Published announcements for the signed-in customer: to everyone, or to their tier or workspace.
pub async fn my_announcements(State(state): State<AppState>, claims: Claims) -> Result<Json<Value>, AppError> {
    let list: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM (
             SELECT announcement_id, title, body, type, show_from, show_until FROM announcements
              WHERE show_from <= NOW() AND (show_until IS NULL OR show_until > NOW())
                AND (tenant_id IS NULL OR tenant_id = $1) AND (target_roles = '{}' OR $2 = ANY(target_roles))
              ORDER BY (type = 'critical') DESC, show_from DESC LIMIT 20) t",
    )
    .bind(claims.tenant_id.as_deref())
    .bind(&claims.tier)
    // Owner pool: the query itself limits rows to this caller, and platform-wide rows belong to no tenant.
    .fetch_one(&state.pg_owner)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "announcements": list })))
}

#[cfg(test)]
mod tests {
    use super::check_address;

    #[test]
    fn only_listed_hosts_can_be_fetched() {
        let hosts = "grafana.internal, prometheus";
        assert!(check_address("http_health", "http://prometheus:9090/-/healthy", hosts).is_ok());
        assert!(check_address("http_health", "https://GRAFANA.internal/api/health", hosts).is_ok());
        for bad in [
            "http://169.254.169.254/latest/meta-data", "http://grafana.internal.evil.com/", "file:///etc/passwd",
            "http://prometheus@evil.com/", "http://user:pw@prometheus/", "not a url",
        ] {
            assert!(check_address("http_health", bad, hosts).is_err(), "{bad}");
        }
        assert!(check_address("http_health", "http://prometheus/", "").is_err());
    }

    #[test]
    fn repositories() {
        assert!(check_address("github_actions", "octo-org/my.repo", "").is_ok());
        for bad in ["octo", "octo/", "octo/a/b", "../user", "octo/a?x=1", "octo/.."] {
            assert!(check_address("github_actions", bad, "").is_err(), "{bad}");
        }
    }
}
