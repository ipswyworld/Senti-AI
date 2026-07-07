# CHARTER: security/

**Scope:** The new cross-cutting Security/Governance Center product surface — SIEM, SOC, DLP, data masking, and ABAC. This is the layer that's currently 0% built anywhere in the codebase, distinct from the security crates that already exist and work.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `csp/` (content security policy), `encryption/`, `iam/`, `keys/` (key management/rotation), `network/` (network-layer security), `waf/` (web application firewall rules/config).

**Canonical decision (Track 0):** This folder does **not** replace or duplicate the already-built security systems:
- `agents/security/` (built, real Rust crate) — agent-runtime security controls. Keep as-is.
- `core/api/src/security/` (built) — API/edge-layer security: envelope encryption, audit chain, sanitizer. Keep as-is.
- The empty `swarms/security/`, `swarms/platform_swarm/security/`, `swarms/team_swarm/security/` folders should fold into calling `agents/security` rather than becoming a third implementation.

This folder (`security/` root) is for the genuinely new work: SIEM/SOC monitoring, DLP, data masking, and ABAC, none of which exist today.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [DevOps/Security] #2. Priority MEDIUM-HIGH, sequence after Track 1's secret hygiene lands. Note: `keys/` here should not duplicate the PKI rotation work in Track 1 — that's operational/DevOps; this is the ongoing key-management *product* surface.

**Do not build here:** Agent-runtime auth (→ `agents/security/`), API/edge encryption (→ `core/api/src/security/`), PKI certificate issuance (→ `pki/` + Track 1 rotation work).
