# CHARTER: markets/

**Scope:** Senti Markets v2 — Global Market Intelligence, Quantitative Research, Trading Intelligence, and Financial Prediction superpack. Comparable in scope to Sentinel; treat as its own dedicated epic, not a side feature. **Correction to the prior audit:** this pack's real data-ingestion code lives in `models/senti_ml/markets/` (yfinance/CoinGecko/NewsAPI + walk-forward backtesting) — the earlier citation of `research/markets` as proof this pack exists was wrong; that path is a market-*research* topic folder under the Research pack, unrelated.

**Existing sub-structure** (pre-scaffolded, no implementation yet — maps directly onto the full Markets v2 spec):
- `data_engine/` — multi-vendor ingestion, symbol normalization, corporate actions (Track 2 [Backend] #14).
- `technical/`, `screeners/`, `watchlists/`, `alerts/` — the analysis/scanning layer (Track 2 [Backend] #15).
- `quant_lab/` — Strategy Library + Alpha Factory + Factor Research (Track 2 [Backend] #16).
- `prediction/` — probabilistic forecasting, never point predictions (Track 2 [AI/LLM Infrastructure] #15).
- `trading_intelligence/`, `portfolio/`, `risk/` — trade planning, execution-*aware* not execution (Track 2 [Backend] #17).
- `intelligence/`, `knowledge_graph/`, `fundamentals/` — the Market Knowledge Engine (Track 2 [AI/LLM Infrastructure] #16).
- `learning/`, `research_institute/` — the governed continuous-learning/research loop (Track 2 [AI/LLM Infrastructure] #17, [Backend] #12 Market Research Institute).
- `digital_twin/`, `market_memory/`, `replay/` — the Market Brain / Market Digital Twin (Track 2 [AI/LLM Infrastructure] #18).
- `calendar/`, `api/` — market session/holiday calendars and the external API surface.

**Canonical decision (Track 0):** thin orchestration layer over `models/senti_ml/markets/`, extending it — not a rewrite. Build order matters: `data_engine/` first (everything depends on clean data), then `technical/`/`quant_lab/`, then `prediction/`/`trading_intelligence/`, then `digital_twin/`/`research_institute/` last (longest-horizon). Meta-capabilities — data freshness, provenance, regime awareness, explainability, governance — are the foundation; bake them into every subfolder from day one.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #14-20 and [AI/LLM Infrastructure] #15-18.

**Do not build here:** Raw market data ingestion (→ extend `models/senti_ml/markets/`, don't parallel it), Senti Research's market-research topic tracking (→ `research/markets/`, a different concern — company/economic/competitor research, not price data).
