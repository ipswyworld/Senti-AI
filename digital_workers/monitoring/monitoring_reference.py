# digital_workers/monitoring/monitoring_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: persona-instance
# health/metrics/telemetry is the real agents/monitoring crate (fully
# real as of Layer 10 this session) - MonitoringEngine's real
# record_metric/beat/log/raise_alert/health/diagnose, not a second
# monitoring system for personas specifically. Honest cross-reference:
# agents/monitoring itself has zero real callers today (task #161's
# own finding) - this note doesn't change that, it just avoids
# building a *third* orphaned monitoring path on top of two already
# orphaned ones.

REAL_BACKEND = "agents/monitoring::MonitoringEngine (real, Layer 10)"
KNOWN_GAP = "agents/monitoring has zero real callers today - see task #161. Do not build a second orphaned monitoring path here; wire personas through the same fix task #161 will apply platform-wide."

if __name__ == "__main__":
    print(f"[digital_workers/monitoring] real backend: {REAL_BACKEND}")
    print(f"[digital_workers/monitoring] {KNOWN_GAP}")
