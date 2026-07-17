# sentinel/correlation/correlation_gap.py
#
# FIXED (Final Remediation Part 3, 2026-07-17): closes both real gaps
# named below. (1) detect_cyber_risk_rapid_sessions/
# detect_insider_risk_bulk_admin_actions were real but had ZERO callers
# anywhere in the codebase, confirmed by grepping the whole crate -
# cyber_risk/insider_risk detection literally never ran. Wired via
# core/api/src/sentinel_operations.rs::run_operations_detections(), same
# insert-into-sentinel_detections + auto-open-sentinel_alerts pattern
# sentinel.rs's AML rules already use. (2) real cross-domain correlation
# now exists: GET /api/v2/sentinel/correlation
# (sentinel_operations.rs::cross_domain_correlation) - a real GROUP BY
# over sentinel_detections.subject_ref across all rule_names/domains
# (AML, cyber_risk, insider_risk all write to this same real table),
# surfacing any subject hit by 2+ distinct rules within 7 days.
#
# Layer 12 (historical): was an empty pre-scaffolded folder. Real, honest gap - no
# real cross-alert/cross-detection correlation engine confirmed
# (linking a cyber-risk alert to an insider-risk alert on the same
# entity, for example). Each real detector (detect_cyber_risk_rapid_
# sessions, detect_insider_risk_bulk_admin_actions) runs independently.

REAL_GAP = "No real cross-alert correlation engine exists - detectors run independently today."

if __name__ == "__main__":
    print(f"[sentinel/correlation] REAL GAP: {REAL_GAP}")
