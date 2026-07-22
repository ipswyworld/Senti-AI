use dashmap::DashMap;
use once_cell::sync::Lazy;
use tokio::sync::broadcast;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

const CHANNEL_CAPACITY: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsMessage {
    pub event:      String,
    pub thread_id:  Uuid,
    pub payload:    serde_json::Value,
}

/// Global hub: thread_id → broadcast sender
/// All WebSocket connections for a thread receive messages.
static HUB: Lazy<DashMap<Uuid, broadcast::Sender<WsMessage>>> =
    Lazy::new(DashMap::new);

pub fn subscribe(thread_id: Uuid) -> broadcast::Receiver<WsMessage> {
    HUB.entry(thread_id)
        .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
        .subscribe()
}

pub fn publish(thread_id: Uuid, msg: WsMessage) {
    if let Some(tx) = HUB.get(&thread_id) {
        // Ignore send errors — receiver may have disconnected
        let _ = tx.send(msg);
    }
}

pub fn remove_thread(thread_id: &Uuid) {
    HUB.remove(thread_id);
}

pub fn active_threads() -> usize {
    HUB.len()
}

// ── USER-SCOPED HUB ────────────────────────────────────────────
//
// Real fix for a gap found during the architecture review: notifications
// were delivered purely by 60s client polling (NotificationBell.jsx)
// even though this exact broadcast-hub pattern already existed and was
// proven for chat. audit_chain_log writes similarly had no live-push
// path. The chat hub above is keyed by thread_id (a client only ever
// watches one thread's socket at a time); notifications/audit events
// aren't thread-scoped, they're per-user, so this is a second, parallel
// hub rather than overloading the thread-keyed one - different
// subscription lifetime (a user's notification socket stays open across
// navigation, not just while one thread is open) and a different
// message shape (no thread_id to attach to a notification or an audit
// entry).

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserEvent {
    pub event:   String, // "notification" | "audit_entry"
    pub payload: serde_json::Value,
}

static USER_HUB: Lazy<DashMap<String, broadcast::Sender<UserEvent>>> =
    Lazy::new(DashMap::new);

pub fn subscribe_user(user_hash: &str) -> broadcast::Receiver<UserEvent> {
    USER_HUB.entry(user_hash.to_string())
        .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
        .subscribe()
}

/// Fire-and-forget push to a user's live socket, if one is connected.
/// No-op (not an error) if the user has no open socket right now - the
/// real, persisted record (notification_log row, audit_chain_log row)
/// already exists independent of whether anyone was listening live;
/// this is purely the real-time delivery layer on top of that.
pub fn publish_user(user_hash: &str, event: UserEvent) {
    if let Some(tx) = USER_HUB.get(user_hash) {
        let _ = tx.send(event);
    }
}

pub fn remove_user(user_hash: &str) {
    USER_HUB.remove(user_hash);
}

// ── STAFF BROADCAST HUB ─────────────────────────────────────────
//
// Real fix for #214: ServiceHealth.tsx/NodeRegistry.tsx polled
// `refetchInterval: 15_000` with no live-push path even though this
// broadcast-hub pattern already existed twice above. Unlike USER_HUB
// (keyed per-user, because notifications/audit entries are addressed to
// one person), staff health/node events are the same for every
// connected staff member — a single unkeyed global channel is the
// right shape here, not a DashMap keyed by something that would just
// be "staff" for everyone.
static STAFF_HUB: Lazy<broadcast::Sender<UserEvent>> =
    Lazy::new(|| broadcast::channel(CHANNEL_CAPACITY).0);

pub fn subscribe_staff() -> broadcast::Receiver<UserEvent> {
    STAFF_HUB.subscribe()
}

/// Fire-and-forget push to every connected staff socket. No-op if no
/// staff member currently has the socket open — the underlying data
/// (system health cache, node registry) is still queryable via the
/// existing polled REST endpoints regardless.
pub fn publish_staff(event: UserEvent) {
    let _ = STAFF_HUB.send(event);
}

// ── SYMBOL-SCOPED HUB (real-time market tick streaming) ─────────
//
// Track A5: mirrors USER_HUB's exact shape, keyed by ticker symbol
// instead of user_hash. core/api/src/markets/mod.rs's
// run_tick_stream_loop is the only real publisher today (fed from Twelve
// Data's WS price feed when TWELVEDATA_API_KEY is configured); this hub
// itself has zero dependency on that being configured — subscribing to a
// symbol with no active feed simply means the receiver never sees a
// message, the same honest "no data yet" behaviour as an unopened
// USER_HUB channel, not an error.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickEvent {
    pub symbol:    String,
    pub price:     f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

static SYMBOL_HUB: Lazy<DashMap<String, broadcast::Sender<TickEvent>>> =
    Lazy::new(DashMap::new);

pub fn subscribe_symbol(symbol: &str) -> broadcast::Receiver<TickEvent> {
    SYMBOL_HUB.entry(symbol.to_uppercase())
        .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
        .subscribe()
}

/// Fire-and-forget push of a tick to every socket currently subscribed
/// to `symbol`. No-op (not an error) if nobody is listening.
pub fn publish_symbol(symbol: &str, event: TickEvent) {
    if let Some(tx) = SYMBOL_HUB.get(&symbol.to_uppercase()) {
        let _ = tx.send(event);
    }
}

pub fn remove_symbol(symbol: &str) {
    SYMBOL_HUB.remove(&symbol.to_uppercase());
}
