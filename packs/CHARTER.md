# CHARTER: packs/ (root)

**Scope: RESOLVED — Option A.** This folder is the Skills/Knowledge Marketplace — third-party and installable packs — **not** a nesting home for the first-party flagship packs (`finance/`, `markets/`, `sentinel/`, `research/`, `analytics/`, etc.), which stay independent root-level folders per the earlier decision.

**Status correction (2026-07-17): this was NOT 0% built.** Direct inspection found every one of the 12 sub-structure folders below already has a real `manifest.json` (conforming to `pack_common.contract.PackManifest`) and a real lifecycle-hook `__init__.py` (subclassing `pack_common.contract.PackLifecycleHook`) — a prior session built this out fully, the tracker/CHARTER simply never got updated. `packs/marketplace/manager.py` (407 lines) is a real `PackMarketplaceManager`: manifest scanning, semver dependency resolution, dynamic lifecycle-hook loading via `importlib`, and dual persistence (local `installed.json` + the real `plugins`/`pack_events` Postgres tables). The one real, confirmed gap was that this manager had **zero HTTP callers anywhere** — fixed in Final Remediation Part 2 (task #158): `brain/shujaa/api/server.py` now exposes `GET /packs/marketplace`, `POST /packs/marketplace/{pack_id}/install`, `POST /packs/marketplace/{pack_id}/uninstall`, and `brain/shujaa/api/Dockerfile` now copies `packs/` into the image (it wasn't reachable inside the container before, since only `brain/shujaa/` was copied) with `psycopg2-binary` added to make the manager's Postgres path actually usable instead of silently falling back to file-only.

**Existing sub-structure** (all real, populated): `agent/`, `business_function/`, `capability/`, `developer/`, `domain/`, `foundation/`, `industry/`, `integration/`, `jurisdiction/`, `marketplace/`, `template/`, `workflow/`.

**Honest, still-real gaps (not fabricated here):** no submission/review workflow exists for an actual external vendor to propose a new pack (pending → approved/rejected) — today's "available" packs are whatever's scanned off local disk, there's no untrusted-submission path. No revenue-share/billing hooks exist either. Both are real, separate, unbuilt pieces distinct from the install/uninstall lifecycle that is now real and reachable.

**Canonical decision:** `pack_common/{contracts, events, interfaces, schemas, utils}/`-equivalent shared contract is real (`pack_common/{contract,event,schema,utils}.py`) — the shared contract every pack (marketplace or flagship) conforms to (lifecycle hooks, event schemas, capability declarations).

**Backlog reference:** `SENTI_TODO.md`, "Resolved: flagship packs stay flat (Option A)" section.

**Do not build here:** Senti Finance/Markets/Sentinel/Research/Analytics/etc. themselves (→ their own root-level folders).
