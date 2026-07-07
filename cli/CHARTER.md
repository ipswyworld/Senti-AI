# CHARTER: cli/

**Scope:** The Developer Platform CLI — currently completely empty despite `sdk/` having TypeScript/Python/Rust/Go SDKs.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `commands/`, `config/`, `output/`.

**Canonical decision (Track 0):** builds on top of the SDKs already scaffolded in `sdk/` and the OpenAPI spec at repo root (`openapi.yaml`) — not a parallel API client.

**Backlog reference:** referenced in the Developer Platform track; ties to Plugin SDK (Track 2 [Backend] #29) once that exists, since a CLI is typically how developers scaffold/test plugins.

**Do not build here:** A new API client layer (→ `sdk/`, already scaffolded per language).
