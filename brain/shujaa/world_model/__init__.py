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
import sys
import pathlib
import logging
import importlib.util
from dataclasses import dataclass, field
from typing import Optional

import httpx

logger = logging.getLogger("shujaa.world_model")


def _load_root_module(dotted_name: str, relative_path: str):
    """Bridge to the repo-root world_model/ package (Layer 12) - NOT a
    plain sys.path insert. Confirmed by hitting this directly: this file
    (brain/shujaa/world_model/__init__.py) is itself registered in
    sys.modules under the name "world_model" the moment Python starts
    executing it (standard behavior, so circular imports of a package
    from within itself don't infinite-loop). Because the repo-root
    package is ALSO named "world_model", a plain
    `from world_model.entities... import ...` here resolves against
    THIS file (already in sys.modules, mid-init) instead of the
    repo-root one, regardless of sys.path order - a real, reproduced bug
    (ModuleNotFoundError: no module named 'world_model.entities...'),
    not a hypothetical. Fixed by loading the target file directly off
    disk under a distinct sys.modules key ("_root_world_model_entities"
    etc.), sidestepping the name collision entirely rather than trying
    to out-order sys.path against an unwinnable cache-identity problem."""
    repo_root = pathlib.Path(__file__).resolve().parents[3]
    file_path = repo_root / relative_path
    spec = importlib.util.spec_from_file_location(dotted_name, file_path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[dotted_name] = module
    spec.loader.exec_module(module)
    return module


_entity_catalog = _load_root_module("_root_world_model_entity_catalog", "world_model/entities/entity_catalog.py")
_relationship_catalog = _load_root_module("_root_world_model_relationship_catalog", "world_model/relationships/relationship_catalog.py")

CANONICAL_ENTITY_SCHEMAS = _entity_catalog.CANONICAL_ENTITY_SCHEMAS
is_subtype_of = _entity_catalog.is_subtype_of
CANONICAL_RELATIONSHIP_SCHEMAS = _relationship_catalog.CANONICAL_RELATIONSHIP_SCHEMAS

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
    creating a duplicate, so callers don't need to check-then-create.

    Real, local pre-check (Layer 12/13 closure): if entity_type matches
    one of world_model/entities/entity_catalog.py's real, verified
    CANONICAL_ENTITY_SCHEMAS (itself a hand-synced mirror of
    core/api/src/world_model.rs's canonical_entity_schemas()), missing
    required properties raise WorldModelError here instead of spending a
    round trip on a request Rust's own
    /api/v2/world-model/schemas/:entity_type/validate would reject
    anyway. An entity_type outside the mirror is NOT blocked - fail-open,
    same rule entity_catalog.py's own SUBFOLDER_TO_ENTITY_TYPE uses for
    types it doesn't recognize yet. Rust remains the sole source of
    truth; this only saves a wasted call."""
    required = CANONICAL_ENTITY_SCHEMAS.get(entity_type)
    if required:
        have = set((properties or {}).keys())
        missing = [f for f in required if f not in have]
        if missing:
            raise WorldModelError(
                f"entity_type '{entity_type}' is missing required properties {missing} "
                f"per world_model/entities/entity_catalog.py's real schema mirror "
                f"(required: {required})"
            )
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
    """Real, local pre-check mirroring create_entity()'s above - narrower
    in scope, honestly: this function only receives entity IDs, not the
    entity_types of from_entity_id/to_entity_id, so validating the full
    (relationship_type, from_type, to_type) tuple from
    CANONICAL_RELATIONSHIP_SCHEMAS would need two extra get_entity()
    round trips per call - defeating the "save a round trip" point of
    doing this locally at all. What IS checked for free: relationship_type
    itself must appear as the first element of at least one real
    CANONICAL_RELATIONSHIP_SCHEMAS row. Unknown types are not blocked -
    same fail-open rule as create_entity()."""
    if relationship_type and not any(row[0] == relationship_type for row in CANONICAL_RELATIONSHIP_SCHEMAS):
        logger.warning(
            "create_relationship: '%s' is not in relationship_catalog.py's real "
            "CANONICAL_RELATIONSHIP_SCHEMAS mirror (known: %s) - not blocking (fail-open, "
            "same rule as create_entity()), but Rust may still reject it server-side.",
            relationship_type, sorted({row[0] for row in CANONICAL_RELATIONSHIP_SCHEMAS}),
        )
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


def entity_is_subtype_of(child: str, ancestor: str) -> bool:
    """Re-exports entity_catalog.py's real is_subtype_of (same 10-hop-
    bounded walk over the real, verified ENTITY_TYPE_HIERARCHY mirror) so
    callers of this module - cognitive_core/, orchestration/ - don't need
    to know about the repo-root world_model/ package or its sys.path
    bridge above; this is the one place that knowledge lives."""
    return is_subtype_of(child, ancestor)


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
