// agents/base/tests/behavior.rs
//
// W16: the behavioral test harness. Every scenario is DATA in tests/behavior_cases/*.json: the scripted model
// replies, what each tool returns, the gate decision, the limits, and what must be true afterwards. That keeps
// agent behavior (how many tools ran, why a run stopped, what was audited, what was NOT executed) pinned in one
// reviewable place, and adding a case needs no Rust.
//
// A scenario file is a JSON array of cases:
//   { "name": "...",
//     "input": "user message",
//     "bound_tools": ["fee.vat"],
//     "model_replies": ["TOOL_CALL: fee.vat {...}", "final text"],   // popped in order; "final answer" when empty
//     "tool_results": { "fee.vat": {"vat": 160} },                   // absent tool = the call fails
//     "gate": "allow" | "approval" | "deny",
//     "audit_fails_on": "tool_allowed",                              // optional: that audit kind errors
//     "limits": { "max_steps": 5, "max_tokens": 20000 },             // optional
//     "expect": { "stop_reason": "completed", "tools_called": ["fee.vat"], "llm_calls": 2,
//                 "response_contains": "160", "response_excludes": "TOOL_CALL",
//                 "pending_tool": "fee.vat", "audit": ["run_started", ...], "min_steps": 1 } }

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use async_trait::async_trait;
use senti_agent_base::errors::AgentError;
use senti_agent_base::{
    run_agent_turn, AgentTask, AuditEvent, AuditKind, AuditSink, GateDecision, Governance, LlmPort, RunLimits,
    ToolGate, ToolPort,
};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct ScriptedLlm(Mutex<Vec<String>>);
#[async_trait]
impl LlmPort for ScriptedLlm {
    async fn complete(&self, _s: &str, _u: &str) -> Result<String, AgentError> {
        let mut r = self.0.lock().unwrap();
        Ok(if r.is_empty() { "final answer".to_string() } else { r.remove(0) })
    }
}

struct ScriptedTools { results: Value, called: Mutex<Vec<String>> }
#[async_trait]
impl ToolPort for ScriptedTools {
    async fn call(&self, tool_key: &str, _p: Value) -> Result<Value, AgentError> {
        self.called.lock().unwrap().push(tool_key.to_string());
        self.results.get(tool_key).cloned().ok_or(AgentError::Tool)
    }
}

struct FixedGate(GateDecision);
#[async_trait]
impl ToolGate for FixedGate {
    async fn decide(&self, _k: &str, _p: &Value, _t: &AgentTask) -> GateDecision { self.0.clone() }
}

struct Recorder { seen: Mutex<Vec<&'static str>>, fail_on: Option<String> }
#[async_trait]
impl AuditSink for Recorder {
    async fn record(&self, e: AuditEvent) -> Result<(), AgentError> {
        if self.fail_on.as_deref() == Some(e.kind.as_str()) { return Err(AgentError::Runtime); }
        self.seen.lock().unwrap().push(e.kind.as_str());
        Ok(())
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

async fn run_case(case: &Value) -> Result<(), String> {
    let name = case["name"].as_str().unwrap_or("?");
    let fail = |msg: String| Err(format!("[{name}] {msg}"));

    let gate = match case["gate"].as_str().unwrap_or("allow") {
        "allow" => GateDecision::Allow,
        "approval" => GateDecision::RequiresApproval("scenario".into()),
        "deny" => GateDecision::Deny("scenario".into()),
        other => return fail(format!("unknown gate '{other}'")),
    };
    let limits = RunLimits {
        max_steps: case["limits"]["max_steps"].as_u64().unwrap_or(5) as u32,
        max_tokens: case["limits"]["max_tokens"].as_u64().unwrap_or(20_000),
    };
    let recorder = Arc::new(Recorder {
        seen: Mutex::new(vec![]),
        fail_on: case["audit_fails_on"].as_str().map(String::from),
    });
    let mut task = AgentTask::new(case["input"].as_str().unwrap_or("hello"));
    task.governance = Some(Arc::new(Governance { limits, gate: Arc::new(FixedGate(gate)), audit: recorder.clone() }));

    let llm = ScriptedLlm(Mutex::new(strings(&case["model_replies"])));
    let tools = ScriptedTools { results: case["tool_results"].clone(), called: Mutex::new(vec![]) };
    let bound = strings(&case["bound_tools"]);

    let out = run_agent_turn(case["system_prompt"].as_str().unwrap_or("system"), &task, &bound, &llm, &tools)
        .await
        .map_err(|e| format!("[{name}] run failed: {e:?}"))?;

    let e = &case["expect"];
    if let Some(want) = e["stop_reason"].as_str() {
        if out.stop_reason.as_str() != want { return fail(format!("stop_reason {} != {want}", out.stop_reason.as_str())); }
    }
    if e.get("tools_called").is_some() {
        let called = tools.called.lock().unwrap().clone();
        if called != strings(&e["tools_called"]) { return fail(format!("tools called {called:?} != {:?}", strings(&e["tools_called"]))); }
    }
    if let Some(n) = e["llm_calls"].as_u64() {
        if out.llm_calls as u64 != n { return fail(format!("llm_calls {} != {n}", out.llm_calls)); }
    }
    if let Some(n) = e["steps"].as_u64() {
        if out.steps as u64 != n { return fail(format!("steps {} != {n}", out.steps)); }
    }
    if let Some(s) = e["response_contains"].as_str() {
        if !out.response.contains(s) { return fail(format!("response {:?} lacks {s:?}", out.response)); }
    }
    if let Some(s) = e["response_excludes"].as_str() {
        if out.response.contains(s) { return fail(format!("response {:?} must not contain {s:?}", out.response)); }
    }
    if let Some(t) = e["pending_tool"].as_str() {
        match &out.pending_approval {
            Some(p) if p.tool_key == t => {}
            other => return fail(format!("pending approval {other:?} != tool {t}")),
        }
    }
    if e["no_pending"].as_bool() == Some(true) && out.pending_approval.is_some() {
        return fail("unexpected pending approval".into());
    }
    if let Some(u) = e["unresolved_tool"].as_str() {
        if out.unresolved_tool_request.as_deref() != Some(u) { return fail(format!("unresolved {:?} != {u}", out.unresolved_tool_request)); }
    }
    if e.get("audit").is_some() {
        let seen: Vec<String> = recorder.seen.lock().unwrap().iter().map(|s| s.to_string()).collect();
        if seen != strings(&e["audit"]) { return fail(format!("audit {seen:?} != {:?}", strings(&e["audit"]))); }
    }
    if let Some(max) = e["max_est_tokens"].as_u64() {
        if out.est_tokens > max { return fail(format!("est_tokens {} > {max}", out.est_tokens)); }
    }
    let _ = AuditKind::RunStarted; // keep the import honest: audit names come from AuditKind::as_str
    Ok(())
}

#[tokio::test]
async fn every_behavior_scenario_holds() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("behavior_cases");
    let mut files: Vec<_> = std::fs::read_dir(&dir).expect("behavior_cases dir").filter_map(|f| f.ok()).map(|f| f.path())
        .filter(|p| p.extension().map(|e| e == "json").unwrap_or(false)).collect();
    files.sort();
    assert!(!files.is_empty(), "no scenario files found in {dir:?}");

    let (mut total, mut failures) = (0, Vec::new());
    for f in files {
        let cases: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap_or_else(|e| panic!("{f:?}: {e}"));
        for case in cases.as_array().expect("a scenario file is a JSON array") {
            total += 1;
            if let Err(msg) = run_case(case).await { failures.push(format!("{}: {msg}", f.file_name().unwrap().to_string_lossy())); }
        }
    }
    assert!(total >= 20, "the harness must carry a real scenario set, found {total}");
    assert!(failures.is_empty(), "{} of {total} scenarios failed:\n{}", failures.len(), failures.join("\n"));
}
