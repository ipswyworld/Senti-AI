# CHARTER: ui/ (root)

**Scope:** Senti UI Runtime — in-chat interactive charts, tables, forms, spreadsheets, canvas, dashboards, PDF viewer, mini-apps. The layer that turns Senti from "an AI that answers questions" into "an AI that constructs interactive financial applications on demand."

**Existing sub-structure** (pre-scaffolded, no implementation yet): `web/`, `mobile/` — platform-specific rendering targets for the same component set.

**Canonical decision (Track 0):** built on top of the Response Composer + Artifact Engine (Track 2 [Backend] #1), which decides *what* to render; this folder is *how* it renders. Distinct from `experience/conversational/ui/` if that folder is ever built out (per the Part 3 tree notes) — resolve which owns what via a follow-up charter if `experience/` work starts; for now, this is the canonical UI Runtime location.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #2. Priority MEDIUM. Dependency: Response Composer + Artifact Engine.

**Do not build here:** Deciding what content an answer needs (→ Response Composer, which calls into this runtime to render its decision).
