# CHARTER: jurisdictions/ (root)

**Scope:** New legal/regulatory rule packs per country — KYC document requirements, business licensing, versioned law text. The Governance "Jurisdiction Packs" concept from thoughts.md.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `china/`, `ethiopia/`, `eu/`, `global/`, `india/`, `kenya/`, `middle_east/`, `nigeria/`, `rwanda/`, `south_africa/`, `tanzania/`, `uganda/`, `uk/`, `usa/` — notably broader geographic ambition than `fee/jurisdictions/`'s current 7 African countries.

**Canonical decision (Track 0):** distinct scope from `fee/jurisdictions/` (built crate: tax/statutory *math* per country — Cargo.toml + src/ already exist). This folder is the *legal/regulatory* rule pack per country — licensing, KYC document lists, versioned law text — not tax calculation. Build both per new country as the pan-African/global expansion happens (Track 3), not a single merged concept.

**Backlog reference:** `SENTI_TODO.md`, Track 3, jurisdiction rule packs item.

**Do not build here:** Tax/statutory math (→ `fee/jurisdictions/`, already built for kenya/ethiopia/nigeria/rwanda/south_africa/tanzania/uganda).
