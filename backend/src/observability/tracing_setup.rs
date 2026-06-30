use tracing_subscriber::{
    layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, fmt,
};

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
        // JSON structured logs for production (Grafana Loki ingestion)
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().json().with_current_span(true))
            .init();
    } else {
        // Human-readable for dev
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_target(true))
            .init();
    }
}
