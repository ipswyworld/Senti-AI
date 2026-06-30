use crate::fee::types::FeeResult;
use crate::swarm::task_plan::TaskPlan;
use super::{
    confidence_state::ConfidenceState,
    provenance_trace::ProvenanceTrace,
    execution_limits::ExecutionLimits,
};

/// MUTABLE during request execution.
/// Separate from MetaState (which is immutable).
#[derive(Debug)]
pub struct ExecutionState {
    pub budget_remaining: BudgetRemaining,
    pub task_plan:        Option<TaskPlan>,
    pub fee_result:       Option<FeeResult>,
    pub ml_results:       Vec<ValidatedMlResult>,
    pub overrides:        Vec<TruthOverrideRecord>,
    pub confidence:       ConfidenceState,
    pub provenance:       ProvenanceTrace,
    pub memory_reads:     Vec<MemoryReadRecord>,
    pub capability_calls: Vec<CapabilityCallRecord>,
}

#[derive(Debug, Clone)]
pub struct BudgetRemaining {
    pub latency_ms:    u64,
    pub cost_units:    u64,
    pub tokens:        u32,
    pub tool_calls:    u32,
    pub agent_depth:   u32,
    pub retries:       u8,
}

impl BudgetRemaining {
    pub fn from_limits(limits: &ExecutionLimits) -> Self {
        Self {
            latency_ms:  limits.latency_budget_ms,
            cost_units:  limits.cost_budget_units,
            tokens:      limits.token_budget,
            tool_calls:  limits.max_tool_calls,
            agent_depth: limits.max_agent_depth,
            retries:     limits.retry_budget,
        }
    }

    pub fn is_exhausted(&self) -> bool {
        self.tool_calls == 0 || self.tokens == 0
    }

    pub fn consume_tool_call(&mut self) -> bool {
        if self.tool_calls == 0 { return false; }
        self.tool_calls -= 1;
        true
    }

    pub fn consume_tokens(&mut self, count: u32) -> bool {
        if self.tokens < count { return false; }
        self.tokens -= count;
        true
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedMlResult {
    pub worker:    String,
    pub output:    serde_json::Value,
    pub validated: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TruthOverrideRecord {
    pub source_a:    String,
    pub source_b:    String,
    pub overridden:  String,
    pub final_value: String,
    pub rule_id:     String,
    pub timestamp:   chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct MemoryReadRecord {
    pub tier:        String,
    pub domain:      Option<String>,
    pub hits:        usize,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
pub struct CapabilityCallRecord {
    pub cap_id:      String,
    pub version:     String,
    pub duration_ms: u64,
    pub success:     bool,
}

impl ExecutionState {
    pub fn new(
        request_id: uuid::Uuid,
        limits:     &ExecutionLimits,
    ) -> Self {
        Self {
            budget_remaining: BudgetRemaining::from_limits(limits),
            task_plan:        None,
            fee_result:       None,
            ml_results:       Vec::new(),
            overrides:        Vec::new(),
            confidence:       ConfidenceState::empty(),
            provenance:       ProvenanceTrace::new(request_id),
            memory_reads:     Vec::new(),
            capability_calls: Vec::new(),
        }
    }
}
