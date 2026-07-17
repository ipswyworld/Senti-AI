// agents/base/ethics/_gap.rs
//
// Layer 11 (task #152): honest gap, not a fold. No real implementation
// of this concept exists anywhere in the codebase (verified by direct
// search this pass). No per-agent ethics-charter or ethics-scoring mechanism exists. brain/shujaa/safety/__init__.py (check_query/check_capability) is real content-safety filtering, a related but distinct concern - it blocks unsafe queries/capabilities, it does not evaluate an agent's actions against an ethics policy. agents/security::sandbox::AgentSandbox is the nearest real enforcement point for extending this, per the same reasoning as constitution/ above.

pub const REAL_GAP: &str = "No per-agent ethics-charter or ethics-scoring mechanism exists. brain/shujaa/safety/__init__.py (check_query/check_capability) is real content-safety filtering, a related but distinct concern - it blocks unsafe queries/capabilities, it does not evaluate an agent's actions against an ethics policy. agents/security::sandbox::AgentSandbox is the nearest real enforcement point for extending this, per the same reasoning as constitution/ above.";
