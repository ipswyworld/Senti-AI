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
use serde_json::Value;
use crate::errors::AgentError;

/// One real unit of work handed to an agent. `tenant_id` flows through
/// so the override layer (agents/registry/src/override_def.rs) and any
/// tool call the agent makes stay tenant-scoped.
#[derive(Debug, Clone)]
pub struct AgentTask {
    pub input:     String,
    pub tenant_id: Option<String>,
    pub mission_id: Option<String>,
}

impl AgentTask {
    pub fn new(input: impl Into<String>) -> Self {
        Self { input: input.into(), tenant_id: None, mission_id: None }
    }
}

#[derive(Debug, Clone)]
pub struct ToolInvocationRecord {
    pub tool_key: String,
    pub success:  bool,
}

#[derive(Debug, Clone)]
pub struct AgentOutput {
    pub response:         String,
    pub tools_invoked:    Vec<ToolInvocationRecord>,
    /// True if the agent asked for a tool but none of its bound tools
    /// matched — real, honest signal rather than silently ignoring it.
    pub unresolved_tool_request: Option<String>,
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

/// Real, minimal structured tool-call convention: the synthesized (or
/// hand-authored) system prompt tells the model to emit this exact
/// marker line when it wants to invoke one of its bound tools. Kept
/// deliberately simple (one tool call per turn, JSON payload on the
/// same line) rather than a full multi-step ReAct loop — an honest,
/// bounded first slice per this session's established pattern, not a
/// claim of a general agentic tool-use framework.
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

/// The real, shared execution core every one of the 8 templates calls
/// identically for this first pass (template-specific differentiation —
/// Supervisor's multi-agent result aggregation, Planner's task
/// decomposition, etc. — is real depth to layer on top of this later,
/// named explicitly rather than faked now). One real LLM call, an
/// optional single real tool round-trip if the model asks for a bound
/// tool, then a second real LLM call to fold the tool result back in.
pub async fn run_agent_turn(
    system_prompt: &str,
    task:          &AgentTask,
    bound_tools:   &[String],
    llm:           &dyn LlmPort,
    tools:         &dyn ToolPort,
) -> Result<AgentOutput, AgentError> {
    let first_response = llm.complete(system_prompt, &task.input).await
        .map_err(|_| AgentError::Runtime)?;

    let Some((tool_key, params)) = parse_tool_call(&first_response) else {
        return Ok(AgentOutput { response: first_response, tools_invoked: vec![], unresolved_tool_request: None });
    };

    if !bound_tools.iter().any(|t| t == &tool_key) {
        // Real, honest degradation: the model asked for a tool this
        // agent isn't actually bound to. Return the raw response with
        // the unresolved request flagged rather than silently invoking
        // an unauthorized tool or pretending nothing happened.
        return Ok(AgentOutput {
            response: first_response,
            tools_invoked: vec![],
            unresolved_tool_request: Some(tool_key),
        });
    }

    let tool_result = tools.call(&tool_key, params).await;
    let (success, result_text) = match &tool_result {
        Ok(v)  => (true, v.to_string()),
        Err(_) => (false, "tool call failed".to_string()),
    };

    let follow_up_input = format!(
        "{}\n\n[TOOL RESULT for {}]\n{}\n[END TOOL RESULT — respond to the user now, do not call another tool]",
        task.input, tool_key, result_text
    );
    let final_response = llm.complete(system_prompt, &follow_up_input).await
        .map_err(|_| AgentError::Runtime)?;

    Ok(AgentOutput {
        response: final_response,
        tools_invoked: vec![ToolInvocationRecord { tool_key, success }],
        unresolved_tool_request: None,
    })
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
}
