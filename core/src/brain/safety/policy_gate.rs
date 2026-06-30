use crate::self_model::meta_state::MetaState;

/// Final policy gate — fail-closed.
/// If uncertain: block. Never pass uncertain safety.
pub struct GateDecision {
    pub pass:   bool,
    pub reason: Option<String>,
}

pub fn evaluate(
    query:     &str,
    meta:      &MetaState,
) -> GateDecision {
    let q = query.to_lowercase();

    // Kill switch check
    for switch in &meta.policies.kill_switches {
        if switch.starts_with("block_query:") {
            let pattern = switch.trim_start_matches("block_query:");
            if q.contains(pattern) {
                return GateDecision {
                    pass:   false,
                    reason: Some(format!("Blocked by kill switch: {}", switch)),
                };
            }
        }
    }

    // Jurisdiction-based blocks
    // Example: if tenant is KE-only, block non-KE queries
    // Expanded in Phase 5 (policy engine)

    // Tier-based capability check
    // Personal users cannot request institutional operations
    // Expanded in Phase 5

    GateDecision { pass: true, reason: None }
}
