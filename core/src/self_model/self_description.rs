/// Compact, sanitized, prompt-safe description of current state.
/// Injected into LLM context. Never contains raw IDs or system internals.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SelfDescription {
    pub mode:               String,
    pub tenant_name:        Option<String>,
    pub product_name:       String,
    pub enabled_domains:    Vec<String>,
    pub key_limits:         String,
    pub compliance_context: String,
    pub refusal_boundaries: Vec<String>,
    pub fee_rate_context:   String,
}

impl SelfDescription {
    /// Format for LLM system prompt injection
    /// Compact. No IDs. No internal state. No novel.
    pub fn to_prompt_context(&self) -> String {
        let domains = self.enabled_domains.join(", ");
        format!(
            "You are {} in {} mode{}.\n\
             Enabled domains: {}.\n\
             {}\n\
             {}\n\
             Refusals: {}",
            self.product_name,
            self.mode,
            self.tenant_name.as_ref()
                .map(|t| format!(", serving {}", t))
                .unwrap_or_default(),
            domains,
            self.compliance_context,
            self.key_limits,
            self.refusal_boundaries.join("; "),
        )
    }
}

/// Safety-focused policy description for interceptor context
#[derive(Debug, Clone)]
pub struct PolicyDescription {
    pub must_refuse:     Vec<String>,
    pub must_escalate:   Vec<String>,
    pub compliance_mode: String,
}
