// backend/src/integrations/slack.rs

use axum::{extract::State, Json};
use serde::Deserialize;
use crate::{AppState, error::AppError};

#[derive(Debug, Deserialize)]
pub struct SlackEvent {
    pub token:     String,
    pub team_id:   String,
    pub api_app_id:String,
    pub event:     SlackEventBody,
    pub event_id:  String,
    #[serde(rename = "type")]
    pub event_type:String,
}

#[derive(Debug, Deserialize)]
pub struct SlackEventBody {
    #[serde(rename = "type")]
    pub body_type: String,
    pub text:      Option<String>,
    pub user:      Option<String>,
    pub channel:   Option<String>,
    pub ts:        Option<String>,
    pub bot_id:    Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SlackChallenge {
    pub challenge: Option<String>,
    pub token:     Option<String>,
    #[serde(rename = "type")]
    pub event_type:Option<String>,
}

/// Slack webhook receiver - handles both URL verification and event delivery
pub async fn slack_webhook(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<serde_json::Value>, AppError> {
    // A-60: the event was never authenticated, so anyone could post forged Slack events (including messages
    // attributed to a linked user). Every request, the URL-verification challenge included, must now carry Slack's
    // v0 signature over the raw body, made with SLACK_SIGNING_SECRET and at most five minutes old. Fails closed.
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let signing_secret = std::env::var("SLACK_SIGNING_SECRET").unwrap_or_default();
    if !crate::auth::external_sig::verify_slack_request(
        &signing_secret, &header("X-Slack-Request-Timestamp"), &body, &header("X-Slack-Signature"),
        chrono::Utc::now().timestamp(),
    ) {
        tracing::warn!("Slack webhook refused: missing, stale or invalid X-Slack-Signature");
        return Err(AppError::Auth("Slack request signature could not be verified".to_string()));
    }
    let payload: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::Validation(format!("invalid Slack payload: {e}")))?;

    // Handle URL verification (Slack app setup)
    if let Some(challenge) = payload["challenge"].as_str() {
        return Ok(Json(serde_json::json!({"challenge": challenge})));
    }

    // Ignore bot messages
    if payload["event"]["bot_id"].is_string() {
        return Ok(Json(serde_json::json!({"ok": true})));
    }

    let event_type = payload["event"]["type"].as_str().unwrap_or("");
    let text       = payload["event"]["text"].as_str().unwrap_or("").trim().to_string();
    let channel    = payload["event"]["channel"].as_str().unwrap_or("").to_string();
    let user       = payload["event"]["user"].as_str().unwrap_or("").to_string();

    if event_type == "app_mention" || event_type == "message" {
        // Remove @Senti mention if present
        let clean_text = text.replace("<@U", "").trim().to_string();
        if clean_text.is_empty() { return Ok(Json(serde_json::json!({"ok": true}))); }

        // Look up user by Slack user ID
        let user_hash = sqlx::query_scalar::<_, String>(
            "SELECT user_hash FROM channel_identities WHERE channel_type = 'slack' AND channel_id = $1"
        )
        .bind(&user)
        .fetch_optional(&state.pg)
        .await
        .ok()
        .flatten();

        let response_text = match user_hash {
            Some(_uh) => {
                // Process through Senti pipeline
                // (simplified — full pipeline integration needed)
                format!("Processing your query: {}", clean_text)
            }
            None => {
                "You do not have a Senti account linked to this Slack identity. Connect at app.senti.ai in your settings."
                    .to_string()
            }
        };

        // Send response to Slack channel
        let slack_token = std::env::var("SLACK_BOT_TOKEN").unwrap_or_default();
        if !slack_token.is_empty() {
            let _ = send_slack_message(&slack_token, &channel, &response_text).await;
        }
    }

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn send_slack_message(token: &str, channel: &str, text: &str) -> bool {
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to build HTTP client for Slack message send: {}", e);
            return false;
        }
    };
    let resp = client.post("https://slack.com/api/chat.postMessage")
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "channel": channel,
            "text":    text,
            "blocks":  [{"type": "section", "text": {"type": "mrkdwn", "text": text}}],
        }))
        .send().await;
    resp.map(|r| r.status().is_success()).unwrap_or(false)
}

/// Send an alert to a configured Slack channel
pub async fn notify_slack_channel(
    channel_id: &str,
    title:      &str,
    body:       &str,
    priority:   &str,
) {
    let token = std::env::var("SLACK_BOT_TOKEN").unwrap_or_default();
    if token.is_empty() { return; }
    let color = match priority { "Critical" => "#FF3858", "High" => "#F5A000", _ => "#00C896" };
    let _ = reqwest::Client::new()
        .post("https://slack.com/api/chat.postMessage")
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "channel": channel_id,
            "attachments": [{
                "color":  color,
                "title":  title,
                "text":   body,
                "footer": "Senti AI",
                "ts":     senti_chronos::Chronos.utc_now().timestamp(),
            }]
        }))
        .send().await;
}
