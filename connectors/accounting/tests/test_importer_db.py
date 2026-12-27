"""O-2 importer tests against a REAL Postgres (kg_entities / kg_relationships)."""
import json

import psycopg
import pytest

from connectors.accounting import import_export, import_file
from connectors.accounting.importer import ImportReport
from .conftest import DSN
from .helpers import entity, kg_counts, rel_exists

QB_FILES = {
    "accounts": "accounts.csv", "customers": "customers.csv", "suppliers": "vendors.csv",
    "invoices": "invoices.csv", "bills": "bills.csv", "payments": "payments.csv",
    "bill_payments": "bill_payments.csv",
}


def qb_files(qb):
    return {k: qb / v for k, v in QB_FILES.items()}


def sage_files(sage):
    return {
        "accounts": sage / "chart_of_accounts.csv", "customers": sage / "customers.csv",
        "suppliers": sage / "suppliers.csv", "invoices": sage / "invoices.csv",
        "bills": sage / "purchase_invoices.csv", "payments": sage / "payments.csv",
    }


def props(row):
    return row[2] if isinstance(row[2], dict) else json.loads(row[2])


# ----------------------------------------------------------------------------- happy paths

def test_quickbooks_happy_path(conn, tenant, qb):
    rep = import_export(conn, tenant, qb_files(qb))
    assert rep.ok, rep.errors
    assert all(k.dialect == "quickbooks" for k in rep.kinds.values())
    assert rep.kinds["accounts"].skipped_summary_rows == 1      # TOTAL footer
    ents, rels = kg_counts(conn, tenant)
    assert ents == {"account": 9, "customer": 3, "supplier": 3, "invoice": 3, "bill": 3, "payment": 3}
    # payments: 2 receipts + 1 bill payment
    assert rels == {
        "billed_to": 3, "billed_by": 3, "received_from": 2, "paid_to": 1, "settles": 3, "deposited_to": 3,
    }

    # KES thousands separators, "KES " prefix, BOM, dd/mm/yyyy vs ISO all normalised
    inv1 = entity(conn, tenant, "invoice", "number:inv-1001")
    p = props(inv1)
    assert p["total"] == "120000.00" and p["open_balance"] == "0.00" and p["status"] == "paid"
    assert p["date"] == "2026-06-05" and p["due_date"] == "2026-07-05" and p["currency"] == "KES"
    inv2 = props(entity(conn, tenant, "invoice", "number:inv-1002"))
    assert inv2["date"] == "2026-06-10" and inv2["total"] == "45750.50" and inv2["status"] == "open"
    inv3 = props(entity(conn, tenant, "invoice", "number:inv-1003"))
    assert inv3["status"] == "partial" and inv3["open_balance"] == "76750.00"

    # quoted comma in a name survives
    cust = entity(conn, tenant, "customer", "name:kamau & sons traders, ltd")
    assert cust[1] == "Kamau & Sons Traders, Ltd" and props(cust)["kra_pin"] == "P051234567K"
    # accounting-negative "(45,000.00)" and "KES 1,250,300.50"
    assert props(entity(conn, tenant, "account", "code:3100"))["balance"] == "-45000.00"
    bank = props(entity(conn, tenant, "account", "code:1000"))
    assert bank["balance"] == "1250300.50" and bank["account_class"] == "asset"
    assert props(entity(conn, tenant, "account", "code:2000"))["account_class"] == "liability"
    assert props(entity(conn, tenant, "account", "code:4000"))["account_class"] == "revenue"
    assert props(entity(conn, tenant, "account", "code:6100"))["account_class"] == "expense"
    assert props(entity(conn, tenant, "account", "code:3000"))["account_class"] == "equity"


def test_relationships_point_the_right_way(conn, tenant, qb):
    import_export(conn, tenant, qb_files(qb))
    cust = entity(conn, tenant, "customer", "name:kamau & sons traders, ltd")[0]
    inv1 = entity(conn, tenant, "invoice", "number:inv-1001")[0]
    bank = entity(conn, tenant, "account", "code:1000")[0]
    supplier = entity(conn, tenant, "supplier", "name:kenya power (kplc)")[0]
    bill = entity(conn, tenant, "bill", "supplier:name:kenya power (kplc)|number:kplc-0626")[0]
    assert rel_exists(conn, tenant, inv1, "billed_to", cust) == 1
    assert rel_exists(conn, tenant, bill, "billed_by", supplier) == 1

    (pay_id, pay_name, pay_props), = conn.execute(
        "SELECT entity_id, name, properties FROM kg_entities WHERE tenant_id=%s AND entity_type='payment' "
        "AND properties->>'reference'='MPS-QF12ABC'", (tenant,)).fetchall()
    assert rel_exists(conn, tenant, pay_id, "settles", inv1) == 1
    assert rel_exists(conn, tenant, pay_id, "received_from", cust) == 1
    assert rel_exists(conn, tenant, pay_id, "deposited_to", bank) == 1
    assert pay_props["direction"] == "inbound" and pay_props["method"] == "mpesa"
    assert pay_props["amount"] == "120000.00"
    # settles carries the applied amount
    amt = conn.execute("SELECT properties->>'amount_applied' FROM kg_relationships WHERE tenant_id=%s AND from_entity_id=%s "
                       "AND relationship_type='settles'", (tenant, pay_id)).fetchone()[0]
    assert amt == "120000.00"

    (bp_id, bp_props), = conn.execute(
        "SELECT entity_id, properties FROM kg_entities WHERE tenant_id=%s AND entity_type='payment' "
        "AND properties->>'reference'='EFT-2201'", (tenant,)).fetchall()
    assert bp_props["direction"] == "outbound" and bp_props["method"] == "bank"
    assert rel_exists(conn, tenant, bp_id, "settles", bill) == 1
    assert rel_exists(conn, tenant, bp_id, "paid_to", supplier) == 1
    # every relationship endpoint belongs to the same tenant
    assert conn.execute(
        "SELECT count(*) FROM kg_relationships r JOIN kg_entities a ON a.entity_id=r.from_entity_id "
        "JOIN kg_entities b ON b.entity_id=r.to_entity_id WHERE r.tenant_id=%s AND (a.tenant_id<>r.tenant_id OR b.tenant_id<>r.tenant_id)",
        (tenant,)).fetchone()[0] == 0


def test_sage_happy_path(conn, tenant, sage):
    rep = import_export(conn, tenant, sage_files(sage))
    assert rep.ok, rep.errors
    assert all(k.dialect == "sage" for k in rep.kinds.values())
    ents, rels = kg_counts(conn, tenant)
    assert ents == {"account": 7, "customer": 2, "supplier": 2, "invoice": 2, "bill": 1, "payment": 1}
    assert rels == {"billed_to": 2, "billed_by": 1, "received_from": 1, "settles": 1, "deposited_to": 1}
    inv = props(entity(conn, tenant, "invoice", "number:si-00041"))
    assert (inv["net"], inv["tax"], inv["total"], inv["open_balance"]) == ("100000.00", "16000.00", "116000.00", "116000.00")
    assert inv["status"] == "open" and inv["date"] == "2026-06-03"
    paid = props(entity(conn, tenant, "invoice", "number:si-00042"))
    assert paid["status"] == "paid"
    cust = entity(conn, tenant, "customer", "ref:KSM002")
    assert cust[1] == "Kisumu Fresh Foods, Ltd"
    # Sage payment deposited to ledger code 1010, resolved by account code
    pay = conn.execute("SELECT entity_id FROM kg_entities WHERE tenant_id=%s AND entity_type='payment'", (tenant,)).fetchone()[0]
    acct = entity(conn, tenant, "account", "code:1010")[0]
    assert rel_exists(conn, tenant, pay, "deposited_to", acct) == 1
    assert rel_exists(conn, tenant, pay, "settles", entity(conn, tenant, "invoice", "number:si-00042")[0]) == 1


def test_bytes_source_and_cp1252_fallback(conn, tenant):
    data = "Customer\r\nCafé Nairobi Ltd\r\n".encode("cp1252")
    rep = import_file(conn, tenant, "customers", data)
    assert rep.ok
    assert rep.kinds["customers"].warnings and "cp1252" in rep.kinds["customers"].warnings[0]
    assert entity(conn, tenant, "customer", "name:café nairobi ltd")[1] == "Café Nairobi Ltd"


# ----------------------------------------------------------------------------- rejection

def test_bad_rows_rejected_with_reasons_and_good_rows_kept(conn, tenant, qb, bad):
    import_export(conn, tenant, {"customers": qb / "customers.csv"})
    rep = import_file(conn, tenant, "invoices", bad / "invoices_bad.csv")
    k = rep.kinds["invoices"]
    assert k.rows_read == 13 and k.created == 2 and k.rejected == 11
    by_line = {e.line: e.reason for e in rep.errors}
    joined = {line: reason.lower() for line, reason in by_line.items()}

    def reason_for(fragment):
        hits = [r for r in joined.values() if fragment in r]
        assert hits, f"no rejection mentioning {fragment!r}: {joined}"
        return hits

    # 31/02/2026 (no such day) and 03/25/2026 (month 25: dates are day-first, never silently swapped)
    assert sum("invalid calendar date" in r for r in joined.values()) == 2
    reason_for("unparseable amount")                    # 12,34.50 and 1.234,50 (>=2 rows)
    assert sum("unparseable amount" in r for r in joined.values()) == 2
    reason_for("customer 'ghost traders' not found")
    reason_for("estimate")                              # unsupported txn type
    reason_for("duplicate of row at line")              # second INV-2001
    reason_for("open balance exceeds total")
    reason_for("more cells than the header")            # unquoted comma
    reason_for("document number is required")
    reason_for("unknown status")
    # the two good rows are present, everything rejected is absent
    for good in ("inv-2001", "inv-2013"):
        assert entity(conn, tenant, "invoice", f"number:{good}") is not None
    for badkey in ("inv-2002", "inv-2003", "inv-2004", "cm-2005", "inv-2007", "inv-2008", "inv-2010", "inv-2011", "inv-2012"):
        assert entity(conn, tenant, "invoice", f"number:{badkey}") is None, badkey
    ents, rels = kg_counts(conn, tenant)
    assert ents["invoice"] == 2 and rels["billed_to"] == 2
    # errors carry file + values for the report
    assert all(e.file == "invoices_bad.csv" and e.kind == "invoices" and e.line > 1 for e in rep.errors)
    assert not rep.ok
    json.dumps(rep.to_dict())      # report is serialisable


def test_file_level_errors_do_not_write_anything(conn, tenant, bad):
    rep = import_file(conn, tenant, "customers", bad / "customers_bad_header.csv")
    assert not rep.ok
    assert "no recognisable header" in rep.kinds["customers"].file_error
    assert kg_counts(conn, tenant) == ({}, {})
    rep = import_file(conn, tenant, "customers", b"")
    assert "empty" in rep.kinds["customers"].file_error


def test_reference_and_consistency_rejections(conn, tenant, qb):
    import_export(conn, tenant, {"customers": qb / "customers.csv", "accounts": qb / "accounts.csv",
                                 "invoices": qb / "invoices.csv"})
    pay = (
        "Date,Ref No.,Customer,Invoice,Payment Method,Deposit To,Amount\n"
        "01/07/2026,R1,Wanjiru Catering,INV-9999,Cash,Cash at Bank - KCB,100\n"          # unknown invoice
        "01/07/2026,R2,Wanjiru Catering,INV-1002,Cash,No Such Account,100\n"             # unknown account
        "01/07/2026,R3,Wanjiru Catering,INV-1002,Cash,Cash at Bank - KCB,99999999\n"     # exceeds invoice total
        "01/07/2026,R4,Wanjiru Catering,INV-1002,Cash,Cash at Bank - KCB,-5\n"           # negative
        "01/07/2026,R5,Wanjiru Catering,INV-1002,Cash,Cash at Bank - KCB,USD 50\n"       # currency differs from invoice
        "01/07/2026,R6,Nobody Ltd,INV-1002,Cash,Cash at Bank - KCB,100\n"                # unknown customer
        "01/07/2026,R7,Wanjiru Catering,INV-1002,Cash,Cash at Bank - KCB,100\n"          # good
    ).encode()
    rep = import_file(conn, tenant, "payments", pay)
    reasons = {e.values["reference"]: e.reason.lower() for e in rep.errors}
    assert set(reasons) == {"R1", "R2", "R3", "R4", "R5", "R6"}
    assert "invoice 'inv-9999' not found" in reasons["R1"]
    assert "account 'no such account' not found" in reasons["R2"]
    assert "exceeds invoice total" in reasons["R3"]
    assert "greater than zero" in reasons["R4"]
    assert "differs from invoice currency" in reasons["R5"]
    assert "customer 'nobody ltd' not found" in reasons["R6"]
    assert rep.kinds["payments"].created == 1


def test_document_validation_rules(conn, tenant, sage):
    import_export(conn, tenant, {"customers": sage / "customers.csv"})
    inv = (
        "Invoice Number,Customer Ref,Date,Due Date,Net Amount,Tax Amount,Gross Amount,Outstanding\n"
        "A1,MBE001,2026-06-01,2026-05-01,100,16,116,116\n"       # due before date
        "A2,MBE001,2026-06-01,2026-07-01,100,16,120,120\n"       # net+tax != gross
        "A3,MBE001,2026-06-01,2026-07-01,100,16,116,-1\n"        # negative outstanding
        "A4,NOPE,2026-06-01,2026-07-01,100,16,116,116\n"         # unknown customer ref
        "A5,MBE001,2026-06-01,2026-07-01,0,0,0,0\n"              # zero total
        "A6,MBE001,2026-06-01,2026-07-01,100,16,116,116\n"       # good
    ).encode()
    rep = import_file(conn, tenant, "invoices", inv)
    r = {e.values["number"]: e.reason.lower() for e in rep.errors}
    assert "before document date" in r["A1"]
    assert "does not equal net" in r["A2"]
    assert "negative" in r["A3"]
    assert "ref 'nope' not found" in r["A4"]
    assert "greater than zero" in r["A5"]
    assert "A6" not in r and rep.kinds["invoices"].created == 1


def test_invalid_kra_pin_and_account_type_rejected(conn, tenant):
    rep = import_file(conn, tenant, "customers", b"Customer,Tax ID\nGood Ltd,P051234567K\nBad Ltd,12345\n")
    assert rep.kinds["customers"].created == 1 and rep.kinds["customers"].rejected == 1
    assert "invalid kra pin" in rep.errors[0].reason.lower()
    rep = import_file(conn, tenant, "accounts", b"Accnt. #,Account,Type\n1,Petty Cash,Bank\n2,Mystery,Widgets\n")
    assert rep.kinds["accounts"].created == 1
    assert "unknown account type" in rep.errors[0].reason.lower()


def test_unknown_kind_raises_and_nothing_written(conn, tenant, qb):
    with pytest.raises(ValueError):
        import_export(conn, tenant, {"journals": qb / "accounts.csv"})
    with pytest.raises(ValueError):
        import_file(conn, "   ", "customers", b"Customer\nX\n")
    assert kg_counts(conn, tenant) == ({}, {})


# ----------------------------------------------------------------------------- idempotency

def _snapshot(conn, tenant):
    ents = conn.execute("SELECT entity_id, entity_type, canonical_key, name, properties::text, created_at, updated_at "
                        "FROM kg_entities WHERE tenant_id=%s ORDER BY entity_id", (tenant,)).fetchall()
    rels = conn.execute("SELECT relationship_id, from_entity_id, to_entity_id, relationship_type FROM kg_relationships "
                        "WHERE tenant_id=%s ORDER BY relationship_id", (tenant,)).fetchall()
    return ents, rels


def test_reimport_is_idempotent(conn, tenant, qb):
    first = import_export(conn, tenant, qb_files(qb))
    before = _snapshot(conn, tenant)
    assert first.total("created") == 24 and first.relationships_created == 15
    second = import_export(conn, tenant, qb_files(qb))
    third = import_export(conn, tenant, qb_files(qb))
    for rep in (second, third):
        assert rep.ok
        assert rep.total("created") == 0 and rep.total("updated") == 0 and rep.total("unchanged") == 24
        assert rep.relationships_created == 0
        assert rep.total("relationships_existing") == 15
    assert _snapshot(conn, tenant) == before          # same ids, same timestamps: rows were not even touched


def test_reimport_updates_changed_rows_only(conn, tenant, qb):
    import_export(conn, tenant, {"customers": qb / "customers.csv", "invoices": qb / "invoices.csv"})
    changed = (qb / "invoices.csv").read_bytes().replace(b"45,750.50", b"50,000.00")
    rep = import_file(conn, tenant, "invoices", changed)
    k = rep.kinds["invoices"]
    assert (k.created, k.updated, k.unchanged) == (0, 1, 2)
    assert props(entity(conn, tenant, "invoice", "number:inv-1002"))["total"] == "50000.00"
    assert kg_counts(conn, tenant)[0]["invoice"] == 3


def test_split_imports_equal_single_import(conn, tenant_pair, qb):
    a, b = tenant_pair
    import_export(conn, a, qb_files(qb))
    for kind, path in qb_files(qb).items():      # same data, one file per call (dependency order)
        import_file(conn, b, kind, path)
    assert kg_counts(conn, a) == kg_counts(conn, b)


def test_concurrent_imports_do_not_duplicate(conn, _dsn, tenant, qb):
    import threading
    errs = []

    def run():
        c = psycopg.connect(_dsn, autocommit=True)
        try:
            import_export(c, tenant, qb_files(qb))
        except Exception as e:      # pragma: no cover
            errs.append(e)
        finally:
            c.close()

    ts = [threading.Thread(target=run) for _ in range(3)]
    [t.start() for t in ts]
    [t.join() for t in ts]
    assert not errs, errs
    ents, rels = kg_counts(conn, tenant)
    assert sum(ents.values()) == 24 and sum(rels.values()) == 15


# ----------------------------------------------------------------------------- tenant isolation

def test_tenant_isolation(conn, tenant_pair, qb):
    a, b = tenant_pair
    import_export(conn, a, qb_files(qb))
    # tenant B has no customers yet: A's customers must not be visible to B's invoice import
    rep = import_file(conn, b, "invoices", qb / "invoices.csv")
    assert rep.kinds["invoices"].created == 0 and rep.kinds["invoices"].rejected == 3
    assert all("not found" in e.reason for e in rep.errors)
    assert kg_counts(conn, b) == ({}, {})

    # same natural keys can coexist in both tenants, each with its own rows
    import_export(conn, b, qb_files(qb))
    ea, ra = kg_counts(conn, a)
    eb, rb = kg_counts(conn, b)
    assert ea == eb and ra == rb
    ids_a = {r[0] for r in conn.execute("SELECT entity_id FROM kg_entities WHERE tenant_id=%s", (a,)).fetchall()}
    ids_b = {r[0] for r in conn.execute("SELECT entity_id FROM kg_entities WHERE tenant_id=%s", (b,)).fetchall()}
    assert ids_a and ids_b and not (ids_a & ids_b)
    # no relationship crosses tenants
    assert conn.execute(
        "SELECT count(*) FROM kg_relationships r JOIN kg_entities e ON e.entity_id IN (r.from_entity_id, r.to_entity_id) "
        "WHERE r.tenant_id<>e.tenant_id AND r.tenant_id IN (%s,%s)", (a, b)).fetchone()[0] == 0

    # changing tenant A's data leaves B untouched
    changed = (qb / "invoices.csv").read_bytes().replace(b"45,750.50", b"1.00")
    import_file(conn, a, "invoices", changed)
    assert props(entity(conn, b, "invoice", "number:inv-1002"))["total"] == "45750.50"


def _run_as_role(_dsn, role, tenant, files):
    c = psycopg.connect(_dsn, autocommit=True)
    try:
        c.execute(f"SET ROLE {role}")
        return import_export(c, tenant, files)
    finally:
        c.execute("RESET ROLE")
        c.close()


@pytest.mark.xfail(strict=True, raises=psycopg.errors.InsufficientPrivilege, reason=(
    "SCHEMA GAP: kg_entities/kg_relationships have a RESTRICTIVE tenant_isolation policy for app_user but NO "
    "PERMISSIVE policy (unlike canonical_* which got app_user_permissive), and senti_rls_bypass has a policy but no "
    "table GRANT, so only the owner/superuser can use the ontology tables. Needs a migration; not added here. "
    "Flip this test to a plain pass once it lands."))
def test_import_as_app_user_under_rls(conn, _dsn, tenant, qb):
    rep = _run_as_role(_dsn, "app_user", tenant, qb_files(qb))
    assert rep.ok and rep.total("created") == 24


def test_sub_accounts_link_to_their_parent_in_any_order(conn, tenant):
    rep = import_file(conn, tenant, "accounts", b"Account,Type\nExpenses:Rent,Expense\nExpenses,Expense\nExpenses:Rent:Nairobi,Expense\n")
    assert rep.ok and rep.relationships_created == 2
    parent = entity(conn, tenant, "account", "name:expenses")
    rent = entity(conn, tenant, "account", "name:expenses:rent")
    leaf = entity(conn, tenant, "account", "name:expenses:rent:nairobi")
    assert rel_exists(conn, tenant, rent[0], "child_of", parent[0]) == 1
    assert rel_exists(conn, tenant, leaf[0], "child_of", rent[0]) == 1


def test_credit_notes_are_their_own_type_with_positive_amounts(conn, tenant):
    import_file(conn, tenant, "customers", b"Customer\nFIXTURE Kamau Traders\n")
    rep = import_file(conn, tenant, "invoices",
                      b"Date,Transaction Type,Num,Customer,Amount,Open Balance\n"
                      b"01/06/2026,Credit Memo,CM-1,FIXTURE Kamau Traders,\"-2,000.00\",-500.00\n")
    assert rep.ok
    ents, rels = kg_counts(conn, tenant)
    assert ents == {"customer": 1, "credit_note": 1} and rels == {"credited_to": 1}
    note = entity(conn, tenant, "credit_note", "customer:name:fixture kamau traders|number:cm-1")
    assert (note[2]["total"], note[2]["open_balance"], note[2]["direction"]) == ("2000.00", "500.00", "issued")
