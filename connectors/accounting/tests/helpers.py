"""DB assertion helpers shared by the test modules."""


def kg_counts(conn, tenant_id):
    ents = dict(conn.execute(
        "SELECT entity_type, count(*) FROM kg_entities WHERE tenant_id=%s GROUP BY 1", (tenant_id,)).fetchall())
    rels = dict(conn.execute(
        "SELECT relationship_type, count(*) FROM kg_relationships WHERE tenant_id=%s GROUP BY 1", (tenant_id,)).fetchall())
    return ents, rels


def entity(conn, tenant_id, etype, key):
    r = conn.execute(
        "SELECT entity_id, name, properties FROM kg_entities WHERE tenant_id=%s AND entity_type=%s AND canonical_key=%s",
        (tenant_id, etype, key)).fetchone()
    return r


def rel_exists(conn, tenant_id, from_id, rtype, to_id):
    return conn.execute(
        "SELECT count(*) FROM kg_relationships WHERE tenant_id=%s AND from_entity_id=%s AND relationship_type=%s AND to_entity_id=%s",
        (tenant_id, from_id, rtype, to_id)).fetchone()[0]
