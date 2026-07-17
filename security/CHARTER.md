# CHARTER: security/

**Scope:** The cross-cutting Security/Governance Center product surface — SIEM, SOC, DLP, data masking, and ABAC. Distinct from the security crates that already exist and work.

**Status correction (2026-07-17): this was NOT 0% built.** `core/api/src/security_center.rs` (435 lines, real) already implements SIEM-lite (burst-detection correlation over `security_events`) and a first-pass ABAC (clearance-level checks + business-hours gate). The real remaining gap is narrower: SOC playbook execution (currently starts a workflow "best-effort" with undefined steps), context-aware DLP (currently real but regex-pattern-only, log-only rather than hard-blocking), and the `encryption/`/`iam/`/`keys/` product surfaces on top of the already-real `core/api/src/security/envelope_encryption.rs`. See task #102 (in progress) for the live build closing this out.

**RIST decision (closes task #70, 2026-07-17):** Senti RIST (Risk, Intelligence, Security, Trust) was a named-but-never-built flagship concept with zero code/schema/docs presence anywhere. Formally decided: RIST's intended scope is absorbed into Sentinel (risk/graph/correlation — see `sentinel/CHARTER.md`'s matching note) and this Security/Governance Center (security/trust) rather than built as a third, separate platform. No `rist/` folder gets created; this line is the permanent record of that decision.

**Existing sub-structure:** `csp/` (content security policy), `network/` (network-layer security), `waf/` (web application firewall rules/config) — still pre-scaffolded, no implementation yet. `encryption/`, `iam/`, `keys/` — real product-surface build in progress per #102 (key-rotation surface over the real envelope_encryption.rs DEK/HKDF machinery; IAM policy CRUD over the real ABAC clearance-level model).

**Canonical decision (Track 0):** This folder does **not** replace or duplicate the already-built security systems:
- `agents/security/` (built, real Rust crate) — agent-runtime security controls. Keep as-is.
- `core/api/src/security/` (built) — API/edge-layer security: envelope encryption, audit chain, sanitizer. Keep as-is.
- The empty `swarms/security/`, `swarms/platform_swarm/security/`, `swarms/team_swarm/security/` folders should fold into calling `agents/security` rather than becoming a third implementation.

This folder (`security/` root) is for the genuinely new work: SIEM/SOC monitoring, DLP, data masking, and ABAC, none of which exist today.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [DevOps/Security] #2. Priority MEDIUM-HIGH, sequence after Track 1's secret hygiene lands. Note: `keys/` here should not duplicate the PKI rotation work in Track 1 — that's operational/DevOps; this is the ongoing key-management *product* surface.

**Do not build here:** Agent-runtime auth (→ `agents/security/`), API/edge encryption (→ `core/api/src/security/`), PKI certificate issuance (→ `pki/` + Track 1 rotation work).
