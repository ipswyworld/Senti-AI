// agents/base/constitution/_gap.rs
//
// Layer 11 (task #152): honest gap, not a fold. No real implementation
// of this concept exists anywhere in the codebase (verified by direct
// search this pass). No per-agent 'constitution' document/enforcement mechanism exists. agents/security::sandbox::AgentSandbox (real: try_record_tool_call/try_record_tokens budget enforcement) is the nearest real enforcement point, but it does budget/rate-limit denial only - not values/constraint-document enforcement. swarms/governance/{charters,constitution}/ are the same unbuilt concept at the swarm level (see there).

pub const REAL_GAP: &str = "No per-agent 'constitution' document/enforcement mechanism exists. agents/security::sandbox::AgentSandbox (real: try_record_tool_call/try_record_tokens budget enforcement) is the nearest real enforcement point, but it does budget/rate-limit denial only - not values/constraint-document enforcement. swarms/governance/{charters,constitution}/ are the same unbuilt concept at the swarm level (see there).";
