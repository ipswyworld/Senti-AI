use tracing_subscriber::{
    layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, fmt,
};
use opentelemetry::{global, trace::TracerProvider as _, KeyValue};
use opentelemetry_sdk::{trace as sdktrace, Resource};
use opentelemetry_otlp::WithExportConfig;

/// Track 3 Wave 3.6: builds a real OTLP tracer exporting to Jaeger/Tempo
/// (via `OTLP_ENDPOINT`, defaulting to the `jaeger` docker-compose
/// service's OTLP gRPC receiver on 4317) — replaces the request-ID-only
/// correlation Wave 2.15 shipped with actual cross-service span
/// propagation. Returns `None` (falling back to logging-only, exactly
/// Wave 2.15's prior behavior) if the OTLP pipeline fails to install —
/// a tracing backend being briefly unreachable must never prevent the
/// service itself from starting.
fn init_otlp_tracer(service_name: &str) -> Option<sdktrace::Tracer> {
    let otlp_endpoint = std::env::var("OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://127.0.0.1:4317".to_string());

    let exporter = opentelemetry_otlp::new_exporter()
        .tonic()
        .with_endpoint(otlp_endpoint);

    // opentelemetry-otlp 0.17 (P0-5 upgrade off tonic 0.11) returns a TracerProvider from install_batch; the tracer
    // comes from it, and the provider is registered globally so spans are flushed through it.
    let provider = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(exporter)
        .with_trace_config(
            sdktrace::Config::default()
                .with_sampler(sdktrace::Sampler::AlwaysOn)
                .with_id_generator(sdktrace::RandomIdGenerator::default())
                .with_resource(Resource::new(vec![KeyValue::new("service.name", service_name.to_string())])),
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)
        .map_err(|e| tracing::warn!("OTLP tracer pipeline failed to install ({}) — continuing with logging-only tracing, no cross-service spans", e))
        .ok()?;
    global::set_tracer_provider(provider.clone());
    Some(provider.tracer(service_name.to_string()))
}

pub fn init(env: &str) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            if env == "production" {
                EnvFilter::new("warn,backend=info,core=info")
            } else {
                EnvFilter::new("info,backend=debug,core=debug")
            }
        });

    if env == "production" {
        let otel_layer = init_otlp_tracer("senti-backend").map(|tracer| {
            global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());
            tracing_opentelemetry::layer().with_tracer(tracer)
        });
        // JSON structured logs for production (Grafana Loki ingestion)
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().json().with_current_span(true))
            .with(otel_layer)
            .init();
    } else {
        let otel_layer = init_otlp_tracer("senti-backend").map(|tracer| {
            global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());
            tracing_opentelemetry::layer().with_tracer(tracer)
        });
        // Human-readable for dev
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_target(true))
            .with(otel_layer)
            .init();
    }
}
