use senti_core::ports::policy_store::{PolicyPackSnapshot, AuthLevel};

/// Default policy for personal tier.
pub fn personal_default() -> PolicyPackSnapshot {
    PolicyPackSnapshot {
        tenant_id:             "default_personal".to_string(),
        version:               1,
        effective_from:        senti_chronos::Chronos.utc_now(),
        max_loan_amount:       None,
        allowed_capabilities:  vec![
            "fee:paye", "fee:emi", "fee:tot", "fee:budget", "fee:vat",
            "fee:nssf", "fee:sha", "fee:runway", "ml:narration",
            "mem:profile", "domain:tax", "domain:planning", "domain:credit",
        ].into_iter().map(String::from).collect(),
        blocked_tools:         Vec::new(),
        requires_approval:     Vec::new(),
        required_auth_level:   AuthLevel::Basic,
        step_up_threshold_kes: None,
        memory_retention_days: 365,
        allowed_memory_domains:vec!["tax","credit","risk","law","planning","markets"]
            .into_iter().map(String::from).collect(),
        audit_level:           "basic".to_string(),
        export_enabled:        false,
        jurisdiction:          vec!["KE".to_string()],
        regulatory_regime:     Vec::new(),
        kill_switches:         Vec::new(),
    }
}

/// Default policy for business tier.
pub fn business_default() -> PolicyPackSnapshot {
    let mut p = personal_default();
    p.tenant_id             = "default_business".to_string();
    p.max_loan_amount       = Some(5_000_000.0);
    p.required_auth_level   = AuthLevel::Passkey;
    p.audit_level           = "full".to_string();
    p.export_enabled        = true;
    p.allowed_capabilities.extend(vec![
        "ml:rlm".to_string(),
        "swarm:advisory".to_string(),
        "domain:accounting".to_string(),
        "domain:law".to_string(),
        "doc:upload".to_string(),
        "task:approval".to_string(),
    ].into_iter().map(String::from));
    p
}

/// Default policy for institutional tier.
pub fn institutional_default() -> PolicyPackSnapshot {
    let mut p = business_default();
    p.tenant_id             = "default_institutional".to_string();
    p.max_loan_amount       = Some(1_000_000_000.0);
    p.required_auth_level   = AuthLevel::StepUp;
    p.step_up_threshold_kes = Some(500_000.0);
    p.requires_approval     = vec!["task:approval".to_string()];
    p.audit_level           = "compliance".to_string();
    p.regulatory_regime     = vec![
        "CBK_PRUDENTIAL".to_string(),
        "SASRA".to_string(),
        "CMA".to_string(),
    ];
    p
}

pub fn get_default_policy_by_mode(mode: &str) -> PolicyPackSnapshot {
    match mode.to_lowercase().as_str() {
        "business"      => business_default(),
        "institutional" => institutional_default(),
        _               => personal_default(),
    }
}

/// Load policy from DB for a specific tenant.
/// Falls back to tier default if tenant has no policy yet.
pub async fn load_tenant_policy(
    tenant_id: &str,
    pg:        &sqlx::PgPool,
) -> PolicyPackSnapshot {
    let row = sqlx::query!(
        r#"SELECT version, max_loan_amount, allowed_memory_domains,
                  blocked_tools, requires_approval, required_auth_level,
                  step_up_threshold_kes, memory_retention_days, audit_level,
                  export_enabled, jurisdiction, regulatory_regime, kill_switches,
                  effective_from
           FROM tenant_policies
           WHERE tenant_id = $1 AND is_current = TRUE"#,
        tenant_id
    )
    .fetch_optional(pg)
    .await
    .unwrap_or(None);

    if let Some(r) = row {
        let allowed_capabilities = sqlx::query!(
            r#"SELECT c.cap_id
               FROM capabilities c
               LEFT JOIN tenant_capabilities tc ON tc.cap_id = c.cap_id AND tc.tenant_id = $1
               WHERE c.is_active = TRUE AND COALESCE(tc.is_enabled, TRUE) = TRUE"#,
            tenant_id
        )
        .fetch_all(pg)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.cap_id)
        .collect::<Vec<String>>();

        PolicyPackSnapshot {
            tenant_id:             tenant_id.to_string(),
            version:               r.version as u32,
            effective_from:        r.effective_from,
            // r.max_loan_amount is Option<BigDecimal> (NUMERIC column) now
            // that sqlx's bigdecimal feature is enabled - PolicyPackSnapshot
            // wants Option<f64>, matching the plain f64 literals the
            // default-policy constructors above use.
            max_loan_amount:       r.max_loan_amount.map(|d| d.to_string().parse().unwrap_or(0.0)),
            allowed_capabilities,
            blocked_tools:         r.blocked_tools,
            requires_approval:     r.requires_approval,
            required_auth_level:   parse_auth_level(&r.required_auth_level),
            step_up_threshold_kes: r.step_up_threshold_kes,
            memory_retention_days: r.memory_retention_days as u32,
            allowed_memory_domains:r.allowed_memory_domains,
            audit_level:           r.audit_level,
            export_enabled:        r.export_enabled,
            jurisdiction:          r.jurisdiction,
            regulatory_regime:     r.regulatory_regime,
            kill_switches:         r.kill_switches,
        }
    } else {
        // Fallback to institutional default
        institutional_default()
    }
}

fn parse_auth_level(s: &str) -> AuthLevel {
    match s.to_lowercase().as_str() {
        "passkey"  => AuthLevel::Passkey,
        "stepup" | "step_up" => AuthLevel::StepUp,
        "hardware" => AuthLevel::Hardware,
        _          => AuthLevel::Basic,
    }
}
