"""O-1: projection of already-stored payment / bank rows into the ontology, against a real Postgres.

Source rows are seeded directly into canonical_* / bank_statement_lines (FICTITIOUS fixture data).
"""
import hashlib
import json
from datetime import date

import pytest

from connectors.accounting.importer import import_file
from connectors.ml_integrations.ontology_projection import project_payments_and_bank
from .helpers import entity, kg_counts, rel_exists

SOURCE_TABLES = ["canonical_customers", "canonical_invoices", "canonical_payments", "bank_statement_lines"]


def seed(conn, tenant):
    """2 customers, 2 invoices (each settled by a payment), 3 payments (one M-Pesa receipt, one bank, one with no customer), 3 bank lines."""
    def one(sql, args):
        return conn.execute(sql, args).fetchone()[0]

    c1 = one("INSERT INTO canonical_customers (tenant_id, name, phone, email, tax_number) VALUES (%s,%s,%s,%s,%s) "
             "RETURNING canonical_id", (tenant, "FIXTURE Kamau Traders", "0700000001", "k@fixture.example", "P051234567K"))
    c2 = one("INSERT INTO canonical_customers (tenant_id, name) VALUES (%s,%s) RETURNING canonical_id",
             (tenant, "FIXTURE Wanjiru Catering"))
    i1 = one("INSERT INTO canonical_invoices (tenant_id, customer_id, invoice_number, date, due_date, total, balance, status) "
             "VALUES (%s,%s,'FX-INV-1','2026-06-05','2026-07-05',120000.50,0,'paid') RETURNING canonical_id", (tenant, c1))
    i2 = one("INSERT INTO canonical_invoices (tenant_id, customer_id, invoice_number, date, total, balance, status) "
             "VALUES (%s,%s,'FX-INV-2','2026-06-10',45000,45000,'sent') RETURNING canonical_id", (tenant, c2))
    p1 = one("INSERT INTO canonical_payments (tenant_id, invoice_id, customer_id, amount, date, method, reference, mpesa_receipt, status) "
             "VALUES (%s,%s,%s,120000.50,'2026-06-20','mpesa','QF12ABC345','QF12ABC345','settled') RETURNING canonical_id", (tenant, i1, c1))
    p2 = one("INSERT INTO canonical_payments (tenant_id, invoice_id, customer_id, amount, date, method, reference, status) "
             "VALUES (%s,%s,%s,20000,'2026-06-25','bank','EFT-7781','settled') RETURNING canonical_id", (tenant, i2, c2))
    p3 = one("INSERT INTO canonical_payments (tenant_id, amount, date, method, status) VALUES (%s,500,'2026-06-26','cash','settled') "
             "RETURNING canonical_id", (tenant,))
    l1 = one("INSERT INTO bank_statement_lines (tenant_id, statement_date, amount, reference, description, matched_payment_id, match_confidence) "
             "VALUES (%s,'2026-06-20',120000.50,'QF12ABC345','MPESA FROM 254700000001 JOHN DOE',%s,'exact_reference') RETURNING line_id", (tenant, p1))
    l2 = one("INSERT INTO bank_statement_lines (tenant_id, statement_date, amount, reference, description, match_confidence) "
             "VALUES (%s,'2026-06-27',-3500.25,'CHG-01','Bank charges','unmatched') RETURNING line_id", (tenant,))
    l3 = one("INSERT INTO bank_statement_lines (tenant_id, statement_date, amount, reference, matched_payment_id, match_confidence) "
             "VALUES (%s,'2026-06-25',20000,'EFT-7781',%s,'amount_date') RETURNING line_id", (tenant, p2))
    return dict(c1=c1, c2=c2, i1=i1, i2=i2, p1=p1, p2=p2, p3=p3, l1=l1, l2=l2, l3=l3)


def source_digest(conn, tenant):
    h = hashlib.sha256()
    for t in SOURCE_TABLES:
        pk = {"bank_statement_lines": "line_id"}.get(t, "canonical_id")
        rows = conn.execute(f"SELECT t::text FROM {t} t WHERE tenant_id=%s ORDER BY {pk}", (tenant,)).fetchall()
        h.update(json.dumps(rows).encode())
    return h.hexdigest()


def P(row):
    return row[2] if isinstance(row[2], dict) else json.loads(row[2])


def test_projection_maps_payments_customers_invoices_and_bank_lines(conn, tenant):
    s = seed(conn, tenant)
    rep = project_payments_and_bank(conn, tenant)
    ents, rels = kg_counts(conn, tenant)
    assert ents == {"payment": 3, "customer": 2, "invoice": 2, "transaction": 3}
    assert rels == {"received_from": 2, "settles": 2, "billed_to": 2, "reconciles_with": 2}
    assert rep.created == ents and rep.relationships_created == 8 and not rep.updated

    pay = entity(conn, tenant, "payment", f"canonical_payment:{s['p1']}")
    pp = P(pay)
    assert pp["direction"] == "inbound" and pp["amount"] == "120000.50" and pp["currency"] == "KES"
    assert pp["mpesa_receipt"] == "QF12ABC345" and pp["method"] == "mpesa" and pp["date"] == "2026-06-20"
    assert pp["source_table"] == "canonical_payments" and pp["source_id"] == str(s["p1"])

    cust = entity(conn, tenant, "customer", f"canonical_customer:{s['c1']}")
    inv = entity(conn, tenant, "invoice", f"canonical_invoice:{s['i1']}")
    assert rel_exists(conn, tenant, pay[0], "received_from", cust[0]) == 1
    assert rel_exists(conn, tenant, pay[0], "settles", inv[0]) == 1
    assert rel_exists(conn, tenant, inv[0], "billed_to", cust[0]) == 1
    assert P(inv)["total"] == "120000.50" and P(inv)["status"] == "paid"

    line1 = entity(conn, tenant, "transaction", f"bank_statement_line:{s['l1']}")
    assert rel_exists(conn, tenant, line1[0], "reconciles_with", pay[0]) == 1
    assert P(line1)["direction"] == "credit" and P(line1)["match_confidence"] == "exact_reference"
    line2 = entity(conn, tenant, "transaction", f"bank_statement_line:{s['l2']}")
    assert P(line2)["direction"] == "debit" and P(line2)["amount"] == "-3500.25"
    assert conn.execute("SELECT count(*) FROM kg_relationships WHERE tenant_id=%s AND from_entity_id=%s", (tenant, line2[0])).fetchone()[0] == 0

    # payment with no customer/invoice is still projected, just without those relationships
    p3 = entity(conn, tenant, "payment", f"canonical_payment:{s['p3']}")
    assert conn.execute("SELECT count(*) FROM kg_relationships WHERE tenant_id=%s AND from_entity_id=%s", (tenant, p3[0])).fetchone()[0] == 0


def test_pii_and_free_text_are_not_copied_into_the_graph(conn, tenant):
    seed(conn, tenant)
    project_payments_and_bank(conn, tenant)
    blob = json.dumps([r[0] for r in conn.execute(
        "SELECT properties FROM kg_entities WHERE tenant_id=%s", (tenant,)).fetchall()])
    for secret in ("0700000001", "k@fixture.example", "P051234567K", "254700000001", "JOHN DOE"):
        assert secret not in blob


def test_projection_is_read_only_against_sources(conn, tenant):
    seed(conn, tenant)
    before = source_digest(conn, tenant)
    project_payments_and_bank(conn, tenant)
    project_payments_and_bank(conn, tenant)
    assert source_digest(conn, tenant) == before


def test_projection_is_idempotent(conn, tenant):
    seed(conn, tenant)
    first = project_payments_and_bank(conn, tenant)
    snap = (
        conn.execute("SELECT entity_id, canonical_key, properties::text, updated_at FROM kg_entities WHERE tenant_id=%s ORDER BY entity_id", (tenant,)).fetchall(),
        conn.execute("SELECT relationship_id FROM kg_relationships WHERE tenant_id=%s ORDER BY relationship_id", (tenant,)).fetchall(),
    )
    second = project_payments_and_bank(conn, tenant)
    assert not second.created and not second.updated and second.relationships_created == 0
    assert sum(second.unchanged.values()) == sum(first.created.values()) == 10
    assert second.relationships_existing == first.relationships_created == 8
    assert snap == (
        conn.execute("SELECT entity_id, canonical_key, properties::text, updated_at FROM kg_entities WHERE tenant_id=%s ORDER BY entity_id", (tenant,)).fetchall(),
        conn.execute("SELECT relationship_id FROM kg_relationships WHERE tenant_id=%s ORDER BY relationship_id", (tenant,)).fetchall(),
    )


def test_source_changes_flow_through_on_reprojection(conn, tenant):
    s = seed(conn, tenant)
    project_payments_and_bank(conn, tenant)
    conn.execute("UPDATE canonical_payments SET status='reversed' WHERE canonical_id=%s", (s["p2"],))
    conn.execute("INSERT INTO bank_statement_lines (tenant_id, statement_date, amount, reference) VALUES (%s,'2026-06-30',10,'NEW-1')", (tenant,))
    rep = project_payments_and_bank(conn, tenant)
    assert rep.updated == {"payment": 1} and rep.created == {"transaction": 1}
    assert P(entity(conn, tenant, "payment", f"canonical_payment:{s['p2']}"))["status"] == "reversed"
    assert kg_counts(conn, tenant)[0]["transaction"] == 4


def test_projection_tenant_isolation(conn, tenant_pair):
    a, b = tenant_pair
    sa, sb = seed(conn, a), seed(conn, b)
    project_payments_and_bank(conn, a)
    assert kg_counts(conn, b) == ({}, {})                     # B untouched
    assert kg_counts(conn, a)[0]["payment"] == 3
    project_payments_and_bank(conn, b)
    ids = {t: {r[0] for r in conn.execute("SELECT entity_id FROM kg_entities WHERE tenant_id=%s", (t,)).fetchall()} for t in (a, b)}
    assert ids[a] and ids[b] and not (ids[a] & ids[b])
    assert entity(conn, a, "payment", f"canonical_payment:{sb['p1']}") is None   # B's source id absent from A
    assert conn.execute(
        "SELECT count(*) FROM kg_relationships r JOIN kg_entities e ON e.entity_id IN (r.from_entity_id, r.to_entity_id) "
        "WHERE r.tenant_id<>e.tenant_id AND r.tenant_id IN (%s,%s)", (a, b)).fetchone()[0] == 0


def test_cross_tenant_reference_in_source_is_skipped_not_followed(conn, tenant_pair):
    """A payment whose customer_id belongs to another tenant must not link across tenants."""
    a, b = tenant_pair
    sb = seed(conn, b)
    pa = conn.execute("INSERT INTO canonical_payments (tenant_id, customer_id, amount, date, method, reference) "
                      "VALUES (%s,%s,777,'2026-06-01','bank','XREF') RETURNING canonical_id", (a, sb["c1"])).fetchone()[0]
    rep = project_payments_and_bank(conn, a)
    assert kg_counts(conn, a) == ({"payment": 1}, {})
    assert rep.skipped and str(pa) in rep.skipped[0] and "not found for this tenant" in rep.skipped[0]


def test_empty_tenant_projects_nothing(conn, tenant):
    rep = project_payments_and_bank(conn, tenant)
    assert rep.created == {} and rep.relationships_created == 0
    assert kg_counts(conn, tenant) == ({}, {})


def test_projected_payments_share_relationship_vocabulary_with_csv_import(conn, tenant, qb):
    """O-1 and O-2 emit the same entity/relationship type names, so one graph query covers both sources."""
    from connectors.accounting import import_export
    seed(conn, tenant)
    project_payments_and_bank(conn, tenant)
    import_export(conn, tenant, {"customers": qb / "customers.csv", "invoices": qb / "invoices.csv", "payments": qb / "payments.csv"})
    rels = kg_counts(conn, tenant)[1]
    assert {"received_from", "settles", "billed_to"} <= set(rels)
    types = conn.execute("SELECT DISTINCT entity_type FROM kg_entities WHERE tenant_id=%s ORDER BY 1", (tenant,)).fetchall()
    assert [t[0] for t in types] == ["customer", "invoice", "payment", "transaction"]


def test_treasury_pos_and_payment_links_are_projected_without_payer_details(conn, tenant):
    def one(sql, args):
        return conn.execute(sql, args).fetchone()[0]

    s = seed(conn, tenant)
    acct = one("INSERT INTO treasury_accounts (tenant_id, name, account_type, account_number) VALUES (%s,'FIXTURE Till','mpesa','0099887766') "
               "RETURNING treasury_id", (tenant,))
    tx = one("INSERT INTO treasury_transactions (tenant_id, treasury_id, date, type, amount, counterparty) "
             "VALUES (%s,%s,'2026-06-28','charge',-35,'JANE DOE') RETURNING treasury_tx_id", (tenant, acct))
    term = one("INSERT INTO pos_terminals (tenant_id, name) VALUES (%s,'T1') RETURNING terminal_id", (tenant,))
    sess = one("INSERT INTO pos_sessions (tenant_id, terminal_id, cashier_id) VALUES (%s,%s,'c1') RETURNING session_id", (tenant, term))
    sale = one("INSERT INTO pos_transactions (tenant_id, session_id, terminal_id, receipt_number, customer_id, total) "
               "VALUES (%s,%s,%s,'RCT-1',%s,1160) RETURNING transaction_id", (tenant, sess, term, s["c1"]))
    link = one("INSERT INTO payment_links (tenant_id, link_code, title) VALUES (%s,%s,'FIXTURE') RETURNING link_id", (tenant, f"L-{tenant}"))
    paid, pending = (one("INSERT INTO payment_link_transactions (tenant_id, link_id, amount, payer_name, payer_phone, status) "
                         "VALUES (%s,%s,750,'JOHN PAYER','254700000009',%s) RETURNING txn_id", (tenant, link, st))
                     for st in ("completed", "pending"))
    project_payments_and_bank(conn, tenant)

    account = entity(conn, tenant, "account", f"treasury_account:{acct}")
    moved = entity(conn, tenant, "transaction", f"treasury_transaction:{tx}")
    sold = entity(conn, tenant, "transaction", f"pos_transaction:{sale}")
    assert rel_exists(conn, tenant, moved[0], "posted_to", account[0]) == 1
    assert rel_exists(conn, tenant, sold[0], "sold_to", entity(conn, tenant, "customer", f"canonical_customer:{s['c1']}")[0]) == 1
    assert entity(conn, tenant, "payment", f"payment_link_transaction:{paid}")
    assert entity(conn, tenant, "payment", f"payment_link_transaction:{pending}") is None
    everything = str(conn.execute("SELECT name, properties FROM kg_entities WHERE tenant_id=%s", (tenant,)).fetchall())
    assert not any(private in everything for private in ("0099887766", "JANE DOE", "JOHN PAYER", "254700000009"))


def test_an_imported_customer_with_the_same_name_is_linked_not_merged(conn, tenant):
    s = seed(conn, tenant)
    import_file(conn, tenant, "customers", b"Customer\nfixture  KAMAU traders\n")
    project_payments_and_bank(conn, tenant)
    platform = entity(conn, tenant, "customer", f"canonical_customer:{s['c1']}")
    imported = entity(conn, tenant, "customer", "name:fixture kamau traders")
    assert rel_exists(conn, tenant, platform[0], "same_as", imported[0]) == 1
    assert kg_counts(conn, tenant)[1]["same_as"] == 1


def test_a_deleted_source_row_is_flagged_once_and_kept(conn, tenant):
    s = seed(conn, tenant)
    project_payments_and_bank(conn, tenant)
    conn.execute("DELETE FROM bank_statement_lines WHERE line_id = %s", (s["l2"],))
    assert project_payments_and_bank(conn, tenant).marked_deleted == 1
    assert P(entity(conn, tenant, "transaction", f"bank_statement_line:{s['l2']}"))["source_deleted"] is True
    assert project_payments_and_bank(conn, tenant).marked_deleted == 0
