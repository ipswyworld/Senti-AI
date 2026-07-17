# agents/aml - Layer 11 fold note (task #152)

Empty pre-scaffolded folder. Real coverage already exists at:

**core/api/src/compliance/watchlist.rs (real PEP fuzzy-matching engine), intelligence/domain_intelligence/aml/ (real Superpack corpus)**

The real AML engine lives in core/api per compliance/CHARTER.md; agents/aml/ is the (unpopulated) per-domain override layer for it.

This file is intentionally not code - agents/aml is not a Rust workspace
member and has no Python runtime context, so a fold note here is
documentation, matching the convention used for non-compiled
directories elsewhere in this pass.
