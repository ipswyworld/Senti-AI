use axum::{
    extract::{ws::{WebSocket, WebSocketUpgrade, Message}, Path, Query, State},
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

// ── USER-SCOPED SOCKET (notifications + audit-log push) ────────
//
// Real gap closed: notifications previously relied entirely on 60s
// polling (NotificationBell.jsx) despite this hub pattern already
// existing and working for chat. Same shape as ws_handler above, just
// subscribed to hub::subscribe_user() instead of a thread-keyed
// channel - no thread_id required, stays open across navigation.
pub async fn user_ws_handler(
    ws:              WebSocketUpgrade,
    headers:         axum::http::HeaderMap,
    Query(q):        Query<std::collections::HashMap<String, String>>,
    State(state):    State<AppState>,
) -> Response {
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

    let claims = match jwt::verify(&token, &state.config.jwt_secret) {
        Ok(c)  => c,
        Err(_) => {
            return axum::response::IntoResponse::into_response(
                (axum::http::StatusCode::UNAUTHORIZED, "Invalid token")
            );
        }
    };

    let user_hash = claims.sub.clone();
    ws.on_upgrade(move |socket| handle_user_socket(socket, user_hash))
}

async fn handle_user_socket(socket: WebSocket, user_hash: String) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = hub::subscribe_user(&user_hash);

    tracing::info!(user = %format!("{}...", &user_hash[..8.min(user_hash.len())]), "User WebSocket connected");

    let connected_msg = serde_json::to_string(&hub::UserEvent {
        event:   "connected".to_string(),
        payload: serde_json::json!({}),
    }).unwrap_or_default();
    if sender.send(Message::Text(connected_msg)).await.is_err() {
        return;
    }

    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) { break; }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::info!("User WebSocket disconnected");
}

// ── STAFF BROADCAST SOCKET (#214: ServiceHealth/NodeRegistry push) ─
//
// Same shape as user_ws_handler, but subscribes to hub::subscribe_staff()
// (the single unkeyed staff channel) instead of a per-user channel, and
// gates the upgrade on claims.tier == "staff" the same way
// require_staff_middleware gates /api/v2/admin/* — this route isn't
// under that prefix (it's a WS upgrade, not an admin REST call) so the
// tier check is done manually here rather than via that middleware.
pub async fn staff_ws_handler(
    ws:              WebSocketUpgrade,
    headers:         axum::http::HeaderMap,
    Query(q):        Query<std::collections::HashMap<String, String>>,
    State(state):    State<AppState>,
) -> Response {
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

    let claims = match jwt::verify(&token, &state.config.jwt_secret) {
        Ok(c)  => c,
        Err(_) => {
            return axum::response::IntoResponse::into_response(
                (axum::http::StatusCode::UNAUTHORIZED, "Invalid token")
            );
        }
    };

    if claims.tier != "staff" {
        return axum::response::IntoResponse::into_response(
            (axum::http::StatusCode::FORBIDDEN, "This endpoint requires a staff account.")
        );
    }

    ws.on_upgrade(move |socket| handle_staff_socket(socket))
}

async fn handle_staff_socket(socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = hub::subscribe_staff();

    tracing::info!("Staff WebSocket connected");

    let connected_msg = serde_json::to_string(&hub::UserEvent {
        event:   "connected".to_string(),
        payload: serde_json::json!({}),
    }).unwrap_or_default();
    if sender.send(Message::Text(connected_msg)).await.is_err() {
        return;
    }

    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) { break; }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::info!("Staff WebSocket disconnected");
}

// ── SYMBOL-SCOPED SOCKET (Track A5: real-time market tick streaming) ─
//
// Same shape/auth as user_ws_handler above, subscribed to
// hub::subscribe_symbol(symbol) instead of a per-user channel. Honest
// about the current data source: this socket connects and stays open
// regardless of whether TWELVEDATA_API_KEY is configured, but will only
// ever actually receive tick events once core/api/src/markets/mod.rs's
// run_tick_stream_loop has a real upstream feed to publish from (see
// that module's own header for the exact gating).
pub async fn market_ws_handler(
    ws:              WebSocketUpgrade,
    headers:         axum::http::HeaderMap,
    Path(symbol):    Path<String>,
    Query(q):        Query<std::collections::HashMap<String, String>>,
    State(state):    State<AppState>,
) -> Response {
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

    if jwt::verify(&token, &state.config.jwt_secret).is_err() {
        return axum::response::IntoResponse::into_response(
            (axum::http::StatusCode::UNAUTHORIZED, "Invalid token")
        );
    }

    ws.on_upgrade(move |socket| handle_market_socket(socket, symbol))
}

async fn handle_market_socket(socket: WebSocket, symbol: String) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = hub::subscribe_symbol(&symbol);

    tracing::info!(symbol = %symbol, "Market tick WebSocket connected");

    let connected_msg = serde_json::to_string(&serde_json::json!({
        "event": "connected",
        "symbol": symbol,
    })).unwrap_or_default();
    if sender.send(Message::Text(connected_msg)).await.is_err() {
        return;
    }

    let mut send_task = tokio::spawn(async move {
        while let Ok(tick) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&tick) {
                if sender.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) { break; }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::info!(symbol = %symbol, "Market tick WebSocket disconnected");
}
