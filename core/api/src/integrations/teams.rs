// backend/src/integrations/teams.rs

use serde::Deserialize;

/// Teams incoming webhook payload (what Teams sends when bot is mentioned)
#[derive(Debug, Deserialize)]
pub struct TeamsActivity {
    #[serde(rename = "type")]
    pub activity_type: String,
    pub text:          Option<String>,
    pub from:          Option<TeamsFrom>,
    pub conversation:  Option<TeamsConversation>,
    pub service_url:   Option<String>,
    pub channel_data:  Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct TeamsFrom {
    pub id:   String,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TeamsConversation {
    pub id:          String,
    pub is_group:    Option<bool>,
    pub tenant_id:   Option<String>,
}

/// Teams bot webhook receiver
pub async fn teams_webhook(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    axum::Json(payload): axum::Json<TeamsActivity>,
) -> axum::Json<serde_json::Value> {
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
