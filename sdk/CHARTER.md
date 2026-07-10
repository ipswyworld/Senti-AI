# CHARTER: sdk/

**Scope:** Client SDKs for third-party/external integration with Senti — the Plugin SDK's client-library surface ("like VS Code extensions" — Track 2 [Backend] #29).

**Existing sub-structure** (fully empty; **naming inconsistency flagged, not yet resolved**): `csharp/`, `excel/`, `go/{adapters, senti}/`, `java/`, `php/`, `py/` **and** `python/senti/` (both exist — likely one is stale), `rs/` **and** `rust/src/` (both exist — same issue), `ruby/`, `sheets/`, `ts/` **and** `typescript/src/` (same issue). Resolve the `py`/`python`, `rs`/`rust`, `ts`/`typescript` duplication (pick one naming convention) before either gets real code, so work doesn't split across both by accident.

**Canonical decision:** Blocked on two dependencies per Track 2 #29's stated requirement — the MCP Layer (`connectors/ai/mcp/`) and the Model/Prompt/Capability Registry (`registry/` root) must exist first, since the SDK's job is letting third parties register plugins/connectors/workflows through those. Building SDK code before either exists would have nothing real to call.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #29, **HIGH** but explicitly blocked — do not start real SDK implementation before `connectors/ai/mcp/` and `registry/` land. Track 2 #30 (AI Studio, no-code agent builder) depends on this + Superpacks after.

**Do not build here:** The MCP protocol implementation itself (→ `connectors/ai/mcp/`), the plugin marketplace/discovery catalog (→ `registry/` root, `connectors/marketplace/`).
