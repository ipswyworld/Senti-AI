# agents/shared/skills - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**agents/registry/src/capabilities.rs, agents/registry/src/matching.rs**

The registry crate's capability catalog and matching engine are the real mechanism by which agents compose skills; no separate shared/skills implementation exists or is needed.

This file is intentionally not code - agents/shared/skills is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
