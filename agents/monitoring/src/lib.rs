// agents/monitoring/src/lib.rs
// Senti Agent Monitoring Library

pub mod monitor;
pub mod collector;
pub mod metrics;
pub mod telemetry;
pub mod tracing;
pub mod logging;
pub mod profiling;
pub mod dashboards;
pub mod alerts;
pub mod health;
pub mod heartbeat;
pub mod anomaly;
pub mod diagnostics;
pub mod reporting;
pub mod storage;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;
// Layer 10: the real shared store every other module in this crate
// operates against (mirrors agents/lifecycle's store.rs from this same
// pass).
pub mod store;

// Re-exports
pub use store::{MonitoringStore, AgentMonitoringRecord, Alert};
pub use errors::MonitoringError;
pub use events::MonitoringEvent;
pub use types::HealthStatus;
pub use monitor::MonitoringEngine;
pub use collector::MetricsCollector;
pub use telemetry::TelemetryManager;
pub use metrics::AgentMetrics;
pub use tracing::AgentTracer;
pub use logging::AgentLogger;
pub use profiling::AgentProfiler;
pub use dashboards::DashboardManager;
pub use alerts::AlertManager;
pub use health::AgentHealthMonitor;
pub use heartbeat::AgentHeartbeatObserver;
pub use anomaly::AnomalyDetector;
pub use diagnostics::AgentDiagnostics;
pub use reporting::AgentReporting;
pub use storage::MonitoringStorage;
pub use config::MonitoringConfig;
