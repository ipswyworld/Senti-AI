// agents/monitoring/src/monitor.rs
// MonitoringEngine structure definition

use crate::collector::MetricsCollector;
use crate::telemetry::TelemetryManager;
use crate::alerts::AlertManager;
use crate::dashboards::DashboardManager;

pub struct MonitoringEngine {
    pub collector:  MetricsCollector,
    pub telemetry:   TelemetryManager,
    pub alerts:     AlertManager,
    pub dashboards: DashboardManager,
}

impl MonitoringEngine {
    pub fn new() -> Self {
        Self {
            collector:  MetricsCollector,
            telemetry:   TelemetryManager,
            alerts:     AlertManager,
            dashboards: DashboardManager,
        }
    }
}
