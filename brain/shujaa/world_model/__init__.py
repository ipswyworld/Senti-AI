"""
world_model/ - per the brain/shujaa/ architecture: "Internal representation
of entities, relationships, concepts, organizations, markets, financial
systems, and their interactions. Provides structured understanding beyond
retrieved documents."

core/api/src/knowledge_graph.rs already exists and its own header comment
states this exact intent: "meant as the shared substrate World Model/
Company Memory/Sentinel's graph engine/Superpacks build their specialized
views on top of later, rather than each inventing a separate graph store."
This module IS that later - a thin wrapper around the real
/api/v2/kg/* routes (create_entity, get_entity, get_neighbors,
create_relationship, find_path), backed by real kg_entities/
kg_relationships Postgres tables. No graph logic is reimplemented here;
entity dedup-by-canonical-key, path-finding (bounded-depth BFS, hard
capped at 8 regardless of what's requested), and storage all stay in Rust.

Same auth pattern as planning/: /api/v2/kg/* routes require a Claims-
bearing JWT, so every function below takes an auth_token parameter rather
than inventing a service-to-service auth mechanism.
"""
import os
from dataclasses import dataclass, field
from typing import Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class WorldModelError(Exception):
    pass


@dataclass
class Entity:
    entity_id:     str
    entity_type:   str
    name:          str
    canonical_key: Optional[str] = None
    properties:    dict = field(default_factory=dict)
    source:        Optional[str] = None
    confidence:    float = 1.0


@dataclass
class Relationship:
    relationship_id:  str
    from_entity_id:   str
    to_entity_id:     str
    relationship_type: str
    properties:        dict = field(default_factory=dict)
    source:            Optional[str] = None
    confidence:        float = 1.0


async def create_entity(
    entity_type:   str,
    name:          str,
    canonical_key: Optional[str] = None,
    properties:    Optional[dict] = None,
    source:        Optional[str] = None,
    confidence:    Optional[float] = None,
    *,
    auth_token:    str,
    timeout_secs:  float = 15.0,
) -> Entity:
    """Matches knowledge_graph.rs's CreateEntityPayload exactly. Rust
    dedups by (tenant_id, entity_type, canonical_key) - calling this again
    with the same canonical_key returns the existing entity rather than
    creating a duplicate, so callers don't need to check-then-create."""
    payload = {
        "entity_type": entity_type, "name": name, "canonical_key": canonical_key,
        "properties": properties, "source": source, "confidence": confidence,
    }
    data = await _call("POST", "/api/v2/kg/entities", payload, auth_token, timeout_secs)
    return _entity_from_dict(data)


async def get_entity(entity_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> Entity:
    data = await _call("GET", f"/api/v2/kg/entities/{entity_id}", None, auth_token, timeout_secs)
    return _entity_from_dict(data)


async def get_neighbors(
    entity_id:         str,
    relationship_type: Optional[str] = None,
    *,
    auth_token:   str,
    timeout_secs: float = 15.0,
) -> list[dict]:
    """Returns whatever shape Rust's NeighborResult serializes to,
    unmodified - not re-typed into a dataclass here since that shape
    wasn't independently confirmed field-by-field the way Entity/
    Relationship were, and passing through the raw dict is more honest
    than guessing at a schema."""
    path = f"/api/v2/kg/entities/{entity_id}/neighbors"
    params = {"relationship_type": relationship_type} if relationship_type else None
    return await _call("GET", path, params, auth_token, timeout_secs, as_query=True)


async def create_relationship(
    from_entity_id:    str,
    to_entity_id:       str,
    relationship_type:  str,
    properties:          Optional[dict] = None,
    source:              Optional[str] = None,
    confidence:          Optional[float] = None,
    *,
    auth_token:   str,
    timeout_secs: float = 15.0,
) -> Relationship:
    payload = {
        "from_entity_id": from_entity_id, "to_entity_id": to_entity_id,
        "relationship_type": relationship_type, "properties": properties,
        "source": source, "confidence": confidence,
    }
    data = await _call("POST", "/api/v2/kg/relationships", payload, auth_token, timeout_secs)
    return Relationship(
        relationship_id=data["relationship_id"], from_entity_id=data["from_entity_id"],
        to_entity_id=data["to_entity_id"], relationship_type=data["relationship_type"],
        properties=data.get("properties", {}), source=data.get("source"),
        confidence=data.get("confidence", 1.0),
    )


async def find_path(
    from_id:      str,
    to_id:        str,
    max_depth:    Optional[int] = None,
    *,
    auth_token:   str,
    timeout_secs: float = 15.0,
) -> Optional[list[str]]:
    """Returns None if no path exists within the (server-capped at 8)
    max_depth - not an error, a real "not connected" answer."""
    params = {"max_depth": max_depth} if max_depth else None
    return await _call("GET", f"/api/v2/kg/path/{from_id}/{to_id}", params, auth_token, timeout_secs, as_query=True)


def _entity_from_dict(data: dict) -> Entity:
    return Entity(
        entity_id=data["entity_id"], entity_type=data["entity_type"], name=data["name"],
        canonical_key=data.get("canonical_key"), properties=data.get("properties", {}),
        source=data.get("source"), confidence=data.get("confidence", 1.0),
    )


async def _call(
    method: str, path: str, payload: Optional[dict], auth_token: str,
    timeout_secs: float, as_query: bool = False,
):
    url = f"{CORE_API_URL.rstrip('/')}{path}"
    headers = {"Authorization": f"Bearer {auth_token}"}
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            if method == "GET":
                r = await client.get(url, params=payload or {}, headers=headers)
            else:
                r = await client.post(url, json=payload or {}, headers=headers)
            r.raise_for_status()
            return r.json()
    except httpx.TimeoutException as e:
        raise WorldModelError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise WorldModelError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise WorldModelError(f"core/api {method} {path} connection error: {e}") from e
