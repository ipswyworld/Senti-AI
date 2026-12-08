use prometheus::{
    register_counter_vec, register_histogram_vec,
    CounterVec, HistogramVec, Gauge, Encoder, TextEncoder,
};
use once_cell::sync::Lazy;

// ── REQUEST METRICS ───────────────────────────────────────────

pub static REQUESTS_TOTAL: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_requests_total",
        "Total requests processed",
        &["mode", "intent", "status"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static REQUEST_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_request_duration_ms",
        "Request duration in milliseconds",
        &["mode", "intent"],
        vec![5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0,
             1000.0, 2500.0, 5000.0, 10000.0, 30000.0]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── FEE METRICS ───────────────────────────────────────────────

pub static FEE_EXECUTIONS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_fee_executions_total",
        "FEE formula executions",
        &["formula", "complete"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static FEE_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_fee_duration_ms",
        "FEE execution duration",
        &["formula"],
        vec![0.1, 0.5, 1.0, 5.0, 10.0, 50.0]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── ML METRICS ────────────────────────────────────────────────

pub static ML_CALLS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_ml_calls_total",
        "ML worker calls",
        &["worker", "status"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static ML_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_ml_duration_ms",
        "ML worker call duration",
        &["worker"],
        vec![100.0, 500.0, 1000.0, 5000.0, 10000.0, 30000.0]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// Phase 2 (infra roadmap): real AI Cost Tracker - previously MISSING per the capability
// audit (ML_CALLS/ML_DURATION above existed but were never wired to a real call site
// anywhere in the codebase - confirmed zero usages before this pass; wired into
// adapters/inference_client.rs alongside this new counter). Self-hosted models (Ollama-
// backed workers, per this project's Kenya-critical LLM infra) have no per-token vendor
// bill to read back - token VOLUME is the real, honestly-measurable signal; converting it
// to an estimated $ figure (admin.rs's ai_cost endpoint) uses an admin-configurable
// $/1k-tokens rate rather than a fabricated precise cost, since GPU-amortized cost per
// token isn't something this process can know on its own.
pub static AI_TOKENS_TOTAL: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_ai_tokens_total",
        "Total tokens consumed by AI model calls, by model version",
        &["model"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// Real signal for infrastructure/prometheus/rules/senti_slo_alerts.yml's
// SentiKafkaDLQWriteRate alert - incremented in kafka/consumer.rs::write_to_dlq alongside
// the real kafka_dlq Postgres row (migrations/20250101000074_kafka_dlq.sql).
pub static KAFKA_DLQ_WRITES: Lazy<prometheus::Counter> = Lazy::new(|| {
    prometheus::register_counter!(
        "kafka_dlq_writes_total",
        "Total messages written to the Kafka audit-sink dead-letter queue"
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── SAFETY METRICS ────────────────────────────────────────────

pub static SAFETY_EVENTS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_safety_events_total",
        "Safety gate events",
        &["event_type"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── MEMORY METRICS ────────────────────────────────────────────

pub static MEMORY_OPS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_memory_ops_total",
        "Memory tier operations",
        &["tier", "operation", "status"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── AUTH METRICS ──────────────────────────────────────────────

pub static AUTH_EVENTS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_auth_events_total",
        "Auth events",
        &["event", "tier"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static RATE_LIMIT_HITS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_rate_limit_hits_total",
        "Rate limit exceeded events",
        &["tier"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── RUNTIME METRICS ───────────────────────────────────────────

pub static WS_CONNECTIONS: Lazy<Gauge> = Lazy::new(|| {
    prometheus::register_gauge!(
        "senti_websocket_connections_active",
        "Active WebSocket connections"
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static ACTIVE_THREADS: Lazy<Gauge> = Lazy::new(|| {
    prometheus::register_gauge!(
        "senti_chat_threads_active",
        "Active chat threads"
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// Real automated secret-rotation detection: key_rotation_log's
// next_due_at was previously write-only (record_key_rotation just logs
// that a human rotated something and when it's next due) with nothing
// ever reading it back to check "is anything overdue right now" — no
// automated/scheduled rotation-tracking existed at all. Polled by a real
// background task (main.rs) rather than left for a human to remember to
// query. Actual re-keying stays a deliberate human action (rotating a
// live JWT/DB/KMS secret automatically has real outage blast radius) -
// this closes the automated-detection half honestly, not the
// automated-re-keying half.
pub static SECRET_ROTATIONS_OVERDUE: Lazy<Gauge> = Lazy::new(|| {
    prometheus::register_gauge!(
        "senti_secret_rotations_overdue",
        "Count of key_rotation_log entries past their next_due_at with no newer rotation recorded"
    )
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

// ── FLEET RUNTIME METRICS (Layer 18 fix) ───────────────────────
// Real counters for senti_fleet_runtime's pool/scheduler/resource_manager
// - previously dormant (zero Cargo dependency from core/api), now wired
// via core/api/src/runtime_ops.rs.

pub static FLEET_DISPATCH_DECISIONS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_fleet_dispatch_decisions_total",
        "Fleet scheduler dispatch decisions",
        &["agent_role", "decision"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static FLEET_POOL_BORROW_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "senti_fleet_pool_borrow_duration_ms",
        "Time a pool slot was held before being returned",
        &["agent_role"],
        vec![10.0, 50.0, 100.0, 300.0, 1000.0, 5000.0]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub static FLEET_QUOTA_REJECTIONS: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "senti_fleet_quota_rejections_total",
        "Tenant requests rejected for being over their fleet concurrency quota",
        &["tenant_id"]
    )
    // `register_*!` only fails if a metric of this name was already
    // registered with different help text/label names (a
    // duplicate-registration programmer error) — not a runtime condition
    // reachable from request traffic. Each of these `Lazy` statics
    // evaluates its closure exactly once, at first access.
    .expect("metric registration must succeed at process startup — duplicate/mismatched registration is a code bug")
});

pub fn record_fleet_dispatch(agent_role: &str, decision: &str) {
    FLEET_DISPATCH_DECISIONS.with_label_values(&[agent_role, decision]).inc();
}

pub fn record_fleet_borrow_duration(agent_role: &str, duration_ms: f64) {
    FLEET_POOL_BORROW_DURATION.with_label_values(&[agent_role]).observe(duration_ms);
}

pub fn record_fleet_quota_rejection(tenant_id: &str) {
    FLEET_QUOTA_REJECTIONS.with_label_values(&[tenant_id]).inc();
}

// ── RENDER METRICS ────────────────────────────────────────────

pub fn render() -> Vec<u8> {
    let encoder = TextEncoder::new();
    let families = prometheus::gather();
    let mut out = Vec::new();
    encoder.encode(&families, &mut out).unwrap_or(());
    out
}

/// Real AI Cost Tracker read path (Phase 2, infra roadmap): reads the live in-process
/// Prometheus registry directly (no HTTP self-call, no Prometheus server dependency) and
/// returns cumulative senti_ai_tokens_total, summed per `model` label. Counter values reset
/// on process restart (standard Prometheus counter semantics) - admin.rs's caller is
/// expected to note that alongside whatever $ estimate it derives from this.
pub fn ai_token_totals_by_model() -> Vec<(String, f64)> {
    let families = prometheus::gather();
    let mut totals: std::collections::HashMap<String, f64> = std::collections::HashMap::new();

    for family in families {
        if family.get_name() != "senti_ai_tokens_total" {
            continue;
        }
        for metric in family.get_metric() {
            let model = metric.get_label().iter()
                .find(|l| l.get_name() == "model")
                .map(|l| l.get_value().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            *totals.entry(model).or_insert(0.0) += metric.get_counter().value();   // prometheus 0.14 / protobuf 3 getter
        }
    }

    totals.into_iter().collect()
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
