// agents/base/src/execution.rs
//
// Layer 10: real agent execution. `BaseAgent::execute(&mut self)`
// (base_agent.rs) took zero parameters and every one of the 8 templates
// in `templates/*.rs` returned a bare `Ok(())` — confirmed by reading
// every one of them directly before this change. That signature is
// fundamentally unable to do real work: there was no way to pass in
// "here is the task," no way to call an LLM, no way to invoke a tool.
// This file is the fix — real input/output types and two real port
// traits (`LlmPort`/`ToolPort`) that this crate depends on but does NOT
// implement itself, matching the exact "ports and adapters" pattern
// `senti_core::ports::inference_client::InferenceClient` already
// established: `agents/base` stays free of reqwest/sqlx/any network
// stack by design (see its own Cargo.toml — this was deliberate, not an
// oversight), and the REAL implementations of these two ports live in
// core/api (core/api/src/agent_bridge.rs), wrapping the platform's
// already-real InferenceClient::complete() and ToolExecutor::execute().
//
// Concurrency: both ports are `Send + Sync`, meant to be held behind an
// `Arc` and shared read-only across concurrently-executing agent
// instances — the underlying HTTP client (reqwest, pooled) and tool
// executor are already safe for concurrent use elsewhere in this
// codebase, and nothing in this file introduces any shared *mutable*
// state; each `hydrate()` call still produces its own independent
// `Box<dyn BaseAgent>` (agents/registry/src/hydrator.rs, unchanged in
// that respect), so N concurrent invocations of the same or different
// agents never contend on anything beyond what the injected ports
// themselves already handle safely.

use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;
use crate::errors::AgentError;

/// One real unit of work handed to an agent. `tenant_id` flows through
/// so the override layer (agents/registry/src/override_def.rs) and any
/// tool call the agent makes stay tenant-scoped.
///
/// `governance` (W2/W5/W6/W22) carries the step/token limits, the tool-approval gate and the audit sink for
/// this run. It rides on the task so every one of the agent templates picks it up through `run_agent_turn`
/// with no per-template change. `None` means the permissive defaults (see `Governance::permissive`): bounded
/// steps, no gate, no audit; production callers always set it.
#[derive(Debug, Clone)]
pub struct AgentTask {
    pub input:     String,
    pub tenant_id: Option<String>,
    pub mission_id: Option<String>,
    /// Who is calling (the authenticated user), recorded on every audit event.
    pub actor:     Option<String>,
    pub governance: Option<Arc<Governance>>,
}

impl AgentTask {
    pub fn new(input: impl Into<String>) -> Self {
        Self { input: input.into(), tenant_id: None, mission_id: None, actor: None, governance: None }
    }
}

#[derive(Debug, Clone)]
pub struct ToolInvocationRecord {
    pub tool_key: String,
    pub success:  bool,
}

/// Why a run stopped. `Completed` is the only fully normal ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The model answered without asking for another tool.
    Completed,
    /// The model still wanted a tool after `max_steps` tool calls.
    StepLimit,
    /// The next model call would have exceeded the token budget; it was NOT made.
    BudgetExceeded,
    /// A tool needs a human approval first; nothing was executed for it.
    ApprovalRequired,
    /// The model asked for a tool this agent is not bound to.
    UnboundTool,
    /// The audit record for a tool call could not be written, so the tool was not run (fail closed).
    AuditFailed,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            StopReason::Completed => "completed",
            StopReason::StepLimit => "step_limit",
            StopReason::BudgetExceeded => "budget_exceeded",
            StopReason::ApprovalRequired => "approval_required",
            StopReason::UnboundTool => "unbound_tool",
            StopReason::AuditFailed => "audit_failed",
        }
    }
}

/// A tool call held back because it needs approval; the caller creates the approval request from this.
#[derive(Debug, Clone)]
pub struct PendingApproval {
    pub tool_key: String,
    pub params:   Value,
    pub reason:   String,
}

#[derive(Debug, Clone)]
pub struct AgentOutput {
    pub response:         String,
    pub tools_invoked:    Vec<ToolInvocationRecord>,
    /// True if the agent asked for a tool but none of its bound tools
    /// matched: a real, honest signal rather than silently ignoring it.
    pub unresolved_tool_request: Option<String>,
    pub stop_reason:      StopReason,
    pub pending_approval: Option<PendingApproval>,
    /// Observability (W22): one id per run, tying together the audit rows and the metrics.
    pub run_id:           String,
    pub llm_calls:        u32,
    /// Tool calls that were executed or denied (each consumes a step).
    pub steps:            u32,
    /// Estimated (chars / 4) tokens sent to and received from the model; what the budget is charged.
    pub est_tokens:       u64,
    pub duration_ms:      u64,
}

// ---- Governance: limits, approval gate, audit sink ------------------------------------------

pub const DEFAULT_MAX_STEPS: u32 = 5;
pub const DEFAULT_MAX_TOKENS: u64 = 20_000;

#[derive(Debug, Clone, Copy)]
pub struct RunLimits {
    /// Maximum tool calls per run (each is followed by another model call).
    pub max_steps:  u32,
    /// Estimated-token budget for the whole run, checked BEFORE every model call.
    pub max_tokens: u64,
}

impl Default for RunLimits {
    fn default() -> Self { Self { max_steps: DEFAULT_MAX_STEPS, max_tokens: DEFAULT_MAX_TOKENS } }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    /// Do not run it; a human must approve first (W5).
    RequiresApproval(String),
    /// Never run it; the model is told it was refused.
    Deny(String),
}

/// Decides, per tool call, whether it may run. Implemented in core/api from the agent's permissions.
#[async_trait]
pub trait ToolGate: Send + Sync {
    async fn decide(&self, tool_key: &str, params: &Value, task: &AgentTask) -> GateDecision;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditKind {
    RunStarted,
    LlmCall,
    ToolAllowed,
    ToolDenied,
    ToolApprovalRequired,
    ToolResult,
    RunFinished,
}

impl AuditKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AuditKind::RunStarted => "run_started",
            AuditKind::LlmCall => "llm_call",
            AuditKind::ToolAllowed => "tool_allowed",
            AuditKind::ToolDenied => "tool_denied",
            AuditKind::ToolApprovalRequired => "tool_approval_required",
            AuditKind::ToolResult => "tool_result",
            AuditKind::RunFinished => "run_finished",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub run_id:     String,
    pub tenant_id:  Option<String>,
    pub mission_id: Option<String>,
    pub actor:      Option<String>,
    pub kind:       AuditKind,
    pub detail:     Value,
}

/// Durable record of what an agent did (W6). Implemented in core/api against Postgres.
#[async_trait]
pub trait AuditSink: Send + Sync {
    async fn record(&self, event: AuditEvent) -> Result<(), AgentError>;
}

pub struct AllowAllGate;

#[async_trait]
impl ToolGate for AllowAllGate {
    async fn decide(&self, _tool_key: &str, _params: &Value, _task: &AgentTask) -> GateDecision { GateDecision::Allow }
}

pub struct NullAudit;

#[async_trait]
impl AuditSink for NullAudit {
    async fn record(&self, _event: AuditEvent) -> Result<(), AgentError> { Ok(()) }
}

pub struct Governance {
    pub limits: RunLimits,
    pub gate:   Arc<dyn ToolGate>,
    pub audit:  Arc<dyn AuditSink>,
}

impl Governance {
    /// Bounded steps and tokens, nothing gated, nothing recorded. For tests and unattended defaults only.
    pub fn permissive() -> Self {
        Self { limits: RunLimits::default(), gate: Arc::new(AllowAllGate), audit: Arc::new(NullAudit) }
    }
}

impl std::fmt::Debug for Governance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Governance").field("limits", &self.limits).finish_non_exhaustive()
    }
}

/// Real completion port — the ONLY thing this crate needs from "an
/// LLM," kept minimal (system prompt + user message in, text out) so
/// any real backend (core/api's HttpInferenceClient, a future
/// alternative provider) can implement it without this crate knowing
/// anything about HTTP, retries, or circuit breakers.
#[async_trait]
pub trait LlmPort: Send + Sync {
    async fn complete(&self, system_prompt: &str, user_message: &str) -> Result<String, AgentError>;
}

/// Real tool-invocation port — `tool_key` matches the same string
/// space `agents/registry::ToolBinding::tool_key` and
/// `core::tools::registry::TOOL_REGISTRY` already use, so a real
/// adapter in core/api can implement this as a thin wrapper over
/// `core::tools::executor::ToolExecutor::execute` with zero key
/// translation needed.
#[async_trait]
pub trait ToolPort: Send + Sync {
    async fn call(&self, tool_key: &str, params: Value) -> Result<Value, AgentError>;
}

/// A no-op implementation of LlmPort for tests and initialization.
#[derive(Debug, Clone, Copy)]
pub struct NoopLlm;

#[async_trait]
impl LlmPort for NoopLlm {
    async fn complete(&self, _system_prompt: &str, _user_message: &str) -> Result<String, AgentError> {
        Ok("noop response".to_string())
    }
}

/// A no-op implementation of ToolPort for tests and initialization.
#[derive(Debug, Clone, Copy)]
pub struct NoopTools;

#[async_trait]
impl ToolPort for NoopTools {
    async fn call(&self, _tool_key: &str, _params: Value) -> Result<Value, AgentError> {
        Ok(Value::Null)
    }
}

/// Structured tool-call convention: the (synthesized or hand-authored) system prompt tells the model to emit
/// this marker line when it wants to invoke one of its bound tools; the JSON payload follows on the same line.
const TOOL_CALL_PREFIX: &str = "TOOL_CALL:";

fn parse_tool_call(response: &str) -> Option<(String, Value)> {
    let line = response.lines().find(|l| l.trim_start().starts_with(TOOL_CALL_PREFIX))?;
    let rest = line.trim_start().trim_start_matches(TOOL_CALL_PREFIX).trim();
    let mut parts = rest.splitn(2, char::is_whitespace);
    let tool_key = parts.next()?.trim().to_string();
    let params_str = parts.next().unwrap_or("{}").trim();
    let params: Value = serde_json::from_str(params_str).unwrap_or(Value::Null);
    Some((tool_key, params))
}

/// The response with any TOOL_CALL marker lines removed, for when a run stops while the model still wanted a tool.
fn strip_tool_calls(response: &str) -> String {
    response
        .lines()
        .filter(|l| !l.trim_start().starts_with(TOOL_CALL_PREFIX))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Rough token estimate (chars / 4, rounded up). Not a tokenizer; it is monotonic in text size, which is what a
/// budget needs, and it is the same estimate on every call so the accounting is consistent.
pub fn estimate_tokens(text: &str) -> u64 {
    (text.chars().count() as u64).div_ceil(4)
}

/// Shared execution core every template calls. A bounded ReAct loop (W2): ask the model; if it requests a bound
/// tool, gate it (W5), audit it (W6), run it, append the result to the transcript and ask again, up to
/// `max_steps` tool calls and `max_tokens` estimated tokens (W22). The budget is checked BEFORE each model call,
/// so an over-budget run never makes one.
pub async fn run_agent_turn(
    system_prompt: &str,
    task:          &AgentTask,
    bound_tools:   &[String],
    llm:           &dyn LlmPort,
    tools:         &dyn ToolPort,
) -> Result<AgentOutput, AgentError> {
    let gov = task.governance.clone().unwrap_or_else(|| Arc::new(Governance::permissive()));
    let run_id = uuid::Uuid::new_v4().to_string();
    let started = Instant::now();

    let audit = |kind: AuditKind, detail: Value| {
        let sink = gov.audit.clone();
        let event = AuditEvent {
            run_id: run_id.clone(), tenant_id: task.tenant_id.clone(), mission_id: task.mission_id.clone(),
            actor: task.actor.clone(), kind, detail,
        };
        async move { sink.record(event).await }
    };
    // Best-effort audit for events that do not gate an action: a failure is logged, not fatal.
    macro_rules! audit_soft {
        ($kind:expr, $detail:expr) => {
            if audit($kind, $detail).await.is_err() {
                tracing::warn!(run_id = %run_id, kind = $kind.as_str(), "agent audit record could not be written");
            }
        };
    }

    let mut transcript = task.input.clone();
    let mut tools_invoked: Vec<ToolInvocationRecord> = Vec::new();
    let (mut llm_calls, mut steps, mut est_tokens) = (0u32, 0u32, 0u64);
    let mut last_response = String::new();

    audit_soft!(AuditKind::RunStarted, json!({
        "agent_tools": bound_tools, "max_steps": gov.limits.max_steps, "max_tokens": gov.limits.max_tokens
    }));

    macro_rules! finish {
        ($response:expr, $reason:expr, $unresolved:expr, $pending:expr) => {{
            let out = AgentOutput {
                response: $response, tools_invoked, unresolved_tool_request: $unresolved,
                stop_reason: $reason, pending_approval: $pending, run_id: run_id.clone(),
                llm_calls, steps, est_tokens, duration_ms: started.elapsed().as_millis() as u64,
            };
            audit_soft!(AuditKind::RunFinished, json!({
                "stop_reason": out.stop_reason.as_str(), "steps": out.steps, "llm_calls": out.llm_calls,
                "est_tokens": out.est_tokens, "duration_ms": out.duration_ms,
                "tools": out.tools_invoked.iter().map(|t| json!({"tool": t.tool_key, "success": t.success})).collect::<Vec<_>>(),
            }));
            return Ok(out);
        }};
    }

    loop {
        // Budget check BEFORE the call: the whole transcript is re-sent every step, so that is what it costs.
        let call_cost = estimate_tokens(system_prompt) + estimate_tokens(&transcript);
        if est_tokens + call_cost > gov.limits.max_tokens {
            let msg = if last_response.is_empty() {
                "This request could not be processed: the token budget for this run is exhausted.".to_string()
            } else {
                strip_tool_calls(&last_response)
            };
            finish!(msg, StopReason::BudgetExceeded, None, None);
        }

        let response = llm.complete(system_prompt, &transcript).await.map_err(|_| AgentError::Runtime)?;
        llm_calls += 1;
        est_tokens += call_cost + estimate_tokens(&response);
        audit_soft!(AuditKind::LlmCall, json!({ "call": llm_calls, "est_tokens": est_tokens }));
        last_response = response.clone();

        let Some((tool_key, params)) = parse_tool_call(&response) else {
            finish!(response, StopReason::Completed, None, None);
        };

        if steps >= gov.limits.max_steps {
            finish!(strip_tool_calls(&response), StopReason::StepLimit, None, None);
        }

        if !bound_tools.iter().any(|t| t == &tool_key) {
            // The model asked for a tool this agent is not bound to: flag it, never invoke it.
            finish!(response, StopReason::UnboundTool, Some(tool_key), None);
        }

        match gov.gate.decide(&tool_key, &params, task).await {
            GateDecision::Allow => {}
            GateDecision::RequiresApproval(reason) => {
                audit_soft!(AuditKind::ToolApprovalRequired, json!({ "tool": tool_key, "reason": reason }));
                finish!(
                    strip_tool_calls(&response), StopReason::ApprovalRequired, None,
                    Some(PendingApproval { tool_key, params, reason })
                );
            }
            GateDecision::Deny(reason) => {
                audit_soft!(AuditKind::ToolDenied, json!({ "tool": tool_key, "reason": reason }));
                steps += 1;
                transcript.push_str(&format!(
                    "\n\n[TOOL {} WAS REFUSED: {}. Do not retry it; answer without it.]", tool_key, reason
                ));
                continue;
            }
        }

        // Fail closed: the record that this tool was about to run must exist BEFORE it runs.
        if audit(AuditKind::ToolAllowed, json!({ "tool": tool_key, "params": params })).await.is_err() {
            tracing::error!(run_id = %run_id, tool = %tool_key, "audit write failed; tool not executed");
            finish!(
                "The action was not performed because it could not be recorded in the audit log.".to_string(),
                StopReason::AuditFailed, None, None
            );
        }

        let tool_result = tools.call(&tool_key, params).await;
        steps += 1;
        let (success, result_text) = match &tool_result {
            Ok(v)  => (true, v.to_string()),
            Err(_) => (false, "tool call failed".to_string()),
        };
        audit_soft!(AuditKind::ToolResult, json!({ "tool": tool_key, "success": success }));
        tools_invoked.push(ToolInvocationRecord { tool_key: tool_key.clone(), success });

        transcript.push_str(&format!("\n\n[TOOL RESULT for {}]\n{}\n[END TOOL RESULT]", tool_key, result_text));
        if steps >= gov.limits.max_steps {
            transcript.push_str("\n\n[You have used every tool call you are allowed. Respond to the user now, without calling a tool.]");
        }
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    struct FakeLlm { replies: std::sync::Mutex<Vec<String>> }
    #[async_trait]
    impl LlmPort for FakeLlm {
        async fn complete(&self, _system_prompt: &str, _user_message: &str) -> Result<String, AgentError> {
            let mut r = self.replies.lock().unwrap();
            Ok(if r.is_empty() { "done".to_string() } else { r.remove(0) })
        }
    }

    struct FakeTools;
    #[async_trait]
    impl ToolPort for FakeTools {
        async fn call(&self, _tool_key: &str, _params: Value) -> Result<Value, AgentError> {
            Ok(serde_json::json!({"ok": true}))
        }
    }

    #[tokio::test]
    async fn plain_response_with_no_tool_call_passes_through() {
        let llm = FakeLlm { replies: std::sync::Mutex::new(vec!["Hello, here's your answer.".to_string()]) };
        let out = run_agent_turn("sys", &AgentTask::new("hi"), &[], &llm, &FakeTools).await.unwrap();
        assert_eq!(out.response, "Hello, here's your answer.");
        assert!(out.tools_invoked.is_empty());
    }

    #[tokio::test]
    async fn bound_tool_call_is_invoked_and_folded_into_a_second_response() {
        let llm = FakeLlm { replies: std::sync::Mutex::new(vec![
            "TOOL_CALL: fee.vat {\"amount\": 1000}".to_string(),
            "The VAT is 160.".to_string(),
        ])};
        let out = run_agent_turn("sys", &AgentTask::new("calc vat"), &["fee.vat".to_string()], &llm, &FakeTools).await.unwrap();
        assert_eq!(out.response, "The VAT is 160.");
        assert_eq!(out.tools_invoked.len(), 1);
        assert_eq!(out.tools_invoked[0].tool_key, "fee.vat");
        assert!(out.tools_invoked[0].success);
    }

    #[tokio::test]
    async fn unbound_tool_call_is_flagged_not_silently_invoked() {
        let llm = FakeLlm { replies: std::sync::Mutex::new(vec!["TOOL_CALL: some.other_tool {}".to_string()]) };
        let out = run_agent_turn("sys", &AgentTask::new("x"), &["fee.vat".to_string()], &llm, &FakeTools).await.unwrap();
        assert_eq!(out.unresolved_tool_request, Some("some.other_tool".to_string()));
        assert!(out.tools_invoked.is_empty());
    }

    #[test]
    fn parse_tool_call_handles_a_real_marker_line() {
        let (key, params) = parse_tool_call("some text\nTOOL_CALL: fee.paye {\"gross\": 50000}\nmore text").unwrap();
        assert_eq!(key, "fee.paye");
        assert_eq!(params["gross"], 50000);
    }

    #[test]
    fn parse_tool_call_returns_none_without_the_marker() {
        assert!(parse_tool_call("just a normal response, no tool needed").is_none());
    }

    // ---- W2 / W5 / W6 / W22: the governed loop -----------------------------------------------------

    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Mutex;

    /// Counts calls, so a test can assert a model call or a tool call did NOT happen.
    struct CountingLlm { replies: Mutex<Vec<String>>, calls: AtomicU32 }
    impl CountingLlm {
        fn new(replies: &[&str]) -> Self {
            Self { replies: Mutex::new(replies.iter().map(|r| r.to_string()).collect()), calls: AtomicU32::new(0) }
        }
    }
    #[async_trait]
    impl LlmPort for CountingLlm {
        async fn complete(&self, _s: &str, _u: &str) -> Result<String, AgentError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let mut r = self.replies.lock().unwrap();
            Ok(if r.is_empty() { "final answer".to_string() } else { r.remove(0) })
        }
    }

    struct CountingTools { calls: Mutex<Vec<String>> }
    impl CountingTools { fn new() -> Self { Self { calls: Mutex::new(vec![]) } } fn count(&self) -> usize { self.calls.lock().unwrap().len() } }
    #[async_trait]
    impl ToolPort for CountingTools {
        async fn call(&self, tool_key: &str, _p: Value) -> Result<Value, AgentError> {
            self.calls.lock().unwrap().push(tool_key.to_string());
            Ok(serde_json::json!({"ok": true}))
        }
    }

    struct RecordingAudit { events: Mutex<Vec<AuditKind>>, fail_on: Option<AuditKind> }
    impl RecordingAudit {
        fn new() -> Arc<Self> { Arc::new(Self { events: Mutex::new(vec![]), fail_on: None }) }
        fn failing_on(kind: AuditKind) -> Arc<Self> { Arc::new(Self { events: Mutex::new(vec![]), fail_on: Some(kind) }) }
        fn kinds(&self) -> Vec<AuditKind> { self.events.lock().unwrap().clone() }
    }
    #[async_trait]
    impl AuditSink for RecordingAudit {
        async fn record(&self, event: AuditEvent) -> Result<(), AgentError> {
            if Some(event.kind) == self.fail_on { return Err(AgentError::Runtime); }
            self.events.lock().unwrap().push(event.kind);
            Ok(())
        }
    }

    struct FixedGate(GateDecision);
    #[async_trait]
    impl ToolGate for FixedGate {
        async fn decide(&self, _k: &str, _p: &Value, _t: &AgentTask) -> GateDecision { self.0.clone() }
    }

    fn governed(limits: RunLimits, gate: GateDecision, audit: Arc<RecordingAudit>) -> AgentTask {
        let mut t = AgentTask::new("do it");
        t.governance = Some(Arc::new(Governance { limits, gate: Arc::new(FixedGate(gate)), audit }));
        t
    }
    fn tools_list() -> Vec<String> { vec!["fee.vat".to_string(), "fee.paye".to_string()] }

    #[tokio::test]
    async fn a_run_chains_several_tool_calls_before_answering() {
        let llm = CountingLlm::new(&["TOOL_CALL: fee.vat {}", "TOOL_CALL: fee.paye {}", "Both are done."]);
        let tools = CountingTools::new();
        let out = run_agent_turn("sys", &AgentTask::new("x"), &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.response, "Both are done.");
        assert_eq!(out.stop_reason, StopReason::Completed);
        assert_eq!(out.tools_invoked.len(), 2);
        assert_eq!(tools.count(), 2);
        assert_eq!(out.llm_calls, 3);
        assert_eq!(out.steps, 2);
    }

    #[tokio::test]
    async fn the_step_limit_stops_a_model_that_never_stops_calling_tools() {
        let llm = CountingLlm::new(&["TOOL_CALL: fee.vat {}"; 50]);
        let tools = CountingTools::new();
        let mut task = AgentTask::new("x");
        task.governance = Some(Arc::new(Governance {
            limits: RunLimits { max_steps: 3, max_tokens: 1_000_000 },
            gate: Arc::new(AllowAllGate), audit: Arc::new(NullAudit),
        }));
        let out = run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.stop_reason, StopReason::StepLimit);
        assert_eq!(tools.count(), 3, "exactly max_steps tools ran, then it was cut off");
        assert!(!out.response.contains("TOOL_CALL"), "the raw marker must not leak to the user");
    }

    #[tokio::test]
    async fn an_over_budget_run_makes_no_model_call_at_all() {
        let llm = CountingLlm::new(&["should never be asked"]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::new();
        let task = governed(RunLimits { max_steps: 5, max_tokens: 1 }, GateDecision::Allow, audit.clone());
        let out = run_agent_turn("a fairly long system prompt", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.stop_reason, StopReason::BudgetExceeded);
        assert_eq!(llm.calls.load(Ordering::SeqCst), 0, "rejected BEFORE any LLM call");
        assert_eq!(out.llm_calls, 0);
        assert_eq!(tools.count(), 0);
    }

    #[tokio::test]
    async fn the_budget_is_charged_across_steps_and_stops_a_long_run() {
        let long = "x".repeat(400); // ~100 tokens per reply
        let call = format!("TOOL_CALL: fee.vat {{}}\n{}", long);
        let llm = CountingLlm::new(&[call.as_str(); 20]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::new();
        let task = governed(RunLimits { max_steps: 20, max_tokens: 700 }, GateDecision::Allow, audit);
        let out = run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.stop_reason, StopReason::BudgetExceeded);
        assert!(out.est_tokens <= 700, "never charged past the budget, got {}", out.est_tokens);
        assert!(out.llm_calls >= 1 && out.llm_calls < 20);
    }

    #[tokio::test]
    async fn a_tool_needing_approval_is_held_back_and_never_executed() {
        let llm = CountingLlm::new(&["I'll send it.\nTOOL_CALL: fee.vat {\"amount\": 5}"]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::new();
        let task = governed(RunLimits::default(), GateDecision::RequiresApproval("moves money".into()), audit.clone());
        let out = run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.stop_reason, StopReason::ApprovalRequired);
        assert_eq!(tools.count(), 0, "the gated tool must not run");
        let pending = out.pending_approval.unwrap();
        assert_eq!(pending.tool_key, "fee.vat");
        assert_eq!(pending.params["amount"], 5);
        assert!(audit.kinds().contains(&AuditKind::ToolApprovalRequired));
        assert!(!audit.kinds().contains(&AuditKind::ToolAllowed));
    }

    #[tokio::test]
    async fn a_denied_tool_is_refused_and_the_model_is_told_so() {
        let llm = CountingLlm::new(&["TOOL_CALL: fee.vat {}", "I cannot do that, sorry."]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::new();
        let task = governed(RunLimits::default(), GateDecision::Deny("not permitted".into()), audit.clone());
        let out = run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(tools.count(), 0);
        assert_eq!(out.response, "I cannot do that, sorry.");
        assert!(audit.kinds().contains(&AuditKind::ToolDenied));
    }

    #[tokio::test]
    async fn a_failed_audit_write_stops_the_tool_from_running() {
        let llm = CountingLlm::new(&["TOOL_CALL: fee.vat {}", "done"]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::failing_on(AuditKind::ToolAllowed);
        let task = governed(RunLimits::default(), GateDecision::Allow, audit);
        let out = run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(out.stop_reason, StopReason::AuditFailed);
        assert_eq!(tools.count(), 0, "fail closed: no audit record, no action");
    }

    #[tokio::test]
    async fn every_step_of_a_run_is_audited_in_order() {
        let llm = CountingLlm::new(&["TOOL_CALL: fee.vat {}", "all done"]);
        let tools = CountingTools::new();
        let audit = RecordingAudit::new();
        let task = governed(RunLimits::default(), GateDecision::Allow, audit.clone());
        run_agent_turn("sys", &task, &tools_list(), &llm, &tools).await.unwrap();
        assert_eq!(audit.kinds(), vec![
            AuditKind::RunStarted, AuditKind::LlmCall, AuditKind::ToolAllowed, AuditKind::ToolResult,
            AuditKind::LlmCall, AuditKind::RunFinished,
        ]);
    }

    #[test]
    fn token_estimate_is_monotonic_and_rounds_up() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1);
        assert_eq!(estimate_tokens("abcde"), 2);
        assert!(estimate_tokens(&"x".repeat(1000)) > estimate_tokens(&"x".repeat(100)));
    }
}
