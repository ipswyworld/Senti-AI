# agents/compliance - Layer 11 honest gap (task #152)

No real implementation of this concept exists anywhere in the codebase
(verified by direct search this pass). This is not being fabricated
with a plausible-sounding stub.

**Real gap:** agents/compliance/ is explicitly the designated (but not yet populated) per-domain override layer for compliance per agents/CHARTER.md's own canonical decision - not a fold target confusion, a real not-yet-built override layer. The engine it would override is real: core/api/src/compliance/ (watchlist.rs, onboarding.rs, case_management.rs, retention.rs, evidence.rs). No AgentOverride TOML files exist yet for compliance specifically, even though OVERRIDE_LAYER_DESIGN.md defines the schema.
