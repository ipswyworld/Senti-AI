# CHARTER: knowledge/

**Scope:** The knowledge representation/retrieval substrate — four sibling "\*-Augmented Generation" pipelines (RAG, KAG, CAG, DAG, see below) plus multi-media ingestion. This is infrastructure other modules build on, not a product surface itself.

**Existing sub-structure** (fully empty, no implementation yet):
- `rag/{chunker, embedder, indexer, parser, retriever}/` — **R**etrieval-**A**ugmented **G**eneration: grounds generation in unstructured documents via semantic search.
- `kag/{knowledge_graph, ontology, regulation_graph, traversal_engine}/` and `graph/` — **K**nowledge-**A**ugmented **G**eneration: grounds generation in the entity/relationship graph and ontology/traversal, not just flat text. Feeds `world_model/`'s entity/relationship graph (Track 2 [AI/LLM Infrastructure] #1) and `intelligence/knowledge_graph/`. Track 2 #2 names `intelligence/knowledge_graph/` and `knowledge/{kag,cag,graph}/` together as one foundational epic — companion pieces, not competitors.
- `cag/{company_profiles, embeddings_cache, exchange_rates, market_summaries, tax_rules, ttl_manager}/` — **C**ache-**A**ugmented **G**eneration: grounds generation in cached/precomputed context for fast lookups without a live retrieval round-trip.
- `dag/{budget_queries, compute_engine, market_feed_queries, portfolio_queries, transaction_queries}/` — **D**ata-**A**ugmented **G**eneration (corrected: not "directed acyclic graph" — it's the fourth sibling in the same `rag`/`kag`/`cag`/`dag` naming family). Grounds generation in live, structured, computed data — budget/portfolio/transaction/market-feed query results pulled at generation time — distinct from `fee/`'s numeric formula engines (this is the retrieval-and-injection layer that would call into `fee/`'s compute engines and hand the *result* to the model as grounding context, not a second formula engine).
- `ingestion/{apis, audio, data_pipeline, databases, documents, emails, images, spreadsheets, videos, websites}/` — only OCR (partial) exists anywhere in the codebase today (Track 2 [Data/Analytics] #3).
- `chunking/`, `citations/`, `cleaners/`, `crawlers/`, `embeddings/`, `extractors/`, `indexing/`, `parsers/`, `provenance/`, `ranking/`, `retrieval/`, `synchronization/` — shared pipeline stages the above compose from.

**Canonical decision:** `knowledge/` = raw retrieval/representation substrate. `world_model/` = the entity/relationship graph product built from it. `intelligence/knowledge_graph/` = domain-specific ontology/taxonomy on top of that. Three layers, one direction of dependency (knowledge → world_model → intelligence), not three competing implementations.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #2 (foundational, **HIGH**), [Data/Analytics] #3 (ingestion pipelines, **MEDIUM**).

**Do not build here:** The entity/relationship graph product surface (→ `world_model/`), domain-specific superpack knowledge corpora (→ `intelligence/domain_intelligence/<domain>/`), Company Memory (→ `memory/` root, built on top of this substrate, not part of it).
