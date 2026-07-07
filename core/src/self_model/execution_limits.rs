/// Properly defined as separate struct (not inline)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExecutionLimits {
    pub latency_budget_ms: u64,
    pub cost_budget_units: u64,
    pub token_budget:      u32,
    pub max_tool_calls:    u32,
    pub max_agent_depth:   u32,
    pub retry_budget:      u8,
}

impl ExecutionLimits {
    pub fn personal_default() -> Self {
        Self {
            latency_budget_ms: 30_000,
            cost_budget_units: 1_000,
            token_budget:      2_048,
            max_tool_calls:    5,
            max_agent_depth:   2,
            retry_budget:      2,
        }
    }

    pub fn business_default() -> Self {
        Self {
            latency_budget_ms: 60_000,
            cost_budget_units: 5_000,
            token_budget:      4_096,
            max_tool_calls:    10,
            max_agent_depth:   3,
            retry_budget:      3,
        }
    }

    pub fn institutional_default() -> Self {
        Self {
            latency_budget_ms: 120_000,
            cost_budget_units: 20_000,
            token_budget:      8_192,
            max_tool_calls:    20,
            max_agent_depth:   5,
            retry_budget:      3,
        }
    }
}
