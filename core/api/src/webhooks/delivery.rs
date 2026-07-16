use crate::webhooks::signing::sign_payload;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEvent {
    pub event_id:    Uuid,
    pub event_type:  String,
    pub api_version: String,
    pub timestamp:   String,
    pub data:        serde_json::Value,
}

impl WebhookEvent {
    pub fn new(event_type: impl Into<String>, data: serde_json::Value) -> Self {
        Self {
            event_id:    Uuid::new_v4(),
            event_type:  event_type.into(),
            api_version: "2025-01-01".to_string(),
            timestamp:   senti_chronos::Chronos.utc_now().to_rfc3339(),
            data,
        }
    }
}

pub async fn deliver_webhook(
    endpoint_url: &str,
    secret:       &str,
    endpoint_id:  Uuid,
    event:        &WebhookEvent,
    pg:           &PgPool,
) {
    let payload   = serde_json::to_string(event).unwrap_or_default();
    let timestamp = senti_chronos::Chronos.utc_now().timestamp();
    let signature = sign_payload(secret, &payload, timestamp);

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("Senti-Webhook/2.0")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to build HTTP client for webhook delivery: {}", e);
            return;
        }
    };

    let result = client.post(endpoint_url)
        .header("Content-Type",    "application/json")
        .header("Senti-Signature", &signature)
        .header("Senti-Event",     &event.event_type)
        .header("Senti-Delivery",  event.event_id.to_string())
        .header("Senti-Timestamp", timestamp.to_string())
        .body(payload.clone())
        .send().await;

    let (status_code, response_body) = match result {
        Ok(resp) => {
            let s = resp.status().as_u16() as i32;
            let b = resp.text().await.unwrap_or_default();
            (Some(s), Some(b[..b.len().min(2000)].to_string()))
        }
        Err(e) => (None, Some(e.to_string())),
    };

    let is_success = matches!(status_code, Some(200..=299));

    let _ = sqlx::query!(
        r#"INSERT INTO webhook_deliveries
           (endpoint_id, event_type, payload, signature, status_code, response_body, delivered_at)
           VALUES ($1, $2, $3, $4, $5, $6, NOW())"#,
        endpoint_id,
        event.event_type,
        serde_json::from_str::<serde_json::Value>(&payload).unwrap_or_default(),
        signature, status_code, response_body,
    ).execute(pg).await;

    if !is_success {
        let _ = sqlx::query!(
            r#"UPDATE webhook_endpoints
               SET failure_count = failure_count + 1,
                   is_active = CASE WHEN failure_count >= 4 THEN FALSE ELSE is_active END
               WHERE endpoint_id = $1"#,
            endpoint_id,
        ).execute(pg).await;
    } else {
        let _ = sqlx::query!(
            "UPDATE webhook_endpoints SET failure_count = 0, last_triggered = NOW() WHERE endpoint_id = $1",
            endpoint_id,
        ).execute(pg).await;
    }
}

/// Fan out a webhook event to all matching endpoints for a user
pub async fn fan_out_event(
    user_hash:  &str,
    event:      WebhookEvent,
    pg:         &PgPool,
) {
    let endpoints = sqlx::query!(
        "SELECT endpoint_id, url, secret FROM webhook_endpoints
         WHERE user_hash = $1 AND is_active = TRUE AND $2 = ANY(events)",
        user_hash, event.event_type,
    ).fetch_all(pg).await.unwrap_or_default();

    for ep in endpoints {
        let event_clone = event.clone();
        let pg_clone    = pg.clone();
        let url         = ep.url.clone();
        let secret      = ep.secret.clone();
        tokio::spawn(async move {
            deliver_webhook(&url, &secret, ep.endpoint_id, &event_clone, &pg_clone).await;
        });
    }
}
