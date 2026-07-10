# CHARTER: docs/

**Scope:** Project documentation — architecture references, API docs, deployment/operations guides, tutorials, incident playbooks, and decision records.

**Existing sub-structure** (fully empty): `api/`, `architecture/`, `decisions/`, `deployment/`, `development/`, `images/`, `incident-playbooks/`, `integrations/`, `operations/`, `security/`, `tutorials/`, `user-guides/`.

**Canonical decision:** `SENTI_TODO.md`'s addenda names `docs/adr/` for the ADR (Architecture Decision Record) practice, but this folder already has `decisions/`, which serves the same purpose — use the existing `decisions/` folder for ADRs rather than creating a second, competing `adr/` folder. Pairs naturally with the Decision Log feature (Track 2 [Backend] #7, `decision_log.rs`).

**Backlog reference:** `SENTI_TODO.md`, Track 3 addenda #5 (ADR practice, **LOW**, lightweight).

**Do not build here:** No competing-implementation risk — this folder is documentation, not code. The one real decision is `decisions/` vs. a separate `adr/`, resolved above in favor of the existing folder.
