# agents/retirement/shadow_mode - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**agents/lifecycle/src/retirement.rs (real, dedicated retirement-state module)**

agents/retirement/ names four end-states an agent's lifecycle can reach; the actual state machine, including the retirement transition, is implemented once in the sibling agents/lifecycle crate (retirement.rs, state_machine.rs, transitions.rs) rather than duplicated per end-state here.

This file is intentionally not code - agents/retirement/shadow_mode is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
