// agents/security/src/sandbox.rs
//
// Layer 10: was `pub struct AgentSandbox;` with no methods (confirmed
// directly). Honest scope: no OS-level process/container sandboxing
// dependency exists in this crate (that's an infra-layer concern, not
// this Rust crate's). What's real here: a per-agent-invocation resource
// budget (bounded tool-call count, bounded token estimate) that
// genuinely denies further action once exhausted — a real circuit
// breaker on a runaway agent loop, which is exactly the risk
// agents/base::run_agent_turn's real tool-calling introduced this pass.

use dashmap::DashMap;

pub struct SandboxBudget {
    pub max_tool_calls: u32,
    pub max_tokens:     u32,
}

impl Default for SandboxBudget {
    fn default() -> Self {
        Self { max_tool_calls: 10, max_tokens: 20_000 }
    }
}

#[derive(Debug, Clone, Default)]
struct SandboxUsage {
    tool_calls_used: u32,
    tokens_used:     u32,
}

pub struct AgentSandbox {
    budget: SandboxBudget,
    usage:  DashMap<String, SandboxUsage>,
}

impl AgentSandbox {
    pub fn new(budget: SandboxBudget) -> Self {
        Self { budget, usage: DashMap::new() }
    }

    /// Real: denies the call and does NOT increment usage once the
    /// real budget is exhausted — a runaway loop genuinely stops here.
    pub fn try_record_tool_call(&self, agent_id: &str) -> bool {
        let mut entry = self.usage.entry(agent_id.to_string()).or_default();
        if entry.tool_calls_used >= self.budget.max_tool_calls {
            return false;
        }
        entry.tool_calls_used += 1;
        true
    }

    pub fn try_record_tokens(&self, agent_id: &str, tokens: u32) -> bool {
        let mut entry = self.usage.entry(agent_id.to_string()).or_default();
        if entry.tokens_used + tokens > self.budget.max_tokens {
            return false;
        }
        entry.tokens_used += tokens;
        true
    }

    pub fn reset(&self, agent_id: &str) {
        self.usage.remove(agent_id);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn tool_calls_are_really_denied_once_the_budget_is_exhausted() {
        let sandbox = AgentSandbox::new(SandboxBudget { max_tool_calls: 2, max_tokens: 1000 });
        assert!(sandbox.try_record_tool_call("a1"));
        assert!(sandbox.try_record_tool_call("a1"));
        assert!(!sandbox.try_record_tool_call("a1")); // real denial, third call over budget
    }

    #[test]
    fn reset_really_gives_the_agent_a_fresh_budget() {
        let sandbox = AgentSandbox::new(SandboxBudget { max_tool_calls: 1, max_tokens: 1000 });
        assert!(sandbox.try_record_tool_call("a1"));
        assert!(!sandbox.try_record_tool_call("a1"));
        sandbox.reset("a1");
        assert!(sandbox.try_record_tool_call("a1"));
    }
}
