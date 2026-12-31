use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;
use serde_json::json;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Core error: {0}")]
    Core(#[from] senti_core::error::CoreError),

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Rate limited: {0}")]
    RateLimited(String),

    /// A dependency the request needs (e.g. the AI model worker) is not reachable. 503, so a client can tell
    /// "try again later" from a bug in the request or the server.
    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
}

impl AppError {
    /// Map a failed write. The optimistic-lock trigger (migration 116, A-24) raises SQLSTATE 40001 with a
    /// `stale_version` message when the writer's `version` is not the stored one: that is the caller's 409
    /// ("reload and retry"), not a server fault. Everything else stays Internal.
    pub fn from_write(e: sqlx::Error) -> AppError {
        if let sqlx::Error::Database(db) = &e {
            if db.code().as_deref() == Some("40001") && db.message().contains("stale_version") {
                return AppError::Conflict(
                    "This record changed since you loaded it. Reload and try again.".to_string(),
                );
            }
        }
        AppError::Internal(e.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, msg) = match self {
            AppError::Core(senti_core::error::CoreError::SafetyViolation { reason }) => {
                (StatusCode::BAD_REQUEST, "SAFETY_VIOLATION", reason)
            }
            AppError::Core(e) => (StatusCode::BAD_REQUEST, "CORE_ERROR", e.to_string()),
            AppError::Auth(s) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", s),
            AppError::Validation(s) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", s),
            AppError::Forbidden(s) => (StatusCode::FORBIDDEN, "FORBIDDEN", s),
            AppError::NotFound(s) => (StatusCode::NOT_FOUND, "NOT_FOUND", s),
            AppError::Conflict(s) => (StatusCode::CONFLICT, "CONFLICT", s),
            AppError::Internal(s) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", s),
            AppError::RateLimited(s) => (StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", s),
            AppError::ServiceUnavailable(s) => (StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE", s),
        };

        let body = Json(json!({
            "error": {
                "code": error_code,
                "message": msg,
            }
        }));

        (status, body).into_response()
    }
}

/// 404 when a change touched no row: the record does not exist, or is not the caller's to change (A-69).
pub fn require_found(rows_affected: u64, what: &str) -> Result<(), AppError> {
    if rows_affected == 0 {
        return Err(AppError::NotFound(format!("{what} not found")));
    }
    Ok(())
}
