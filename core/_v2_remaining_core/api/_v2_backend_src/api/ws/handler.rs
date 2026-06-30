use axum::{
    extract::{ws::{WebSocket, WebSocketUpgrade, Message}, Query, State},
    response::Response,
};
use serde::Deserialize;
use uuid::Uuid;
use futures::{SinkExt, StreamExt};
use crate::AppState;
use crate::auth::jwt;
use super::hub::{self, WsMessage};

#[derive(Deserialize)]
pub struct WsQuery {
    pub token:     String,
    pub thread_id: Uuid,
}

/// WebSocket upgrade handler.
/// Auth via Sec-WebSocket-Protocol header or ?token= query param.
pub async fn ws_handler(
    ws:              WebSocketUpgrade,
    headers:         axum::http::HeaderMap,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
    State(state):    State<AppState>,
) -> Response {
    let thread_id = match q.get("thread_id").and_then(|t| Uuid::parse_str(t).ok()) {
        Some(id) => id,
        None => {
            return axum::response::IntoResponse::into_response(
                (axum::http::StatusCode::BAD_REQUEST, "Missing or invalid thread_id")
            );
        }
    };

    let token = if let Some(t) = q.get("token") {
        t.clone()
    } else if let Some(proto) = headers.get("Sec-WebSocket-Protocol").and_then(|v| v.to_str().ok()) {
        proto.split(',')
            .map(|s| s.trim())
            .find(|s| !s.is_empty() && *s != "access_token" && *s != "token")
            .map(|s| s.to_string())
            .unwrap_or_default()
    } else {
        String::new()
    };

    // Validate JWT before upgrade
    let claims = match jwt::verify(&token, &state.config.jwt_secret) {
        Ok(c)  => c,
        Err(_) => {
            return axum::response::IntoResponse::into_response(
                (axum::http::StatusCode::UNAUTHORIZED, "Invalid token")
            );
        }
    };

    let user_hash = claims.sub.clone();

    ws.on_upgrade(move |socket| {
        handle_socket(socket, user_hash, thread_id)
    })
}

async fn handle_socket(socket: WebSocket, user_hash: String, thread_id: Uuid) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = hub::subscribe(thread_id);

    tracing::info!(
        user = %format!("{}...", &user_hash[..8]),
        thread = %thread_id,
        "WebSocket connected"
    );

    // Send connected event
    let connected_msg = serde_json::to_string(&WsMessage {
        event:     "connected".to_string(),
        thread_id,
        payload:   serde_json::json!({"thread_id": thread_id}),
    }).unwrap_or_default();

    if sender.send(Message::Text(connected_msg)).await.is_err() {
        return;
    }

    // Spawn task: forward broadcast messages to this client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    // Receive messages from client (ping/pong + close detection)
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Close(_) => break,
                Message::Ping(_d)  => {
                    // Pong handled automatically by axum
                    tracing::debug!("WebSocket ping from thread {}", thread_id);
                }
                Message::Text(t) => {
                    // Client messages: currently passive (server pushes)
                    tracing::debug!("WS text from client: {}", &t[..t.len().min(50)]);
                }
                _ => {}
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::info!(thread = %thread_id, "WebSocket disconnected");
}
