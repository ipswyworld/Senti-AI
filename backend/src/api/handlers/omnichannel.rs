// backend/src/api/handlers/omnichannel.rs
// Phase G omnichannel registration handler

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::extractor::AuthUser};

#[derive(Debug, Deserialize)]
pub struct RegisterChannelRequest {
    pub channel_type: String,
    pub channel_id:   String,
}

#[derive(Debug, Serialize)]
pub struct RegisterChannelResponse {
    pub success: bool,
    pub message: String,
}

pub async fn register_channel_identity(
    State(state): State<AppState>,
    auth:        AuthUser,
    Json(payload): Json<RegisterChannelRequest>,
) -> Result<Json<RegisterChannelResponse>, AppError> {
    crate::omnichannel::identity::register_channel(
        &auth.user_hash,
        &payload.channel_type,
        &payload.channel_id,
        &state.pg,
    ).await?;
    
    Ok(Json(RegisterChannelResponse {
        success: true,
        message: "Channel identity registered successfully".to_string(),
    }))
}
