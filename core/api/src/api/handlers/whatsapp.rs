use axum::{
    extract::{State, Query},
    http::StatusCode,
};
use serde::Deserialize;
use crate::{AppState, error::AppError};

#[derive(Deserialize)]
pub struct VerifyQueryParams {
    #[serde(rename = "hub.mode")]
    pub mode:         String,
    #[serde(rename = "hub.challenge")]
    pub challenge:    String,
    #[serde(rename = "hub.verify_token")]
    pub verify_token: String,
}

/// Verification Endpoint (GET /api/v2/webhook/whatsapp)
/// Called by Meta to verify webhook subscription.
pub async fn whatsapp_webhook_verify(
    State(state): State<AppState>,
    Query(params): Query<VerifyQueryParams>,
) -> Result<String, StatusCode> {
    // A-60: an unset verify token used to match an empty one (fail open). It must be configured and match.
    let configured = &state.config.whatsapp_verify_token;
    if params.mode == "subscribe" && !configured.is_empty() && params.verify_token == *configured {
        tracing::info!("WhatsApp webhook verified successfully");
        Ok(params.challenge)
    } else {
        tracing::warn!("WhatsApp webhook verification failed");
        Err(StatusCode::FORBIDDEN)
    }
}

// ── PAYLOAD TYPES ───────────────────────────────────────────

#[derive(Deserialize, Debug)]
pub struct WhatsAppPayload {
    pub object: String,
    pub entry:  Vec<WhatsAppEntry>,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppEntry {
    pub id:      String,
    pub changes: Vec<WhatsAppChange>,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppChange {
    pub value: WhatsAppValue,
    pub field: String,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppValue {
    pub messaging_product: String,
    pub metadata:          Option<WhatsAppMetadata>,
    pub contacts:          Option<Vec<WhatsAppContact>>,
    pub messages:          Option<Vec<WhatsAppMessage>>,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppMetadata {
    pub display_phone_number: String,
    pub phone_number_id:      String,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppContact {
    pub profile: WhatsAppProfile,
    pub wa_id:   String,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppProfile {
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppMessage {
    pub from:      String,
    pub id:        String,
    pub timestamp: String,
    pub text:      Option<WhatsAppText>,
    #[serde(rename = "type")]
    pub msg_type:  String,
}

#[derive(Deserialize, Debug)]
pub struct WhatsAppText {
    pub body: String,
}

/// Message Webhook Endpoint (POST /api/v2/webhook/whatsapp)
/// Handles incoming messages forwarded by Meta.
pub async fn whatsapp_webhook_message(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Result<StatusCode, AppError> {
    // A-60: messages were acted on as coming from whatever phone number the body named, with no proof the request
    // came from Meta, so anyone could speak to Senti as any user. Meta signs every delivery with the app secret
    // (X-Hub-Signature-256 over the raw body); unsigned or mis-signed deliveries are refused. Fails closed.
    let signature = headers.get("X-Hub-Signature-256").and_then(|v| v.to_str().ok()).unwrap_or("");
    let app_secret = std::env::var("WHATSAPP_APP_SECRET").unwrap_or_default();
    if !crate::auth::external_sig::verify_meta_signature(&app_secret, &body, signature) {
        tracing::warn!("WhatsApp webhook refused: missing or invalid X-Hub-Signature-256");
        return Err(AppError::Auth("WhatsApp webhook signature could not be verified".to_string()));
    }
    let payload: WhatsAppPayload = serde_json::from_slice(&body)
        .map_err(|e| AppError::Validation(format!("invalid WhatsApp payload: {e}")))?;
    for entry in payload.entry {
        for change in entry.changes {
            if change.field != "messages" {
                continue;
            }
            
            let val = change.value;
            let messages = match val.messages {
                Some(m) => m,
                None => continue,
            };

            let contacts = val.contacts.unwrap_or_default();
            
            for msg in messages {
                if msg.msg_type != "text" {
                    continue;
                }
                
                let text_body = match msg.text {
                    Some(t) => t.body,
                    None => continue,
                };
                
                let from = msg.from; // phone number (e.g. "254712345678")
                let msg_id = msg.id;

                // Deterministically hash the WhatsApp phone number to a user_hash
                let user_hash = crate::security::hashing::hash_pii(
                    &from,
                    &state.config.hash_salt,
                );

                // Auto-register user if first time
                let contact_name = contacts.iter()
                    .find(|c| c.wa_id == from)
                    .map(|c| c.profile.name.as_str())
                    .unwrap_or("WhatsApp User");

                sqlx::query!(
                    r#"INSERT INTO users (user_hash, tier, name_display)
                       VALUES ($1, 'personal', $2)
                       ON CONFLICT (user_hash) DO NOTHING"#,
                    user_hash,
                    contact_name,
                ).execute(&state.pg).await
                 .map_err(|e| AppError::Internal(e.to_string()))?;

                // Register and verify WhatsApp channel identity
                crate::omnichannel::identity::register_channel(
                    &user_hash,
                    "whatsapp",
                    &from,
                    &state.pg,
                ).await?;

                crate::omnichannel::identity::verify_channel(
                    "whatsapp",
                    &from,
                    &state.pg,
                ).await?;

                // Normalize incoming message to Senti event
                let command = crate::omnichannel::normalizer::parse_command(&text_body);
                let event_type = if command.is_some() {
                    crate::omnichannel::normalizer::EventType::Command
                } else {
                    crate::omnichannel::normalizer::EventType::TextMessage
                };

                let event = crate::omnichannel::normalizer::NormalizedEvent {
                    event_id: uuid::Uuid::new_v4(),
                    idempotency_key: format!("whatsapp-{}", msg_id),
                    user_hash: Some(user_hash),
                    channel_type: "whatsapp".to_string(),
                    channel_id: from.clone(),
                    conversation_id: None,
                    event_type,
                    text: Some(text_body),
                    attachments: vec![],
                    command,
                    raw_message_id: Some(msg_id.clone()),
                    timestamp: senti_chronos::Chronos.utc_now(),
                };

                // Dispatch to Senti core processor
                let result = crate::omnichannel::dispatcher::dispatch(&event, &state).await?;
                let response_text = result.response_text;

                // Send reply message back
                let client = reqwest::Client::new();
                let api_url = format!(
                    "https://graph.facebook.com/v19.0/{}/messages",
                    state.config.whatsapp_phone_number_id
                );
                
                let send_payload = serde_json::json!({
                    "messaging_product": "whatsapp",
                    "recipient_type": "individual",
                    "to": from,
                    "type": "text",
                    "text": {
                        "preview_url": false,
                        "body": response_text
                    }
                });

                if state.config.whatsapp_token.starts_with("senti_") {
                    tracing::info!(
                        "[WhatsApp Dev Mode] Would send WhatsApp to {}: {}",
                        from,
                        response_text
                    );
                } else {
                    let resp = client.post(&api_url)
                        .bearer_auth(&state.config.whatsapp_token)
                        .json(&send_payload)
                        .send()
                        .await;
                    match resp {
                        Ok(r) => {
                            let status = r.status();
                            let text = r.text().await.unwrap_or_default();
                            tracing::info!("WhatsApp API response status: {}, body: {}", status, text);
                        }
                        Err(e) => {
                            tracing::error!("Failed to send WhatsApp message: {}", e);
                        }
                    }
                }
            }
        }
    }

    Ok(StatusCode::OK)
}
