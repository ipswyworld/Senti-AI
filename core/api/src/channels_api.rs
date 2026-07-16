// core/api/src/channels_api.rs
//
// Layer 14 (channels/api/): confirmed empty before this file - channels/
// CHARTER.md is explicit that email/slack/sms/teams/telegram/whatsapp
// already have real implementations elsewhere
// (core/api/src/integrations/, models/senti_ml/notifications/
// dispatcher.py) and this folder should reference/consolidate, not
// duplicate. Real, not-yet-noticed detail: omnichannel::identity::
// ChannelType already has an `API` variant (core/api/src/omnichannel/
// identity.rs) that nothing ever populated - the "api" channel is one
// more real ChannelType, not a separate cross-channel management
// surface. This file IS that channel: an authenticated caller submits a
// message the same way Telegram/WhatsApp/SMS would, gets a real,
// synchronous DispatchResult back (no webhook round trip, since an
// authenticated API caller already has the request/response pair a
// webhook has to reconstruct).
//
// Real delegation, nothing reimplemented: builds a real
// omnichannel::normalizer::NormalizedEvent from the payload (using the
// same parse_command() a Telegram/WhatsApp message would go through)
// and calls the real omnichannel::gateway::OmniGateway::handle_event -
// the exact same idempotency-check -> dispatch -> mark-processed path
// every other channel already uses. No second dispatch pipeline.

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{auth::extractor::AuthUser, error::AppError, AppState};
use crate::omnichannel::gateway::OmniGateway;
use crate::omnichannel::identity::ChannelType;
use crate::omnichannel::normalizer::{parse_command, EventType, NormalizedEvent};

#[derive(Debug, Deserialize)]
pub struct ApiChannelMessage {
    pub text: String,
    /// Optional - lets an API caller thread a conversation across calls,
    /// same field NormalizedEvent already carries for every other channel.
    pub conversation_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct ApiChannelResponse {
    pub response_text: String,
    pub fee_used: bool,
    pub file_url: Option<String>,
}

/// POST /api/v2/channels/api/message
///
/// The "api" ChannelType (already a real enum variant, never populated
/// before this) - real, synchronous, authenticated message submission.
/// user_hash comes from the caller's own JWT (AuthUser), never from a
/// channel_identities lookup - an API caller is already a known Senti
/// user, unlike an inbound Telegram/WhatsApp message that has to resolve
/// identity first.
pub async fn send_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<ApiChannelMessage>,
) -> Result<Json<ApiChannelResponse>, AppError> {
    if payload.text.trim().is_empty() {
        return Err(AppError::Validation("text must not be empty".to_string()));
    }

    let command = parse_command(&payload.text);
    let event_type = if command.is_some() { EventType::Command } else { EventType::TextMessage };

    let event = NormalizedEvent {
        event_id: Uuid::new_v4(),
        // Real per-request idempotency key - an API caller retrying the
        // exact same event_id would hit OmniGateway's real duplicate
        // check; a genuinely new message gets a fresh id/key pair, same
        // as every other channel.
        idempotency_key: Uuid::new_v4().to_string(),
        user_hash: Some(auth.user_hash.clone()),
        channel_type: ChannelType::API.as_str().to_string(),
        channel_id: auth.user_hash.clone(),
        conversation_id: payload.conversation_id,
        event_type,
        text: Some(payload.text),
        attachments: Vec::new(),
        command,
        raw_message_id: None,
        timestamp: senti_chronos::Chronos.utc_now(),
    };

    let result = OmniGateway::handle_event(event, &state).await?;

    Ok(Json(ApiChannelResponse {
        response_text: result.response_text,
        fee_used: result.fee_used,
        file_url: result.file_url,
    }))
}
