"""
memory_bridge/ - per the brain/shujaa/ architecture: "Interface between
Shujaa's cognitive processes and the platform's memory systems (episodic,
semantic, procedural, organizational, personal, tenant memory, etc.),
abstracting storage implementations."

Two real, already-built backends exist, and they are NOT the same system
wearing different names - checked directly rather than assumed identical:

  - Semantic memory: ml_workers/embedding_worker.py, Qdrant-backed vector
    search over past query/response pairs. Keyed on `user_hash` - a
    CUSTOMER identity (personal_tier/business_tier end users, the `users`
    table).
  - Personal memory: the `personal_agent_memory` Postgres table
    (migrations/20250101000020_senti_control_center.sql). Keyed on
    `user_id` referencing `team_members(user_id)` - a STAFF identity (the
    internal "Personal Work Agent" concept, same tree as MyDay/daily
    briefings). Structured preference/pattern/routine/correction key-value
    facts, not vector search.

Deliberately NOT force-unified into one fake-generic interface - that would
hide a real distinction (different identity spaces, different retrieval
semantics: similarity search vs. exact key lookup) behind an abstraction
that doesn't actually fit both. Two clear, honestly-separate APIs in the
same module instead, matching the "semantic" / "personal" split the
brain/shujaa/ spec itself names.
"""
import os
from dataclasses import dataclass
from typing import Any, Optional

import asyncpg
import httpx

EMBEDDING_WORKER_URL = os.getenv("EMBEDDING_WORKER_URL", "http://localhost:8101")
DATABASE_URL          = os.getenv("DATABASE_URL", "")


class MemoryBridgeError(Exception):
    pass


# ═══════════════════════════════════════════════════════════════
# SEMANTIC MEMORY (embedding_worker / Qdrant, customer user_hash)
# ═══════════════════════════════════════════════════════════════

@dataclass
class SemanticResult:
    query:     str
    response:  str
    intent:    str
    score:     float
    timestamp: str


async def semantic_store(
    user_hash: str,
    text:      str,
    response:  str,
    intent:    Optional[str] = None,
    timeout_secs: float = 10.0,
    worker_url: Optional[str] = None,
) -> bool:
    """Matches embedding_worker.py's EmbeddingRequest(operation="store")
    shape exactly. Returns False (not an exception) if embedding_worker
    itself reports stored=False - that's its documented behavior when
    Qdrant isn't reachable (see embedding_worker.py's _store: "Qdrant not
    available — skipping store"), a real degraded-but-not-fatal state,
    not an error this client should mask as one."""
    base = (worker_url or EMBEDDING_WORKER_URL).rstrip("/")
    payload = {
        "text": text, "operation": "store", "user_hash": user_hash,
        "intent": intent, "response": response,
    }
    data = await _post_embed(base, payload, timeout_secs)
    return bool(data.get("stored", False))


async def semantic_search(
    user_hash: str,
    text:      str,
    top_k:     int = 3,
    timeout_secs: float = 10.0,
    worker_url: Optional[str] = None,
) -> list[SemanticResult]:
    """Matches embedding_worker.py's EmbeddingRequest(operation="search")
    shape exactly. Returns an empty list (not an exception) if nothing
    matches or Qdrant isn't reachable, mirroring embedding_worker's own
    behavior - an empty memory is a normal state for cognitive code to
    handle, not a failure."""
    base = (worker_url or EMBEDDING_WORKER_URL).rstrip("/")
    payload = {"text": text, "operation": "search", "user_hash": user_hash, "top_k": top_k}
    data = await _post_embed(base, payload, timeout_secs)
    return [
        SemanticResult(
            query=r.get("query", ""), response=r.get("response", ""),
            intent=r.get("intent", ""), score=r.get("score", 0.0),
            timestamp=r.get("timestamp", ""),
        )
        for r in data.get("results", [])
    ]


async def _post_embed(base_url: str, payload: dict, timeout_secs: float) -> dict:
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            r = await client.post(f"{base_url}/embed", json=payload)
            r.raise_for_status()
            return r.json()
    except httpx.TimeoutException as e:
        raise MemoryBridgeError(f"embedding_worker timeout after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise MemoryBridgeError(f"embedding_worker returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise MemoryBridgeError(f"embedding_worker connection error: {e}") from e


# ═══════════════════════════════════════════════════════════════
# PERSONAL MEMORY (personal_agent_memory table, staff user_id)
# ═══════════════════════════════════════════════════════════════

_pool: Optional[asyncpg.Pool] = None


async def _get_pool() -> asyncpg.Pool:
    global _pool
    if _pool is None:
        if not DATABASE_URL:
            raise MemoryBridgeError(
                "DATABASE_URL not set - personal_* functions need a real "
                "Postgres connection (personal_agent_memory table), unlike "
                "semantic_* functions above which go through embedding_worker's HTTP API."
            )
        _pool = await asyncpg.create_pool(DATABASE_URL, min_size=1, max_size=5)
    return _pool


VALID_MEMORY_TYPES = {"preference", "pattern", "routine", "correction"}


async def personal_remember(
    user_id:     str,
    memory_type: str,
    key:         str,
    value:       Any,
    confidence:  float = 70.0,
) -> None:
    """Upserts one fact into personal_agent_memory - matches its
    UNIQUE(user_id, memory_type, key) constraint with ON CONFLICT DO
    UPDATE, so calling this again for the same (user, type, key) revises
    the existing fact rather than erroring or duplicating."""
    if memory_type not in VALID_MEMORY_TYPES:
        raise MemoryBridgeError(
            f"memory_type '{memory_type}' not one of {sorted(VALID_MEMORY_TYPES)} "
            f"(per personal_agent_memory's schema comment)."
        )
    import json
    pool = await _get_pool()
    async with pool.acquire() as conn:
        await conn.execute(
            """
            INSERT INTO personal_agent_memory (user_id, memory_type, key, value, confidence)
            VALUES ($1, $2, $3, $4::jsonb, $5)
            ON CONFLICT (user_id, memory_type, key)
            DO UPDATE SET value = EXCLUDED.value, confidence = EXCLUDED.confidence, learned_at = NOW()
            """,
            user_id, memory_type, key, json.dumps(value), confidence,
        )


async def personal_recall(user_id: str, memory_type: Optional[str] = None) -> list[dict]:
    """Lists remembered facts for a staff member, optionally filtered to
    one memory_type. Returns plain dicts (not a dataclass) since `value`
    is arbitrary JSONB - forcing a fixed shape on it would misrepresent
    what's actually stored."""
    pool = await _get_pool()
    async with pool.acquire() as conn:
        if memory_type:
            rows = await conn.fetch(
                "SELECT memory_type, key, value, confidence, learned_at "
                "FROM personal_agent_memory WHERE user_id = $1 AND memory_type = $2 "
                "ORDER BY learned_at DESC",
                user_id, memory_type,
            )
        else:
            rows = await conn.fetch(
                "SELECT memory_type, key, value, confidence, learned_at "
                "FROM personal_agent_memory WHERE user_id = $1 "
                "ORDER BY learned_at DESC",
                user_id,
            )
    import json
    return [
        {
            "memory_type": r["memory_type"], "key": r["key"],
            "value": json.loads(r["value"]) if isinstance(r["value"], str) else r["value"],
            "confidence": float(r["confidence"]), "learned_at": r["learned_at"].isoformat(),
        }
        for r in rows
    ]


# ═══════════════════════════════════════════════════════════════
# ORGANIZATIONAL MEMORY (core/api/src/company_memory.rs, real - task #95)
# ═══════════════════════════════════════════════════════════════
# A third, honestly-separate API alongside semantic/personal above -
# same rule: Company Memory (organizational decisions/incidents/policy
# changes linked to people/systems/outcomes) is queried through core/api's
# real Claims-gated /api/v2/company-memory/* routes, not through
# embedding_worker or Postgres directly. Real endpoint names verified
# against memory/organizational/organizational_memory_client.py's
# REAL_ENDPOINTS mirror (Layer 12) - this is that mirror's actual client
# implementation, not a duplicate catalog.

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


async def organizational_list_entities(
    auth_token: str, timeout_secs: float = 15.0,
) -> list[dict]:
    """GET /api/v2/company-memory - real Claims-gated tenant scoping per
    memory/policies/memory_access_policy.py's real, already-verified
    access mechanism (no separate policy engine needed here)."""
    return await _call_core_api("GET", "/api/v2/company-memory", None, auth_token, timeout_secs)


async def organizational_link_decision(
    decision_id: str, link_payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    """POST /api/v2/company-memory/decisions/:id/link"""
    return await _call_core_api(
        "POST", f"/api/v2/company-memory/decisions/{decision_id}/link",
        link_payload, auth_token, timeout_secs,
    )


async def organizational_link_knowledge_article(
    article_id: str, link_payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    """POST /api/v2/company-memory/articles/:id/link"""
    return await _call_core_api(
        "POST", f"/api/v2/company-memory/articles/{article_id}/link",
        link_payload, auth_token, timeout_secs,
    )


async def _call_core_api(
    method: str, path: str, payload: Optional[dict], auth_token: str, timeout_secs: float,
) -> Any:
    """Same shape as planning/__init__.py's and world_model/__init__.py's
    own _call_core_api/_call - a third copy rather than a shared import
    because brain/shujaa/ modules are flat siblings with no shared base
    module for this (see world_model/__init__.py's own sys.path-bridge
    comment on why root-level sharing isn't free either); duplicating ~15
    lines of httpx error handling three times is the accepted cost of
    that convention, not an oversight."""
    url = f"{CORE_API_URL.rstrip('/')}{path}"
    headers = {"Authorization": f"Bearer {auth_token}"}
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            if method == "GET":
                r = await client.get(url, headers=headers)
            else:
                r = await client.post(url, json=payload or {}, headers=headers)
            r.raise_for_status()
            return r.json()
    except httpx.TimeoutException as e:
        raise MemoryBridgeError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise MemoryBridgeError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise MemoryBridgeError(f"core/api {method} {path} connection error: {e}") from e


async def close() -> None:
    """Call on shutdown - closes the asyncpg pool if one was ever opened.
    Safe to call even if personal_* functions were never used (no pool to close)."""
    global _pool
    if _pool is not None:
        await _pool.close()
        _pool = None
