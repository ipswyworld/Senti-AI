use prometheus::{
    register_counter_vec, register_histogram_vec, register_gauge,
    CounterVec, HistogramVec, Gauge, Encoder, TextEncoder,
};
use once_cell::sync::Lazy;

// ── REQUEST METRICS ───────────────────────────────────────────

pub static REQUESTS_TOTAL: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_requests_total",
        "Total requests processed",
        &["mode", "intent", "status"]
    ).unwrap()
});

pub static REQUEST_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_request_duration_ms",
        "Request duration in milliseconds",
        &["mode", "intent"],
        vec![5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0,
             1000.0, 2500.0, 5000.0, 10000.0, 30000.0]
    ).unwrap()
});

// ── FEE METRICS ───────────────────────────────────────────────

pub static FEE_EXECUTIONS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_fee_executions_total",
        "FEE formula executions",
        &["formula", "complete"]
    ).unwrap()
});

pub static FEE_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_fee_duration_ms",
        "FEE execution duration",
        &["formula"],
        vec![0.1, 0.5, 1.0, 5.0, 10.0, 50.0]
    ).unwrap()
});

// ── ML METRICS ────────────────────────────────────────────────

pub static ML_CALLS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_ml_calls_total",
        "ML worker calls",
        &["worker", "status"]
    ).unwrap()
});

pub static ML_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_ml_duration_ms",
        "ML worker call duration",
        &["worker"],
        vec![100.0, 500.0, 1000.0, 5000.0, 10000.0, 30000.0]
    ).unwrap()
});

// ── SAFETY METRICS ────────────────────────────────────────────

pub static SAFETY_EVENTS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_safety_events_total",
        "Safety gate events",
        &["event_type"]
    ).unwrap()
});

// ── MEMORY METRICS ────────────────────────────────────────────

pub static MEMORY_OPS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_memory_ops_total",
        "Memory tier operations",
        &["tier", "operation", "status"]
    ).unwrap()
});

// ── AUTH METRICS ──────────────────────────────────────────────

pub static AUTH_EVENTS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_auth_events_total",
        "Auth events",
        &["event", "tier"]
    ).unwrap()
});

pub static RATE_LIMIT_HITS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_rate_limit_hits_total",
        "Rate limit exceeded events",
        &["tier"]
    ).unwrap()
});

// ── RUNTIME METRICS ───────────────────────────────────────────

pub static WS_CONNECTIONS: Lazy<Gauge> = Lazy::new(|| {
    prometheus::register_gauge!(
        "senti_websocket_connections_active",
        "Active WebSocket connections"
    ).unwrap()
});

pub static ACTIVE_THREADS: Lazy<Gauge> = Lazy::new(|| {
    prometheus::register_gauge!(
        "senti_chat_threads_active",
        "Active chat threads"
    ).unwrap()
});

// ── RENDER METRICS ────────────────────────────────────────────

pub fn render() -> Vec<u8> {
    let encoder = TextEncoder::new();
    let families = prometheus::gather();
    let mut out = Vec::new();
    encoder.encode(&families, &mut out).unwrap_or(());
    out
}

// ── HELPERS ───────────────────────────────────────────────────

pub fn record_request(mode: &str, intent: &str, status: &str, latency_ms: f64) {
    REQUESTS_TOTAL.with_label_values(&[mode, intent, status]).inc();
    REQUEST_DURATION.with_label_values(&[mode, intent]).observe(latency_ms);
}

pub fn record_fee(formula: &str, complete: bool, latency_ms: f64) {
    let complete_str = if complete { "true" } else { "false" };
    FEE_EXECUTIONS.with_label_values(&[formula, complete_str]).inc();
    FEE_DURATION.with_label_values(&[formula]).observe(latency_ms);
}

pub fn record_ml_call(worker: &str, success: bool, latency_ms: f64) {
    let status = if success { "ok" } else { "error" };
    ML_CALLS.with_label_values(&[worker, status]).inc();
    ML_DURATION.with_label_values(&[worker]).observe(latency_ms);
}

pub fn record_safety(event_type: &str) {
    SAFETY_EVENTS.with_label_values(&[event_type]).inc();
}

pub fn record_auth(event: &str, tier: &str) {
    AUTH_EVENTS.with_label_values(&[event, tier]).inc();
}
