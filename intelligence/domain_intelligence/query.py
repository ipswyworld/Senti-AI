# intelligence/domain_intelligence/query.py
#
# Track 2 Wave 3.17: shared query logic over any domain's KNOWLEDGE_BASE
# dict — one small module instead of duplicating keyword search across
# each of the 51 domain folders as they each get built out.

from typing import Optional


def get_topic(knowledge_base: dict, topic_key: str) -> Optional[dict]:
    return knowledge_base.get(topic_key)


def search(knowledge_base: dict, query: str, limit: int = 5) -> list[dict]:
    """
    Simple relevance search: a topic matches if the query text appears in
    its key, name, description, or any edge-case entry. Not a real
    semantic/vector search (that's Data/Analytics #3's knowledge ingestion
    pipelines, which don't exist yet) — a first slice, matching how
    universal_search.py's ILIKE-based cross-source search is also a first
    slice, not a dedicated search engine.
    """
    query_lower = query.lower()
    results = []
    for key, topic in knowledge_base.items():
        haystack = " ".join([
            key,
            topic.get("name", ""),
            topic.get("description", ""),
            " ".join(topic.get("common_edge_cases", [])),
        ]).lower()
        if query_lower in haystack:
            results.append({"topic_key": key, **topic})
        if len(results) >= limit:
            break
    return results


def load_domain(domain: str) -> dict:
    """
    Load a domain's KNOWLEDGE_BASE by name (e.g. "taxation", "banking").
    Raises ImportError with a clear message if the domain hasn't been
    built out yet — of the 51 scaffolded domain folders, only a handful
    have real content so far (this Superpacks first slice); the rest are
    still empty, and should fail loudly here rather than silently
    returning nothing.
    """
    import importlib
    module = importlib.import_module(f"intelligence.domain_intelligence.{domain}.knowledge_base")
    return module.KNOWLEDGE_BASE
