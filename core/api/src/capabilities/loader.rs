use senti_core::ports::capability_registry::{
    CapabilityDef, CapabilityType, SideEffects, AuditLevel,
};

pub async fn load_from_db(pg: &sqlx::PgPool) -> Vec<CapabilityDef> {
    let rows = sqlx::query!(
        r#"SELECT cap_id, name, version, capability_type, side_effects,
                  requires_approval, audit_level, latency_budget_ms, max_tool_calls
           FROM capabilities WHERE is_active = TRUE"#,
    )
    .fetch_all(pg)
    .await
    .unwrap_or_default();

    rows.into_iter().map(|r| CapabilityDef {
        id:                r.cap_id,
        name:              r.name,
        version:           r.version,
        capability_type:   parse_cap_type(&r.capability_type),
        input_schema:      serde_json::json!({}),
        output_schema:     serde_json::json!({}),
        side_effects:      parse_side_effects(&r.side_effects),
        requires_approval: r.requires_approval,
        audit_level:       parse_audit_level(&r.audit_level),
        latency_budget_ms: r.latency_budget_ms as u64,
        max_tool_calls:    r.max_tool_calls as u32,
        max_agent_depth:   3,
        idempotent:        true,
        rollback_capable:  false,
        effective_from:    senti_chronos::Chronos.utc_now(),
        effective_to:      None,
    }).collect()
}

fn parse_cap_type(s: &str) -> CapabilityType {
    match s {
        "agent"    => CapabilityType::Agent,
        "swarm"    => CapabilityType::Swarm,
        "workflow" => CapabilityType::Workflow,
        _          => CapabilityType::Tool,
    }
}

fn parse_side_effects(s: &str) -> SideEffects {
    match s {
        "write"    => SideEffects::Write,
        "external" => SideEffects::External,
        _          => SideEffects::ReadOnly,
    }
}

fn parse_audit_level(s: &str) -> AuditLevel {
    match s {
        "full"       => AuditLevel::Full,
        "compliance" => AuditLevel::Compliance,
        "none"       => AuditLevel::None,
        _            => AuditLevel::Basic,
    }
}
