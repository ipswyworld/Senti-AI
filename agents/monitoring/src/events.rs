// agents/monitoring/src/events.rs
// MonitoringEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MonitoringEvent {
    MonitoringStarted,
    MonitoringStopped,
    HeartbeatReceived,
    HealthChanged,
    MetricCollected,
    TraceCaptured,
    AlertTriggered,
    AlertResolved,
    DashboardUpdated,
    ReportGenerated,
    AnomalyDetected,
    DiagnosticCompleted,
}
