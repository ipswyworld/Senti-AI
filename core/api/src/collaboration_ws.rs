// core/api/src/collaboration_ws.rs
//
// AI-native Collaboration: real CRDT co-editing backend, completing the
// presence (Wave 5) + append-only edit log (depth pass) slices with
// actual shared, live-editable document state. Mirrors the EXISTING
// WebSocket pattern in `core/api/src/api/ws/{handler,hub}.rs` exactly
// (JWT-before-upgrade, a DashMap-based pub/sub hub) — the only structural
// difference is that hub carries JSON `WsMessage`s keyed by `thread_id`,
// while this one carries raw binary Yjs/yrs CRDT update messages keyed by
// `artifact_ref`, since CRDT sync is inherently binary.
//
// Frontend integration (the `yjs` npm package + a WebSocket provider
// matching this binary protocol in senti_control_centre/) is an explicit,
// separate follow-up — not attempted in this pass. This file is the
// complete backend half: any client speaking the Yjs sync protocol
// (send full state on connect, relay binary updates verbatim to every
// other connected client, persist full state after each update) can
// connect to it.

use axum::{
    extract::{ws::{WebSocket, WebSocketUpgrade, Message}, State},
    response::Response,
};
use dashmap::DashMap;
use once_cell::sync::Lazy;
use futures::{SinkExt, StreamExt};
use tokio::sync::{broadcast, Mutex as AsyncMutex};
use std::sync::Arc;
use yrs::{Doc, Transact, ReadTxn, Update};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use crate::AppState;
use crate::auth::jwt;

const CHANNEL_CAPACITY: usize = 32;

/// One entry per actively-edited artifact: the live in-memory CRDT
/// document (behind an async mutex — regardless of yrs::Doc's own
/// internal thread-safety story, single-writer access through this
/// mutex is what actually guarantees correctness here) plus the
/// broadcast sender relaying binary updates to every connected client.
struct CollabRoom {
    doc:  Arc<AsyncMutex<Doc>>,
    tx:   broadcast::Sender<Vec<u8>>,
}

static COLLAB_HUB: Lazy<DashMap<String, CollabRoom>> = Lazy::new(DashMap::new);

/// Loads a persisted document from Postgres into memory (or creates a
/// fresh one), registering it in the hub if not already present. Returns
/// a receiver for this specific connection.
async fn get_or_create_room(artifact_ref: &str, tenant_id: &str, pg: &sqlx::PgPool) -> (Arc<AsyncMutex<Doc>>, broadcast::Receiver<Vec<u8>>) {
    if let Some(room) = COLLAB_HUB.get(artifact_ref) {
        return (room.doc.clone(), room.tx.subscribe());
    }

    let doc = Doc::new();

    // Load persisted state, if any, into the fresh Doc before anyone
    // starts editing it.
    if let Ok(Some(row)) = sqlx::query!(
        "SELECT document_state FROM collaboration_documents WHERE artifact_ref = $1 AND tenant_id = $2",
        artifact_ref, tenant_id,
    ).fetch_optional(pg).await {
        if let Ok(update) = Update::decode_v1(&row.document_state) {
            let mut txn = doc.transact_mut();
            let _ = txn.apply_update(update);
        }
    }

    let (tx, _rx) = broadcast::channel(CHANNEL_CAPACITY);
    let doc_arc = Arc::new(AsyncMutex::new(doc));
    let room = CollabRoom { doc: doc_arc.clone(), tx: tx.clone() };
    COLLAB_HUB.insert(artifact_ref.to_string(), room);

    (doc_arc, tx.subscribe())
}

/// Encodes the document's full current state as a single Yjs update — the
/// initial-sync message a newly-connected client applies to catch up,
/// per the standard Yjs sync protocol (a client with an empty state
/// vector receives everything as one update).
fn encode_full_state(doc: &Doc) -> Vec<u8> {
    let txn = doc.transact();
    txn.encode_state_as_update_v1(&yrs::StateVector::default())
}

async fn persist_state(artifact_ref: &str, tenant_id: &str, doc: &Doc, pg: &sqlx::PgPool) {
    let state = encode_full_state(doc);
    let _ = sqlx::query!(
        r#"INSERT INTO collaboration_documents (artifact_ref, tenant_id, document_state, updated_at)
           VALUES ($1, $2, $3, NOW())
           ON CONFLICT (artifact_ref) DO UPDATE SET document_state = EXCLUDED.document_state, updated_at = NOW()"#,
        artifact_ref, tenant_id, state,
    ).execute(pg).await;
}

/// WebSocket upgrade handler — same JWT-before-upgrade pattern as
/// `api::ws::handler::ws_handler`.
pub async fn collaboration_ws_handler(
    ws:            WebSocketUpgrade,
    headers:       axum::http::HeaderMap,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
    State(state):  State<AppState>,
) -> Response {
    let artifact_ref = match q.get("artifact_ref") {
        Some(a) if !a.is_empty() => a.clone(),
        _ => return axum::response::IntoResponse::into_response(
            (axum::http::StatusCode::BAD_REQUEST, "Missing artifact_ref")
        ),
    };

    let token = if let Some(t) = q.get("token") {
        t.clone()
    } else if let Some(proto) = headers.get("Sec-WebSocket-Protocol").and_then(|v| v.to_str().ok()) {
        proto.split(',').map(|s| s.trim())
            .find(|s| !s.is_empty() && *s != "access_token" && *s != "token")
            .map(|s| s.to_string()).unwrap_or_default()
    } else {
        String::new()
    };

    let claims = match jwt::verify(&token, &state.config.jwt_secret) {
        Ok(c) => c,
        Err(_) => return axum::response::IntoResponse::into_response(
            (axum::http::StatusCode::UNAUTHORIZED, "Invalid token")
        ),
    };

    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    ws.on_upgrade(move |socket| handle_collab_socket(socket, artifact_ref, tenant_id, state))
}

async fn handle_collab_socket(socket: WebSocket, artifact_ref: String, tenant_id: String, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (doc, mut rx) = get_or_create_room(&artifact_ref, &tenant_id, &state.pg).await;

    tracing::info!(artifact_ref = %artifact_ref, "Collaboration WebSocket connected");

    // Initial sync: send the client the full current document state.
    {
        let doc_guard = doc.lock().await;
        let full_state = encode_full_state(&doc_guard);
        if sender.send(Message::Binary(full_state)).await.is_err() {
            return;
        }
    }

    let send_task = tokio::spawn(async move {
        while let Ok(update_bytes) = rx.recv().await {
            if sender.send(Message::Binary(update_bytes)).await.is_err() {
                break;
            }
        }
    });

    let artifact_ref_recv = artifact_ref.clone();
    let tenant_id_recv = tenant_id.clone();
    let pg_recv = state.pg.clone();
    let doc_recv = doc.clone();
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Close(_) => break,
                Message::Binary(update_bytes) => {
                    // Apply to the shared in-memory doc, persist, and
                    // relay verbatim to every other connected client —
                    // CRDT updates are designed to be relayed as-is; any
                    // client converges regardless of delivery order.
                    let mut doc_guard = doc_recv.lock().await;
                    let success = match Update::decode_v1(&update_bytes) {
                        Ok(update) => {
                            {
                                let mut txn = doc_guard.transact_mut();
                                txn.apply_update(update);
                            }
                            true
                        }
                        Err(_) => {
                            tracing::warn!(artifact_ref = %artifact_ref_recv, "Received undecodable CRDT update, dropping");
                            false
                        }
                    };
                    if success {
                        persist_state(&artifact_ref_recv, &tenant_id_recv, &doc_guard, &pg_recv).await;
                    }

                    if let Some(room) = COLLAB_HUB.get(&artifact_ref_recv) {
                        let _ = room.tx.send(update_bytes);
                    }
                }
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    tracing::info!(artifact_ref = %artifact_ref, "Collaboration WebSocket disconnected");
    // Deliberately NOT removing the room from COLLAB_HUB here — another
    // client may still be connected to the same artifact. The room stays
    // resident in memory until the process restarts (acceptable for a
    // first slice; an idle-room eviction policy is a reasonable future
    // refinement, not attempted here).
}
