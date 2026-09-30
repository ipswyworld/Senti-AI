"""O-1: project payment / bank data the platform ALREADY stores into the ontology.

Sources (READ-ONLY, SELECT only):
  canonical_payments      (migrations/20250100000011..; incl. mpesa_receipt / external_receipt columns)
  canonical_customers     (counterparty of a payment)
  canonical_invoices      (invoice a payment settles)
  bank_statement_lines    (migrations/20250101000088_bank_statement_matching.sql)

Targets (existing tables, no schema change): kg_entities, kg_relationships.

  canonical_payments row      -> entity  payment      key  canonical_payment:<uuid>
  canonical_customers row     -> entity  customer     key  canonical_customer:<uuid>   (only customers referenced by a payment)
  canonical_invoices row      -> entity  invoice      key  canonical_invoice:<uuid>    (only invoices referenced by a payment)
  bank_statement_lines row    -> entity  transaction  key  bank_statement_line:<uuid>
  payment     -received_from-> customer
  payment     -settles->       invoice
  invoice     -billed_to->     customer
  transaction -reconciles_with-> payment       (only where bank_statement_lines.matched_payment_id is set)

No M-Pesa/Daraja API is called: M-Pesa receipts enter only as the already-stored
`canonical_payments.mpesa_receipt` value. Contact details (phone/email/KRA PIN) and the free-text bank
`description` (which can carry payee names / phone numbers) are deliberately NOT copied into the graph.

Idempotent: keyed upserts; unchanged rows are left untouched; relationships are created once.
Tenant scoped: every SELECT filters on tenant_id, rows referencing another tenant's customer/invoice
are skipped and reported.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from datetime import date
from decimal import Decimal
from typing import Any, Optional

from ..accounting.csv_parse import norm_name
from ..accounting.ontology import CREATED, UPDATED, OntologyWriter, begin_tenant_tx

SOURCE = "ontology_projection:platform_tables"


@dataclass
class ProjectionReport:
    tenant_id: str
    created: dict[str, int] = field(default_factory=dict)
    updated: dict[str, int] = field(default_factory=dict)
    unchanged: dict[str, int] = field(default_factory=dict)
    relationships_created: int = 0
    relationships_existing: int = 0
    skipped: list[str] = field(default_factory=list)

    def _bump(self, bucket: dict[str, int], etype: str) -> None:
        bucket[etype] = bucket.get(etype, 0) + 1

    def count(self, etype: str, outcome: str) -> None:
        self._bump(self.created if outcome == CREATED else self.updated if outcome == UPDATED else self.unchanged, etype)


def _money(x: Any) -> str:
    return f"{Decimal(str(x)).quantize(Decimal('0.01')):f}"


def _iso(d: Optional[date]) -> Optional[str]:
    return d.isoformat() if d else None


def _clean(d: dict[str, Any]) -> dict[str, Any]:
    return {k: v for k, v in d.items() if v is not None}


def project_payments_and_bank(conn, tenant_id: str) -> ProjectionReport:
    """Project one tenant's stored payments and bank statement lines into the ontology (one transaction)."""
    rep = ProjectionReport(tenant_id=tenant_id)
    with conn.transaction():
        with conn.cursor() as cur:
            begin_tenant_tx(cur, tenant_id)
            w = OntologyWriter(cur, tenant_id, SOURCE)

            def rel(a, b, rtype, props=None):
                if w.ensure_relationship(a, b, rtype, props):
                    rep.relationships_created += 1
                else:
                    rep.relationships_existing += 1

            # ---- read source rows (tenant filtered; SELECT only)
            cur.execute("SELECT canonical_id, name, currency FROM canonical_customers WHERE tenant_id = %s", (tenant_id,))
            customers = {r[0]: r for r in cur.fetchall()}
            cur.execute(
                "SELECT canonical_id, invoice_number, date, due_date, total, balance, currency, status, customer_id "
                "FROM canonical_invoices WHERE tenant_id = %s", (tenant_id,))
            invoices = {r[0]: r for r in cur.fetchall()}
            cur.execute(
                "SELECT canonical_id, invoice_id, customer_id, amount, currency, date, method, reference, "
                "mpesa_receipt, external_receipt, status FROM canonical_payments "
                "WHERE tenant_id = %s ORDER BY date, canonical_id", (tenant_id,))
            payments = cur.fetchall()
            cur.execute(
                "SELECT line_id, statement_date, amount, currency, reference, match_confidence, matched_payment_id "
                "FROM bank_statement_lines WHERE tenant_id = %s ORDER BY statement_date, line_id", (tenant_id,))
            lines = cur.fetchall()

            customer_ent: dict[Any, Any] = {}
            invoice_ent: dict[Any, Any] = {}
            payment_ent: dict[Any, Any] = {}

            def customer_entity(cid):
                if cid in customer_ent:
                    return customer_ent[cid]
                row = customers.get(cid)
                if row is None:
                    return None
                _id, name, cur_ = row
                ref = w.upsert_entity("customer", f"canonical_customer:{cid}", name, {
                    "name": name, "name_norm": norm_name(name), "currency": cur_,
                    "source_table": "canonical_customers", "source_id": str(cid)})
                rep.count("customer", ref.outcome)
                customer_ent[cid] = ref.entity_id
                return ref.entity_id

            def invoice_entity(iid):
                if iid in invoice_ent:
                    return invoice_ent[iid]
                row = invoices.get(iid)
                if row is None:
                    return None
                _id, number, d, due, total, balance, ccy, status, cust = row
                ref = w.upsert_entity("invoice", f"canonical_invoice:{iid}", f"Invoice {number}", _clean({
                    "number": number, "date": _iso(d), "due_date": _iso(due), "total": _money(total),
                    "open_balance": _money(balance), "currency": ccy, "status": status,
                    "source_table": "canonical_invoices", "source_id": str(iid)}))
                rep.count("invoice", ref.outcome)
                invoice_ent[iid] = ref.entity_id
                cid = customer_entity(cust) if cust else None
                if cid:
                    rel(ref.entity_id, cid, "billed_to")
                return ref.entity_id

            # ---- canonical_payments -> payment entities
            for (pid, inv_id, cust_id, amount, ccy, d, method, reference, mpesa, ext_receipt, status) in payments:
                props = _clean({
                    "direction": "inbound", "date": _iso(d), "amount": _money(amount), "currency": ccy,
                    "method": method, "reference": reference, "mpesa_receipt": mpesa,
                    "external_receipt": ext_receipt, "status": status,
                    "source_table": "canonical_payments", "source_id": str(pid)})
                label = mpesa or reference or _iso(d)
                ref = w.upsert_entity("payment", f"canonical_payment:{pid}",
                                      f"Payment {label} {ccy} {_money(amount)}", props)
                rep.count("payment", ref.outcome)
                payment_ent[pid] = ref.entity_id
                if cust_id:
                    cid = customer_entity(cust_id)
                    if cid:
                        rel(ref.entity_id, cid, "received_from")
                    else:
                        rep.skipped.append(f"payment {pid}: customer {cust_id} not found for this tenant; relationship skipped")
                if inv_id:
                    iid = invoice_entity(inv_id)
                    if iid:
                        rel(ref.entity_id, iid, "settles", {"amount_applied": _money(amount)})
                    else:
                        rep.skipped.append(f"payment {pid}: invoice {inv_id} not found for this tenant; relationship skipped")

            # ---- bank_statement_lines -> transaction entities
            for (lid, sdate, amount, ccy, reference, confidence, matched) in lines:
                props = _clean({
                    "direction": "credit" if amount >= 0 else "debit", "statement_date": _iso(sdate),
                    "amount": _money(amount), "currency": ccy, "reference": reference,
                    "match_confidence": confidence, "matched_payment_id": str(matched) if matched else None,
                    "source_table": "bank_statement_lines", "source_id": str(lid)})
                ref = w.upsert_entity("transaction", f"bank_statement_line:{lid}",
                                      f"Bank line {reference or _iso(sdate)} {ccy} {_money(amount)}", props)
                rep.count("transaction", ref.outcome)
                if matched:
                    pe = payment_ent.get(matched)
                    if pe:
                        rel(ref.entity_id, pe, "reconciles_with", {"match_confidence": confidence} if confidence else None)
                    else:
                        rep.skipped.append(f"bank line {lid}: matched payment {matched} not projected for this tenant; relationship skipped")
    return rep
