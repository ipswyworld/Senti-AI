"""Shared fixtures: real Postgres (throwaway test DB), unique tenant per test, cleanup afterwards.

DSN: TEST_DATABASE_URL, default postgres://postgres:test@localhost:5544/senti (already fully migrated).
"""
import os
import uuid
from pathlib import Path

import pytest

psycopg = pytest.importorskip("psycopg")

DSN = os.environ.get("TEST_DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
FIXTURES = Path(__file__).parent / "fixtures"

# child tables first
_CLEANUP = [
    "DELETE FROM kg_relationships WHERE tenant_id = %s",
    "DELETE FROM kg_entities WHERE tenant_id = %s",
    "DELETE FROM bank_statement_lines WHERE tenant_id = %s",
    "DELETE FROM canonical_payments WHERE tenant_id = %s",
    "DELETE FROM canonical_invoices WHERE tenant_id = %s",
    "DELETE FROM canonical_customers WHERE tenant_id = %s",
    "DELETE FROM tenants WHERE tenant_id = %s",
]


@pytest.fixture(scope="session")
def _dsn():
    try:
        with psycopg.connect(DSN, connect_timeout=3) as c:
            c.execute("SELECT 1 FROM kg_entities LIMIT 1")
    except Exception as e:  # pragma: no cover
        pytest.skip(f"test database not reachable/migrated at {DSN}: {e}")
    return DSN


@pytest.fixture
def conn(_dsn):
    c = psycopg.connect(_dsn, autocommit=True)
    yield c
    c.close()


def _make_tenant(conn):
    tid = f"t-{uuid.uuid4()}"
    conn.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, %s)", (tid, f"FIXTURE tenant {tid[:8]}"))
    return tid


def _drop_tenant(conn, tid):
    for sql in _CLEANUP:
        conn.execute(sql, (tid,))


@pytest.fixture
def tenant(conn):
    tid = _make_tenant(conn)
    yield tid
    _drop_tenant(conn, tid)


@pytest.fixture
def tenant_pair(conn):
    a, b = _make_tenant(conn), _make_tenant(conn)
    yield a, b
    _drop_tenant(conn, a)
    _drop_tenant(conn, b)


@pytest.fixture
def qb():
    return FIXTURES / "qb"


@pytest.fixture
def sage():
    return FIXTURES / "sage"


@pytest.fixture
def bad():
    return FIXTURES / "bad"
