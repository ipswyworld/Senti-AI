# CHARTER: packs/ (root)

**Scope: RESOLVED — Option A.** This folder is the Skills/Knowledge Marketplace — third-party and installable packs — **not** a nesting home for the first-party flagship packs (`finance/`, `markets/`, `sentinel/`, `research/`, `analytics/`, etc.), which stay independent root-level folders per the earlier decision.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `agent/`, `business_function/`, `capability/`, `developer/`, `domain/`, `foundation/`, `industry/`, `integration/`, `jurisdiction/`, `marketplace/`, `template/`, `workflow/`.

**Canonical decision:** add `pack_common/{contracts, events, interfaces, schemas, utils}/` here — the shared contract every pack (marketplace or flagship) conforms to (lifecycle hooks, event schemas, capability declarations). This is the natural foundation for the Plugin SDK (Track 2 [Backend] #29), since third-party packs need the same contract first-party packs use.

**Backlog reference:** `SENTI_TODO.md`, "Resolved: flagship packs stay flat (Option A)" section. `pack_common/` priority MEDIUM, sequence before Plugin SDK work.

**Do not build here:** Senti Finance/Markets/Sentinel/Research/Analytics/etc. themselves (→ their own root-level folders).
