// core/api/src/agent_bridge.rs
//
// Layer 10: the real, concrete implementations of senti_agent_base's
// LlmPort/ToolPort — the two ports that file deliberately left
// unimplemented (agents/base has zero network/DB dependencies by
// design). This is where they meet the platform's already-real
// backends: `InferenceClient::complete()` (core/api/src/adapters/
// inference_client.rs's new method, hitting llm_worker's new
// /complete endpoint) and `ToolExecutor::execute()`
// (core/src/tools/executor.rs, already real and complete — 18+
// generator/fee/banking tools).
//
// Concurrency: both wrappers hold only `Arc`-shared, already-Send+Sync
// handles (`Arc<dyn InferenceClient>` from AppState, and a PgPool
// clone) — no locks, no per-call mutable state. Safe to construct once
// per request (or once per process and reused) and call concurrently
// from as many hydrated agents as are executing at once.

use async_trait::async_trait;
use senti_agent_base::execution::{LlmPort, ToolPort};
use senti_agent_base::errors::AgentError;
use senti_core::ports::inference_client::InferenceClient;
use senti_core::tools::executor::ToolExecutor;
use senti_core::tools::schema::{ToolInput, ToolCaller};
use serde_json::Value;
use std::sync::Arc;
use std::collections::HashMap;

pub struct InferenceLlmPort {
    inference: Arc<dyn InferenceClient + Send + Sync>,
}

impl InferenceLlmPort {
    pub fn new(inference: Arc<dyn InferenceClient + Send + Sync>) -> Self {
        Self { inference }
    }
}

#[async_trait]
impl LlmPort for InferenceLlmPort {
    async fn complete(&self, system_prompt: &str, user_message: &str) -> Result<String, AgentError> {
        self.inference.complete(system_prompt, user_message).await
            .map_err(|e| {
                tracing::warn!(error = %e, "agent LLM completion failed");
                AgentError::Runtime
            })
    }
}

pub struct ExecutorToolPort {
    pg: sqlx::PgPool,
    agent_id: String,
}

impl ExecutorToolPort {
    pub fn new(pg: sqlx::PgPool, agent_id: impl Into<String>) -> Self {
        Self { pg, agent_id: agent_id.into() }
    }
}

#[async_trait]
impl ToolPort for ExecutorToolPort {
    async fn call(&self, tool_key: &str, params: Value) -> Result<Value, AgentError> {
        let params_map: HashMap<String, Value> = match params {
            Value::Object(map) => map.into_iter().collect(),
            Value::Null => HashMap::new(),
            other => {
                // A tool call with a non-object payload is a real,
                // honest caller error (the LLM emitted a malformed
                // TOOL_CALL line) — reject it rather than silently
                // discarding the params or guessing a key for it.
                tracing::warn!(?other, tool_key, "tool call params were not a JSON object");
                return Err(AgentError::Tool);
            }
        };

        let input = ToolInput {
            tool_name: tool_key.to_string(),
            params:    params_map,
            caller:    ToolCaller::Agent { agent_id: self.agent_id.clone(), step: 0 },
        };

        let output = ToolExecutor::execute(input, Some(&self.pg)).await
            .map_err(|e| {
                tracing::warn!(error = %e, tool_key, "agent tool execution failed");
                AgentError::Tool
            })?;

        if !output.success {
            tracing::warn!(tool_key, error = ?output.error, "agent-invoked tool reported failure");
            return Err(AgentError::Tool);
        }

        Ok(output.data)
    }
}
