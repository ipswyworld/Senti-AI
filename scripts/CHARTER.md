# CHARTER: scripts/

**Scope:** Operational/DevOps automation — deployment, backup, migration, maintenance, and security tooling. Application code does not belong here.

**Existing sub-structure:**
- `cleanup_dead_code.sh` — **real, in use** (root-level file).
- `security/{kafka, pki, redis, slsa, ssdf}/` — `pki/` is where Track 1 [DevOps/Security] #1's CA rotation/cert reissue script lands. `slsa/`/`ssdf/` (supply-chain provenance / Secure Software Development Framework tooling) aren't referenced elsewhere in `SENTI_TODO.md` — real infrastructure-maturity work, not yet scoped into a numbered task.
- `agents/`, `backup/`, `benchmarking/`, `cleanup/`, `deploy/` **and** `deployment/` (both exist — likely redundant, pick one before adding real scripts to either), `maintenance/`, `migration/`, `ops/`, `setup/`, `utilities/`.

**Canonical decision:** `scripts/security/pki/` directly serves Track 1 [DevOps/Security] #1-4 (CA rotation, secret rotation, `.gitignore` fix, secret-scanning CI gate) — sequence that work here first, it's flagged **HIGH** and first in the whole backlog. Resolve the `deploy/`/`deployment/` naming duplication before either accumulates real scripts.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [DevOps/Security] #1-4.

**Do not build here:** Any application/service code — this folder is operational tooling invoked by CI/ops, not a service.
