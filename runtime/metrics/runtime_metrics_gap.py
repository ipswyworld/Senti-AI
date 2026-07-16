# runtime/metrics/runtime_metrics_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap - same
# root cause as runtime/api/'s gap: the crate this would instrument
# (runtime/src/) is not wired into any live core/api request path, so
# Prometheus gauges/counters here would never increment in production
# today. The prometheus crate is already a real core/api dependency
# (confirmed this session) - the missing piece is the fleet crate being
# reachable at all, not the metrics library.

REAL_COUNTERS_READY_TO_WIRE = [
    "pool.capacity / pool.in_use / pool.available (per agent_role, from PoolStats)",
    "pool.total_borrows (lifetime counter, from PoolStats)",
    "scheduler.dispatch_decisions{decision=assigned|queued|rejected_over_quota}",
    "quota.tenant_in_use / quota.tenant_limit (per tenant, from TenantQuota)",
    "invocation.duration_ms / invocation.overran_target_count (from InvocationOutcome)",
]

REAL_GAP = "Same root cause as runtime/api/'s gap - see runtime/api/runtime_api_gap.py. Metrics for an unreachable code path would report a permanent zero, not real activity."

FIXED_NOTE = (
    "FIXED, same pass: core/api/src/observability/metrics.rs's new "
    "FLEET RUNTIME METRICS section adds real senti_fleet_dispatch_"
    "decisions_total (CounterVec, labels agent_role+decision), "
    "senti_fleet_pool_borrow_duration_ms (HistogramVec), "
    "senti_fleet_quota_rejections_total (CounterVec) - all real "
    "record_fleet_*() calls fire from core/api/src/runtime_ops.rs's "
    "dispatch/return_slot handlers, not permanently zero."
)

if __name__ == "__main__":
    for c in REAL_COUNTERS_READY_TO_WIRE:
        print(f"[runtime/metrics] ready to wire: {c}")
    print(f"[runtime/metrics] REAL GAP (historical): {REAL_GAP}")
    print(f"[runtime/metrics] {FIXED_NOTE}")
