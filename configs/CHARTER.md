# CHARTER: configs/

**Scope:** Environment/deployment configuration — never secrets (those go through the secrets vault per Track 2 [DevOps/Security] #5, never committed here).

**Existing sub-structure** (fully empty): `development/`, `local/`, `production/`, `staging/`, `testing/` — split by environment, matching Track 1 [DevOps/Security] #6's explicit request.

**Canonical decision:** Environment-first split (current scaffolding) stays as the top-level organization. Whether to nest by concern within each environment folder (`configs/<env>/{app, logging, security, observability, feature_flags}/`) vs. leaving each environment flat is an **open, non-blocking question** — per `SENTI_TODO.md`'s "Noted, not acted on" section, decide this when the folder gets its first real content, not before; the two schemes aren't mutually exclusive.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [DevOps/Security] #6, **LOW**.

**Do not build here:** Secrets of any kind (API keys, passwords, connection strings) — those belong in the secrets vault (Track 2 [DevOps/Security] #5), never in a committed config file.
