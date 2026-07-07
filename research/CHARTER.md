# CHARTER: research/

**Scope:** Senti Research — the actual research pack (paper/patent/market/economic/legal/company/competitor research, trend analysis). Unlike Finance and Markets, **no underlying engine exists anywhere for this pack today** — `swarms/team_swarm/src/research.rs` is Senti's *internal* AI-research team agent (R&D on Senti itself), a completely different thing. This pack needs real capability built, not just composition over an existing engine.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `citations/`, `competitor_analysis/`, `internet/` (web research), `markets/` (market-research topic tracking — distinct from the `markets/` root pack, which is price/trading data), `news/`, `papers/` (academic/financial paper search), `regulations/` (regulatory research), `reports/`.

**Canonical decision (Track 0):** Build real capability here — this is not a thin orchestration shell like Finance/Markets/Analytics, because there's nothing underneath to orchestrate yet.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #5. Priority MEDIUM-HIGH — needs the underlying capability built, not just composition.

**Do not build here:** Senti's own internal R&D team-agent behavior (→ `swarms/team_swarm/src/research.rs`, a different concern), market price/trading data (→ `markets/` root).
