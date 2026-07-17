# agents/shared/capabilities - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**agents/base/src/capabilities.rs, agents/registry/src/capabilities.rs**

Both the base agent crate and the registry crate already implement capability definitions/matching; a third shared/ copy would duplicate real code.

This file is intentionally not code - agents/shared/capabilities is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
