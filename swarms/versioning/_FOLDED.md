# swarms/versioning - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**agents/registry/src/versions.rs (real)**

The registry crate owns version tracking across the fleet; no swarm-specific versioning module exists or is needed as a duplicate.

This file is intentionally not code - swarms/versioning is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
