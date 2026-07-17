# swarms/api - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**swarms/control_plane/src/api/ (real: agents_api.rs, mod.rs) + swarms/control_plane/src/routes_agents.rs**

The control_plane crate already exposes a real swarm-facing API surface; core/api/src/api/routes.rs is the platform's general API router.

This file is intentionally not code - swarms/api is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
