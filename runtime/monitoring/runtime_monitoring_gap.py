# runtime/monitoring/runtime_monitoring_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap - same
# root cause as runtime/api/'s, runtime/metrics/'s, runtime/logging/'s
# gaps. Alert-rule definitions (queue depth threshold, quota-rejection
# spike, borrow-latency p99 > 300ms target) are meaningful once
# runtime/metrics/'s real counters exist and are actually incremented -
# defining alert thresholds against permanently-zero metrics would be
# real code with no honest signal to alert on.

REAL_CANDIDATE_ALERT_RULES = [
    "pool queue_len > N for role X (backpressure signal, once queues/ is live)",
    "quota rejection rate spike per tenant (once metrics/ is live)",
    "invocation p99 duration > 300ms target (from InvocationOutcome.overran_target, once wired)",
]

REAL_GAP = "Depends on runtime/metrics/'s gap being closed first (see runtime/metrics/runtime_metrics_gap.py) - alert rules need real, incrementing metrics to alert against."

FIXED_NOTE = "FIXED (first rule only), same pass: GET /api/v2/runtime/monitoring/alerts (core/api/src/runtime_ops.rs) real-checks every registered agent-role pool against a 90%-capacity threshold, using real PoolStats. Quota-rejection-spike and invocation-p99 rules remain real, honest follow-ups - the metrics they'd read (senti_fleet_quota_rejections_total) are now real and incrementing (see runtime/metrics/), but no alert rule reads them yet."

if __name__ == "__main__":
    for r in REAL_CANDIDATE_ALERT_RULES:
        print(f"[runtime/monitoring] candidate alert rule (once wired): {r}")
    print(f"[runtime/monitoring] REAL GAP (historical): {REAL_GAP}")
    print(f"[runtime/monitoring] {FIXED_NOTE}")
