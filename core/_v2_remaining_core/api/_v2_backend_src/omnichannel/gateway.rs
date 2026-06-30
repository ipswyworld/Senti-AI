use sqlx::PgPool;
use uuid::Uuid;
use crate::AppState;
use crate::error::AppError;
use crate::omnichannel::normalizer::{NormalizedEvent, EventType};
use crate::omnichannel::dispatcher::{dispatch, DispatchResult};

pub struct OmniGateway;

impl OmniGateway {
    pub async fn handle_event(
        event: NormalizedEvent,
        state: &AppState,
    ) -> Result<DispatchResult, AppError> {
        // Check idempotency in database using idempotency_key
        let is_duplicate = sqlx::query_scalar!(
            "SELECT 1 FROM omni_events WHERE idempotency_key = $1",
            event.idempotency_key
        )
        .fetch_optional(&state.pg)
        .await
        .unwrap_or(None)
        .is_some();

        if is_duplicate {
            return Err(AppError::Internal("Duplicate event detected".to_string()));
        }

        // Insert event into omni_events
        let payload_json = serde_json::to_value(&event).unwrap_or(serde_json::Value::Null);
        sqlx::query!(
            r#"INSERT INTO omni_events
               (event_id, idempotency_key, user_hash, channel_type, channel_id, conversation_id, event_type, payload, raw_message_id, processed)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, FALSE)"#,
            event.event_id,
            event.idempotency_key,
            event.user_hash,
            event.channel_type,
            event.channel_id,
            event.conversation_id,
            format!("{:?}", event.event_type),
            payload_json,
            event.raw_message_id,
        )
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        // Dispatch
        let res = dispatch(&event, state).await?;

        // Mark processed
        sqlx::query!(
            "UPDATE omni_events SET processed = TRUE WHERE event_id = $1",
            event.event_id
        )
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(res)
    }
}
