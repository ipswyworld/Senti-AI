// backend/src/integrations/teams.rs

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::auth::bot_framework::{verify_connector_request, BotAuthError};

/// Teams incoming activity (Bot Framework Activity schema; its JSON is camelCase: serviceUrl, channelId, ...).
/// The fields used to be snake_case here, so serviceUrl/channelData/tenantId never parsed from a real Teams request.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsActivity {
    #[serde(rename = "type")]
    pub activity_type: String,
    pub text:          Option<String>,
    pub from:          Option<TeamsFrom>,
    pub conversation:  Option<TeamsConversation>,
    pub service_url:   Option<String>,
    pub channel_id:    Option<String>,
    pub channel_data:  Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct TeamsFrom {
    pub id:   String,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsConversation {
    pub id:          String,
    pub is_group:    Option<bool>,
    pub tenant_id:   Option<String>,
}

/// The only channel this endpoint serves.
const TEAMS_CHANNEL_ID: &str = "msteams";

/// Teams bot webhook receiver.
///
/// A-60: every request must carry a Bot Connector token for Senti's Microsoft App ID (TEAMS_APP_ID), and the token's
/// serviceUrl must be the Activity's (auth/bot_framework.rs). Before, the route took any JSON and replied to whatever
/// serviceUrl the body named, with `Authorization: Bearer TEAMS_BOT_TOKEN`: a forged request could have collected the
/// bot's credential. It is on the RLS no-JWT list because the Bot Framework token is its authentication.
pub async fn teams_webhook(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let payload: TeamsActivity = match serde_json::from_slice(&body) {
        Ok(p) => p,
        Err(_) => return (StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({"error": "invalid_activity"})))
            .into_response(),
    };
    let app_id = std::env::var("TEAMS_APP_ID").unwrap_or_default();
    let channel_id = payload.channel_id.as_deref().unwrap_or("");
    let activity_service_url = payload.service_url.as_deref().unwrap_or("");
    if channel_id != TEAMS_CHANNEL_ID {
        return (StatusCode::FORBIDDEN, axum::Json(serde_json::json!({"error": "wrong_channel"}))).into_response();
    }
    let auth = headers.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    if let Err(e) = verify_connector_request(auth, &app_id, channel_id, activity_service_url).await {
        let (status, why) = match e {
            BotAuthError::Forbidden(w) => (StatusCode::FORBIDDEN, w),
            BotAuthError::Unauthorized(w) | BotAuthError::UnknownKey(w) => (StatusCode::UNAUTHORIZED, w),
        };
        tracing::warn!(reason = %why, "Teams webhook: Bot Framework authentication failed");
        return (status, axum::Json(serde_json::json!({"error": "unauthorized"}))).into_response();
    }

    teams_message(state, payload).await.into_response()
}

async fn teams_message(state: crate::AppState, payload: TeamsActivity) -> axum::Json<serde_json::Value> {
    if payload.activity_type != "message" {
        return axum::Json(serde_json::json!({}));
    }

    let text = payload.text.unwrap_or_default();
    let text = strip_html_tags(&text).trim().to_string();

    if text.is_empty() {
        return axum::Json(serde_json::json!({}));
    }

    let user_id      = payload.from.as_ref().map(|f| f.id.as_str()).unwrap_or("").to_string();
    let service_url  = payload.service_url.as_deref().unwrap_or("").to_string();
    let conv_id      = payload.conversation.as_ref().map(|c| c.id.as_str()).unwrap_or("").to_string();

    // Look up Senti user by Teams user ID
    let user_hash = sqlx::query_scalar::<_, String>(
        "SELECT user_hash FROM channel_identities WHERE channel_type = 'teams' AND channel_id = $1"
    )
    .bind(&user_id)
    .fetch_optional(&state.pg)
    .await
    .ok()
    .flatten();

    let response_text = match user_hash {
        Some(_uh) => {
            format!("I received your message: {}. Processing via Senti AI...", text)
        }
        None => {
            "You do not have a Senti account linked to this Teams identity. Connect at app.senti.ai in your settings.".to_string()
        }
    };

    // Send reply to Teams
    if !service_url.is_empty() && !conv_id.is_empty() {
        let reply_msg = response_text.clone();
        tokio::spawn(async move {
            let _ = send_teams_reply(&service_url, &conv_id, &reply_msg).await;
        });
    }

    axum::Json(serde_json::json!({"type": "message", "text": response_text}))
}

/// Send a message back to a Teams conversation
pub async fn send_teams_reply(service_url: &str, conversation_id: &str, text: &str) -> bool {
    let bot_token = std::env::var("TEAMS_BOT_TOKEN").unwrap_or_default();
    if bot_token.is_empty() { return false; }

    let url = format!(
        "{}/v3/conversations/{}/activities",
        service_url.trim_end_matches('/'),
        conversation_id
    );

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to build HTTP client for Teams reply: {}", e);
            return false;
        }
    };

    let resp = client.post(&url)
        .header("Authorization", format!("Bearer {}", bot_token))
        .json(&serde_json::json!({
            "type":    "message",
            "text":    text,
            "textFormat": "plain",
        }))
        .send().await;

    resp.map(|r| r.status().is_success()).unwrap_or(false)
}

/// Send a proactive alert to a Teams channel via incoming webhook URL
pub async fn notify_teams_channel(webhook_url: &str, title: &str, body: &str, priority: &str) {
    if webhook_url.is_empty() { return; }

    let color = match priority { "Critical" => "FF3858", "High" => "F5A000", _ => "00C896" };

    let card = serde_json::json!({
        "@type":    "MessageCard",
        "@context": "http://schema.org/extensions",
        "themeColor": color,
        "summary": title,
        "sections": [{
            "activityTitle":    title,
            "activitySubtitle": "Senti AI",
            "text":             body,
        }]
    });

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to build HTTP client for Teams channel notify: {}", e);
            return;
        }
    };

    let _ = client.post(webhook_url)
        .header("Content-Type", "application/json")
        .json(&card)
        .send().await;
}

fn strip_html_tags(html: &str) -> String {
    // Hardcoded, compile-time-constant pattern — provably valid regex
    // syntax, not user input, so failure here would only ever indicate a
    // code-level typo caught immediately by any test exercising this path.
    let tag_re = regex::Regex::new(r"<[^>]+>")
        .expect("static HTML tag-stripping regex is a known-valid pattern");
    tag_re.replace_all(html, "").to_string()
}
