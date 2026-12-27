"""Thin writer over the EXISTING ontology tables (no new tables).

Schema (migrations/20250101000028_knowledge_graph_first_slice.sql):

  kg_entities(entity_id, tenant_id, entity_type, name, canonical_key, properties JSONB,
              source, confidence, created_at, updated_at)
      UNIQUE (tenant_id, entity_type, canonical_key) WHERE canonical_key IS NOT NULL
  kg_relationships(relationship_id, tenant_id, from_entity_id, to_entity_id,
                   relationship_type, properties JSONB, source, confidence, created_at)
      -- NO unique constraint: relationship idempotency is enforced here (existence check
         under a per-tenant advisory lock), not by the database.

Entity types are lowercase snake_case to match the world_model vocabulary
(`account`, `transaction`, ...): customer, supplier, invoice, bill, payment, account, credit_note.

All functions take a psycopg (v3) cursor inside an open transaction. Call
`begin_tenant_tx` first: it sets `app.tenant_id` (so the tenant_isolation RLS
policy admits the rows when running as app_user) and takes a transaction-scoped
advisory lock so two concurrent imports for one tenant cannot double-insert
relationships.
"""
from __future__ import annotations

import json
from dataclasses import dataclass
from typing import Any, Optional
from uuid import UUID

CREATED, UPDATED, UNCHANGED = "created", "updated", "unchanged"


def begin_tenant_tx(cur, tenant_id: str) -> None:
    if not tenant_id or not tenant_id.strip():
        raise ValueError("tenant_id is required")
    cur.execute("SELECT set_config('app.tenant_id', %s, true)", (tenant_id,))
    cur.execute("SELECT pg_advisory_xact_lock(hashtext(%s))", ("kg_import:" + tenant_id,))


@dataclass
class Found:
    entity_id: UUID
    canonical_key: str
    name: str
    properties: dict


@dataclass
class EntityRef:
    entity_id: UUID
    entity_type: str
    canonical_key: str
    outcome: str


class OntologyWriter:
    def __init__(self, cur, tenant_id: str, source: str):
        self.cur = cur
        self.tenant_id = tenant_id
        self.source = source
        self.written: set[UUID] = set()

    # -- entities ---------------------------------------------------------
    def find_entity(self, entity_type: str, canonical_key: str) -> Optional[UUID]:
        self.cur.execute(
            "SELECT entity_id FROM kg_entities WHERE tenant_id=%s AND entity_type=%s AND canonical_key=%s",
            (self.tenant_id, entity_type, canonical_key),
        )
        row = self.cur.fetchone()
        return row[0] if row else None

    def get_entity(self, entity_type: str, canonical_key: str) -> Optional[Found]:
        self.cur.execute(
            "SELECT entity_id, canonical_key, name, properties FROM kg_entities "
            "WHERE tenant_id=%s AND entity_type=%s AND canonical_key=%s",
            (self.tenant_id, entity_type, canonical_key),
        )
        r = self.cur.fetchone()
        return Found(*r) if r else None

    def find_by_property(self, entity_type: str, prop: str, value: str) -> list[Found]:
        self.cur.execute(
            "SELECT entity_id, canonical_key, name, properties FROM kg_entities "
            "WHERE tenant_id=%s AND entity_type=%s AND properties->>%s = %s",
            (self.tenant_id, entity_type, prop, value),
        )
        return [Found(*r) for r in self.cur.fetchall()]

    def upsert_entity(self, entity_type: str, canonical_key: str, name: str,
                      properties: dict[str, Any], confidence: float = 1.0) -> EntityRef:
        """Insert, or update in place when name/properties changed; otherwise leave the row untouched."""
        props_json = json.dumps(properties, sort_keys=True, default=str)
        self.cur.execute(
            "SELECT entity_id, name, properties FROM kg_entities "
            "WHERE tenant_id=%s AND entity_type=%s AND canonical_key=%s FOR UPDATE",
            (self.tenant_id, entity_type, canonical_key),
        )
        row = self.cur.fetchone()
        if row is None:
            self.cur.execute(
                "INSERT INTO kg_entities (tenant_id, entity_type, name, canonical_key, properties, source, confidence) "
                "VALUES (%s,%s,%s,%s,%s::jsonb,%s,%s) RETURNING entity_id",
                (self.tenant_id, entity_type, name, canonical_key, props_json, self.source, confidence),
            )
            new_id = self.cur.fetchone()[0]
            self.written.add(new_id)
            return EntityRef(new_id, entity_type, canonical_key, CREATED)
        entity_id, old_name, old_props = row
        self.written.add(entity_id)
        if old_name == name and json.dumps(old_props, sort_keys=True, default=str) == props_json:
            return EntityRef(entity_id, entity_type, canonical_key, UNCHANGED)
        self.cur.execute(
            "UPDATE kg_entities SET name=%s, properties=%s::jsonb, source=%s, confidence=%s, updated_at=NOW() "
            "WHERE tenant_id=%s AND entity_id=%s",
            (name, props_json, self.source, confidence, self.tenant_id, entity_id),
        )
        return EntityRef(entity_id, entity_type, canonical_key, UPDATED)

    def one_to_one_name_matches(self, entity_type: str, source: str) -> list[tuple[UUID, UUID]]:
        """(entity from `source`, entity from elsewhere) pairs whose `name_norm` is shared by exactly one of each."""
        self.cur.execute(
            "WITH e AS (SELECT entity_id, properties->>'name_norm' AS n, (source IS NOT DISTINCT FROM %s) AS ours "
            "             FROM kg_entities WHERE tenant_id=%s AND entity_type=%s "
            "              AND COALESCE(properties->>'name_norm','') <> '' AND NOT (properties ? 'source_deleted')) "
            "SELECT (array_agg(entity_id) FILTER (WHERE ours))[1], (array_agg(entity_id) FILTER (WHERE NOT ours))[1] "
            "  FROM e GROUP BY n HAVING count(*) FILTER (WHERE ours) = 1 AND count(*) FILTER (WHERE NOT ours) = 1",
            (source, self.tenant_id, entity_type),
        )
        return [(a, b) for a, b in self.cur.fetchall()]

    def mark_source_deleted(self, source: str) -> int:
        """Flag this source's entities that this run did not write. Only for a run that wrote ALL of the source."""
        self.cur.execute(
            "UPDATE kg_entities SET properties = properties || '{\"source_deleted\": true}'::jsonb, updated_at = NOW() "
            "WHERE tenant_id=%s AND source=%s AND NOT (entity_id = ANY(%s)) AND NOT (properties ? 'source_deleted')",
            (self.tenant_id, source, list(self.written)),
        )
        return self.cur.rowcount

    # -- relationships ----------------------------------------------------
    def ensure_relationship(self, from_id: UUID, to_id: UUID, relationship_type: str,
                            properties: Optional[dict[str, Any]] = None) -> bool:
        """Create (from, type, to) if absent. Returns True if created, False if it already existed."""
        self.cur.execute(
            "SELECT 1 FROM kg_relationships WHERE tenant_id=%s AND from_entity_id=%s AND to_entity_id=%s "
            "AND relationship_type=%s LIMIT 1",
            (self.tenant_id, from_id, to_id, relationship_type),
        )
        if self.cur.fetchone():
            return False
        self.cur.execute(
            "INSERT INTO kg_relationships (tenant_id, from_entity_id, to_entity_id, relationship_type, properties, source) "
            "VALUES (%s,%s,%s,%s,%s::jsonb,%s)",
            (self.tenant_id, from_id, to_id, relationship_type,
             json.dumps(properties or {}, sort_keys=True, default=str), self.source),
        )
        return True
