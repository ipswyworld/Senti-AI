# Agent Override Layer — Design (Task 0.2)

**Status:** Design only. No Rust code changed by this document — implementation is Track 1/2 work, sequenced before the Phase 1 tool-binding pass so the binding format accounts for overrides from day one.

## What "override" means here

The flat `agents/<domain>/` folders (e.g. `agents/accounting/`, `agents/aml/`, `agents/banking/`) are confirmed as an intentional **per-tenant / per-deployment partial-patch layer** on top of the base agent definitions in `agents/customer/<domain>/*.toml`. An override never redefines an agent from scratch — it patches specific fields of an existing base `AgentDefinition` for a given tenant (or for the whole deployment, as a default).

Concrete use cases this needs to support:
- A specific institutional tenant wants their Bookkeeping Agent to use a custom system prompt (their own tone/terminology).
- A tenant on a restricted plan should have a narrower tool list than the base definition grants (never wider — see the safety invariant below).
- A deployment wants to disable a specific agent entirely (`is_active = false`) without touching the shared base TOML that every other tenant also uses.
- A tenant wants tighter memory retention (e.g. 90 days instead of the base 365) for their own compliance reasons.

## Why the current loader can't already do this

`agents/registry/src/definition_loader.rs`'s `DefinitionLoader::walk` recursively parses every `*.toml` file it finds (skipping only `base/registry/runtime/lifecycle/monitoring/security/shared/target/.git`) directly into a full `AgentDefinition`, keyed by `def.key`, in one flat `HashMap`. The flat `agents/<domain>/` folders are **not** in that skip list. If an override file were dropped in today with the same `key` as a base definition, it would silently overwrite (or be overwritten by, depending on filesystem walk order) the base entry in the same map — nondeterministic, no actual merge, no tenant scoping. This needs a second, separate loading path.

## Proposed schema — `AgentOverride`

A new struct, distinct from `AgentDefinition`, with almost every field `Option<T>` so an override file only needs to state what it's actually changing:

```rust
// agents/registry/src/override_def.rs (proposed, not yet created)

#[derive(Debug, Clone, Deserialize)]
pub struct AgentOverride {
    pub base_key: String,               // matches AgentDefinition.key — required, identifies the target
    #[serde(default)]
    pub tenant_overrides: Vec<TenantOverride>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TenantOverride {
    pub tenant_id: String,              // a real tenant UUID/slug, or "*" for the deployment-wide default
    pub system_prompt_ref:  Option<String>,
    pub is_active:           Option<bool>,
    pub requires_approval:   Option<bool>,
    #[serde(default)]
    pub add_tools:           Vec<ToolBinding>,   // additive only
    #[serde(default)]
    pub remove_tool_keys:    Vec<String>,        // subtractive only, by tool_key
    #[serde(default)]
    pub narrow_permission_scopes: Vec<String>,   // must be a subset of base — see invariant below
    pub retention_days_override: Option<u32>,
    #[serde(default)]
    pub extra_responsibilities: Vec<String>,     // additive only
}
```

**Fields deliberately excluded from `TenantOverride`** — these define an agent's fundamental identity and wiring, and are never overridable: `key`, `id`, `category`, `template`, `lifecycle`, `department`, `memory.namespace`. Changing any of these isn't "customizing" an agent, it's making a different agent — that belongs in a new base definition, not an override.

## File placement and naming

`agents/<domain>/<agent_name>.override.toml` — the `.override.toml` suffix (distinct from the base's plain `.toml`) makes the two trivially distinguishable both to the loader and to a human `grep`. Example: `agents/accounting/bookkeeping.override.toml` overrides `agents/customer/accounting/bookkeeping.toml` (base key `accounting.bookkeeping`).

## Loader changes needed (Track 1/2 implementation, not this design pass)

1. Add `OverrideLoader::load_all(agents_dir)` alongside `DefinitionLoader`, walking specifically for `*.override.toml` files and producing `HashMap<String /* base_key */, AgentOverride>` — kept **separate** from the `AgentDefinition` map, never merged into it at load time.
2. `DefinitionLoader::walk` gains one more skip-check: skip any file matching `*.override.toml` (so the existing loader doesn't also try to parse it as a full `AgentDefinition` and fail deserialization).

## Hydration changes needed

`AgentHydrator::hydrate` gains an optional second argument:

```rust
pub fn hydrate(
    def: &AgentDefinition,
    tenant_id: Option<&str>,
    overrides: Option<&AgentOverride>,
) -> Result<Box<dyn BaseAgent>>
```

Resolution order per request: look up `overrides.tenant_overrides` for an exact `tenant_id` match first; if none, fall back to the `"*"` deployment-wide default entry if present; if neither, use the base `AgentDefinition` unchanged. This lookup happens at the same point in the Agent Runtime Platform's per-request lifecycle (Track 2 [Backend] #21) as "load policies" — it is not a separate step, it's part of that same policy-load call.

## Safety invariant — narrowing only, never widening

`narrow_permission_scopes` must be validated as a **subset** of the base definition's `permissions.scopes` at load time (fail startup / reject the override file otherwise, don't silently ignore it). The same logic applies to `add_tools`/`remove_tool_keys`: a tenant override can restrict which tools an agent may call, or add tools *the base definition's permission scopes already allow*, but it can never grant an agent a capability the base definition didn't already have. Without this rule, a misconfigured override file becomes a privilege-escalation bug, not a customization mechanism.

## Sequencing

This design should land before Phase 1's tool-binding pass, so `[[tools]]` bindings are written against a schema that already accounts for per-tenant tool add/remove from day one, rather than needing to be revisited once the override layer is actually implemented.
