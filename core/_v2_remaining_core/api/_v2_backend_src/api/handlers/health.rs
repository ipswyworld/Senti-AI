use axum::{Json, extract::State, response::IntoResponse, http::StatusCode};
use serde_json::{json, Value};
use crate::AppState;
use crate::observability::metrics;

pub async fn health_check(State(state): State<AppState>) -> Json<Value> {
    let pg_ok = sqlx::query("SELECT 1").fetch_one(&state.pg).await.is_ok();
    let redis_ok = async {
        let mut conn = state.redis.get().await.ok()?;
        deadpool_redis::redis::cmd("PING")
            .query_async::<_, String>(&mut conn).await.ok()
            .map(|r| r == "PONG")
    }.await.unwrap_or(false);

    let status = if pg_ok && redis_ok { "ok" }
                 else if pg_ok        { "degraded" }
                 else                 { "unhealthy" };

    Json(json!({
        "status":   status,
        "version":  "2.0.0",
        "env":      state.config.env,
        "services": {
            "postgres": if pg_ok    { "up" } else { "down" },
            "redis":    if redis_ok { "up" } else { "down" },
        },
        "active_ws_threads": crate::api::ws::hub::active_threads(),
    }))
}

/// Prometheus metrics endpoint
pub async fn metrics_handler() -> impl IntoResponse {
    let body = metrics::render();
    (
        StatusCode::OK,
        [("Content-Type", "text/plain; version=0.0.4")],
        body,
    )
}
