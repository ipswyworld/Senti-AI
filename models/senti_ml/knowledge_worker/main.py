# senti_ml/knowledge_worker/main.py
# Port: 8302 — Knowledge Worker
#
# Track 2 Wave 3.17: found while building the Superpacks first slice that
# `core::tools::registry` already declares 6 tools pointing at port 8302
# (know.regulation_lookup, know.tax_rate_lookup, know.cbk_circular,
# know.sasra_guideline, know.rag_search, know.kag_query) — and nothing
# has ever listened on port 8302. Not in docker-compose.yml, no Python
# module anywhere implements any of these 6 endpoints. Every call to any
# of these 6 tools would have been a connection-refused error.
#
# This is the missing worker. It backs the two endpoints that now have
# real content behind them (tax_rate via the taxation domain's knowledge
# base; the new domain-lookup endpoint over all 5 Superpack domains built
# in this same pass) with genuine data, and returns a clear, honest
# "not implemented yet, no live source" response for the other 4
# (regulation/cbk_circular/sasra/rag/kag) rather than a silent 404 or a
# timeout, until those actually get built out — those need either a real
# document corpus (RAG/KAG) or a live regulatory-text source (regulation/
# cbk_circular/sasra) that don't exist yet.

import logging
from fastapi import FastAPI, HTTPException
from dotenv import load_dotenv

load_dotenv()

# In the container, PYTHONPATH=/app and intelligence/ is copied to
# /app/intelligence/ (Dockerfile.worker), so this import resolves
# directly. Falls back to a sys.path adjustment for local (non-
# containerized) dev, matching the same try/except pattern already used
# by connectors.ml_integrations.* imports elsewhere in this codebase
# (equity_jenga.py, kcb_buni.py, bank_import/main.py).
try:
    from intelligence.domain_intelligence import query as domain_query
except (ImportError, ModuleNotFoundError):
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
    from intelligence.domain_intelligence import query as domain_query

logger = logging.getLogger("knowledge_worker")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti Knowledge Worker", version="1.0.0")

# Domains with a real, built-out KNOWLEDGE_BASE as of this Superpacks
# first slice. The other 46 of the 51 scaffolded domain_intelligence/
# folders are still empty — calling this endpoint for one of those
# returns a clear 501, not a silent empty result.
AVAILABLE_DOMAINS = {"taxation", "banking", "lending", "compliance", "accounting"}


@app.get("/health")
async def health():
    return {"status": "ok", "service": "Senti Knowledge Worker", "domains_available": sorted(AVAILABLE_DOMAINS)}


@app.get("/know/domain/{domain}")
async def domain_topics(domain: str):
    """List every topic available in one Superpack domain."""
    if domain not in AVAILABLE_DOMAINS:
        raise HTTPException(status_code=501, detail=(
            f"Domain '{domain}' has no built-out knowledge base yet. "
            f"Available: {sorted(AVAILABLE_DOMAINS)}"
        ))
    kb = domain_query.load_domain(domain)
    return {"domain": domain, "topics": list(kb.keys())}


@app.get("/know/domain/{domain}/{topic_key}")
async def domain_topic_detail(domain: str, topic_key: str):
    if domain not in AVAILABLE_DOMAINS:
        raise HTTPException(status_code=501, detail=f"Domain '{domain}' has no built-out knowledge base yet.")
    kb = domain_query.load_domain(domain)
    topic = domain_query.get_topic(kb, topic_key)
    if topic is None:
        raise HTTPException(status_code=404, detail=f"No topic '{topic_key}' in domain '{domain}'. Known: {list(kb.keys())}")
    return {"domain": domain, "topic_key": topic_key, **topic}


@app.get("/know/domain/{domain}/search")
async def domain_search(domain: str, q: str, limit: int = 5):
    if domain not in AVAILABLE_DOMAINS:
        raise HTTPException(status_code=501, detail=f"Domain '{domain}' has no built-out knowledge base yet.")
    kb = domain_query.load_domain(domain)
    return {"domain": domain, "query": q, "results": domain_query.search(kb, q, limit)}


@app.post("/know/domain_lookup")
async def domain_lookup_tool(body: dict):
    """
    POST+JSON-body form of the domain/topic/search endpoints above,
    matching how `core::tools::executor::ToolExecutor::execute_python_tool`
    always calls Python tools (POST with a JSON params body) — the GET
    endpoints above are for direct browsing/testing, this is what
    core::tools::registry's new `superpack.domain_knowledge` tool
    actually calls.
    """
    domain = body.get("domain", "")
    if domain not in AVAILABLE_DOMAINS:
        return {"found": False, "error": f"Domain '{domain}' has no built-out knowledge base yet.", "available_domains": sorted(AVAILABLE_DOMAINS)}

    kb = domain_query.load_domain(domain)
    topic_key = body.get("topic_key")
    query = body.get("query")

    if topic_key:
        topic = domain_query.get_topic(kb, topic_key)
        if topic is None:
            return {"found": False, "known_topics": list(kb.keys())}
        return {"found": True, "domain": domain, "topic_key": topic_key, **topic}

    if query:
        return {"found": True, "domain": domain, "results": domain_query.search(kb, query, body.get("limit", 5))}

    return {"found": True, "domain": domain, "topics": list(kb.keys())}


@app.post("/know/tax_rate")
async def tax_rate_lookup(body: dict):
    """
    Backs the existing `know.tax_rate_lookup` tool registration. Note:
    this returns the *regulatory/conceptual* entry (basis, authority,
    edge cases) from the taxation Superpack, not a live numeric rate —
    the actual current numeric rates/bands are computed by
    `fee::formulas::taxation` (Rust), which is the single source of truth
    for the numbers themselves. This endpoint answers "what governs this
    tax and what should I watch out for," not "what's the current rate."
    """
    topic_key = body.get("tax_type", "").lower()
    kb = domain_query.load_domain("taxation")
    topic = domain_query.get_topic(kb, topic_key)
    if topic is None:
        return {"found": False, "known_tax_types": list(kb.keys())}
    return {"found": True, "tax_type": topic_key, **topic}


def _not_yet_implemented(name: str, needs: str):
    async def handler(body: dict = None):
        raise HTTPException(status_code=501, detail=(
            f"'{name}' has no live data source yet — needs {needs}. "
            f"Registered in core::tools::registry ahead of the implementation "
            f"that backs it; failing clearly here rather than timing out or 404ing silently."
        ))
    return handler


app.post("/know/regulation")(_not_yet_implemented("know.regulation_lookup", "a Kenya Law full-text corpus"))
app.post("/know/cbk_circular")(_not_yet_implemented("know.cbk_circular", "an indexed CBK circulars corpus"))
app.post("/know/sasra")(_not_yet_implemented("know.sasra_guideline", "an indexed SASRA guidelines corpus"))
app.post("/know/rag")(_not_yet_implemented("know.rag_search", "a document embedding + vector search pipeline (Data/Analytics #3, not built yet)"))
app.post("/know/kag")(_not_yet_implemented("know.kag_query", "the Knowledge Graph (Track 2 Wave 1.7's kg_entities/kg_relationships have real data now, but this endpoint isn't wired to query them yet)"))
app.post("/know/precedent")(_not_yet_implemented("know.precedent_lookup", "an indexed Tax Appeals Tribunal precedent corpus"))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8302, log_level="info")
