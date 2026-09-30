"""O-4 FX impact loop. Expected numbers are derived by hand in the comments; DB tests use the throwaway Postgres."""
import json
import os
import uuid
from decimal import Decimal

import pytest

from models.senti_ml.reasoning_engine.fx_impact import compute_fx_impact, shilling_impact

psycopg = pytest.importorskip("psycopg")
DSN = os.environ.get("TEST_DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")


# ---- pure arithmetic ---------------------------------------------------------------------------------------

def test_an_asset_gains_when_the_foreign_currency_strengthens():
    # USD 10,000 x (135 - 129) = 60,000
    assert shilling_impact(Decimal("10000"), Decimal("129"), Decimal("135"), "asset") == Decimal("60000.00")


def test_a_liability_loses_when_the_foreign_currency_strengthens():
    # USD 50,000 x (135 - 129) = 300,000, against the business
    assert shilling_impact(Decimal("50000"), Decimal("129"), Decimal("135"), "liability") == Decimal("-300000.00")


def test_the_signs_flip_when_the_shilling_strengthens():
    # 129 -> 120: delta -9; USD 1,000 asset loses 9,000; USD 1,000 liability gains 9,000
    assert shilling_impact(Decimal("1000"), Decimal("129"), Decimal("120"), "asset") == Decimal("-9000.00")
    assert shilling_impact(Decimal("1000"), Decimal("129"), Decimal("120"), "liability") == Decimal("9000.00")


def test_rounding_is_half_up_to_two_places_and_exact():
    # 333.33 x (129.5 - 129) = 166.665 -> 166.67 (half up), not banker's rounding and not float noise
    assert shilling_impact(Decimal("333.33"), Decimal("129"), Decimal("129.5"), "asset") == Decimal("166.67")


@pytest.mark.parametrize("old,new,side", [(0, 130, "asset"), (130, -1, "asset"), (130, 131, "equity")])
def test_bad_inputs_are_errors_not_zero(old, new, side):
    with pytest.raises(ValueError):
        shilling_impact(Decimal("1"), Decimal(old), Decimal(new), side)


# ---- against the ontology tables ---------------------------------------------------------------------------

@pytest.fixture
def conn():
    try:
        c = psycopg.connect(DSN, autocommit=True, connect_timeout=3)
        c.execute("SELECT 1 FROM kg_entities LIMIT 1")
    except Exception as e:  # pragma: no cover
        pytest.skip(f"test database not reachable: {e}")
    yield c
    c.close()


@pytest.fixture
def tenant(conn):
    tid = f"fx-{uuid.uuid4()}"
    conn.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'FIXTURE fx')", (tid,))
    yield tid
    conn.execute("DELETE FROM kg_relationships WHERE tenant_id = %s", (tid,))
    conn.execute("DELETE FROM kg_entities WHERE tenant_id = %s", (tid,))
    conn.execute("DELETE FROM tenants WHERE tenant_id = %s", (tid,))


def entity(conn, tenant, etype, name, props):
    eid = uuid.uuid4()
    conn.execute(
        "INSERT INTO kg_entities (entity_id, tenant_id, entity_type, name, canonical_key, properties, source, confidence) "
        "VALUES (%s, %s, %s, %s, %s, %s::jsonb, 'fixture', 1.0)",
        (eid, tenant, etype, name, f"{etype}:{eid}", json.dumps(props)))
    return eid


def rel(conn, tenant, a, kind, b):
    conn.execute(
        "INSERT INTO kg_relationships (relationship_id, tenant_id, from_entity_id, to_entity_id, relationship_type, properties, source, confidence) "
        "VALUES (%s, %s, %s, %s, %s, '{}'::jsonb, 'fixture', 1.0)", (uuid.uuid4(), tenant, a, b, kind))


def usd_rate(conn, tenant, rate="129.00"):
    return entity(conn, tenant, "fx_rate", "USD/KES",
                  {"base_currency": "USD", "quote_currency": "KES", "rate": rate, "as_of": "2026-09-30"})


def test_a_loan_and_a_receivable_net_out_hand_checked(conn, tenant):
    fx = usd_rate(conn, tenant)
    loan = entity(conn, tenant, "loan", "Equity USD term loan", {"amount": "50000", "currency": "USD"})
    recv = entity(conn, tenant, "asset", "Acme export receivable", {"amount": "10000", "currency": "USD"})
    rel(conn, tenant, loan, "exposed_to", fx)
    rel(conn, tenant, recv, "exposed_to", fx)

    r = compute_fx_impact(conn, tenant, "USD", "135.00")
    # loan: -(50,000 x 6) = -300,000 ; receivable: +(10,000 x 6) = +60,000 ; net -240,000
    by_name = {e.name: e.impact_kes for e in r.exposures}
    assert by_name == {"Equity USD term loan": Decimal("-300000.00"), "Acme export receivable": Decimal("60000.00")}
    assert r.net_impact_kes == Decimal("-240000.00")
    assert r.pct_move == Decimal("4.65")           # 6 / 129 = 4.651...% -> 4.65
    text = r.explain()
    assert "USD/KES moved 129.00 -> 135.00 (+4.65%)" in text and "-240,000.00" in text


def test_a_business_level_exposure_expands_to_what_it_owns_and_owes(conn, tenant):
    fx = usd_rate(conn, tenant)
    biz = entity(conn, tenant, "business", "Acme Ltd", {"name": "Acme Ltd"})
    stock = entity(conn, tenant, "asset", "USD cash account", {"amount": "2000", "currency": "USD"})
    debt = entity(conn, tenant, "liability", "USD supplier credit", {"amount": "500", "currency": "USD"})
    rel(conn, tenant, biz, "exposed_to", fx)
    rel(conn, tenant, biz, "owns", stock)
    rel(conn, tenant, debt, "liability_of", biz)
    r = compute_fx_impact(conn, tenant, "USD", "130")
    # delta +1: asset +2,000 ; liability -500 ; net +1,500
    assert r.net_impact_kes == Decimal("1500.00")
    assert {e.via for e in r.exposures} == {"owns", "liability_of"}


def test_missing_wrong_currency_and_unpriceable_entities_are_reported_not_guessed(conn, tenant):
    fx = usd_rate(conn, tenant)
    ok = entity(conn, tenant, "asset", "priced", {"amount": "100", "currency": "USD"})
    no_amount = entity(conn, tenant, "asset", "no amount", {"currency": "USD"})
    no_ccy = entity(conn, tenant, "asset", "no currency", {"amount": "100"})
    eur = entity(conn, tenant, "asset", "euro holding", {"amount": "100", "currency": "EUR"})
    inv = entity(conn, tenant, "invoice", "a document", {"amount": "100", "currency": "USD"})
    for e in (ok, no_amount, no_ccy, eur, inv):
        rel(conn, tenant, e, "exposed_to", fx)
    r = compute_fx_impact(conn, tenant, "USD", "130")
    assert [e.name for e in r.exposures] == ["priced"]
    reasons = {s.name: s.reason for s in r.skipped}
    assert "no amount" in reasons["no amount"]
    assert "no currency" in reasons["no currency"]
    assert "EUR" in reasons["euro holding"]
    assert "not an asset or a liability" in reasons["a document"]
    assert "NOT PRICED" in r.explain()


def test_another_tenants_entities_are_never_read(conn, tenant):
    other = f"fx-{uuid.uuid4()}"
    conn.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'FIXTURE other')", (other,))
    try:
        fx = usd_rate(conn, tenant)
        mine = entity(conn, tenant, "asset", "mine", {"amount": "100", "currency": "USD"})
        rel(conn, tenant, mine, "exposed_to", fx)
        other_fx = usd_rate(conn, other)
        theirs = entity(conn, other, "asset", "theirs", {"amount": "999999", "currency": "USD"})
        rel(conn, other, theirs, "exposed_to", other_fx)
        r = compute_fx_impact(conn, tenant, "USD", "130")
        assert [e.name for e in r.exposures] == ["mine"]
    finally:
        conn.execute("DELETE FROM kg_relationships WHERE tenant_id = %s", (other,))
        conn.execute("DELETE FROM kg_entities WHERE tenant_id = %s", (other,))
        conn.execute("DELETE FROM tenants WHERE tenant_id = %s", (other,))


def test_no_fx_rate_entity_is_an_error(conn, tenant):
    with pytest.raises(ValueError, match="no USD/KES fx_rate"):
        compute_fx_impact(conn, tenant, "USD", "130")


def test_a_bad_new_rate_is_an_error(conn, tenant):
    usd_rate(conn, tenant)
    for bad in ("0", "-5", "abc", None):
        with pytest.raises(ValueError):
            compute_fx_impact(conn, tenant, "USD", bad)


def test_an_explicit_old_rate_overrides_the_stored_one(conn, tenant):
    fx = usd_rate(conn, tenant, "129.00")
    a = entity(conn, tenant, "asset", "a", {"amount": "100", "currency": "USD"})
    rel(conn, tenant, a, "exposed_to", fx)
    r = compute_fx_impact(conn, tenant, "USD", "140", old_rate="130")
    assert r.net_impact_kes == Decimal("1000.00")     # 100 x (140 - 130)
