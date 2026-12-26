"""QuickBooks / Sage CSV export importer -> ontology (kg_entities, kg_relationships).

Usage (psycopg v3 connection):

    report = import_export(conn, tenant_id, {
        "accounts": "coa.csv", "customers": "customers.csv", "suppliers": "vendors.csv",
        "invoices": "invoices.csv", "bills": "bills.csv", "payments": "receipts.csv",
    })
    report.ok, report.errors   # per-row rejects: file, line, reason

Guarantees
  * A row that fails validation is REJECTED with a reason; nothing is guessed or defaulted
    except currency (KES when the export carries none).
  * Idempotent: entities are keyed by (tenant_id, entity_type, canonical_key); relationships by
    (tenant_id, from, type, to). Re-importing the same file creates nothing new.
  * One transaction per `import_export` call: an unexpected exception rolls everything back;
    rejected rows do not (they are simply not written).
  * Tenant scoped: every read/write filters on tenant_id and sets app.tenant_id for RLS.

Entities
  account, customer, supplier, invoice, bill, payment
Relationships (from -> to)
  invoice -billed_to-> customer      bill -billed_by-> supplier
  payment -settles-> invoice|bill    payment -received_from-> customer   payment -paid_to-> supplier
  payment -deposited_to-> account
"""
from __future__ import annotations

import hashlib
import os
import re
from dataclasses import dataclass, field
from decimal import Decimal
from pathlib import Path
from typing import Any, Mapping, Optional, Union

from .csv_parse import (
    FileFormatError, RawRow, amount_currency_hint, decode_bytes, fmt_money, norm_name,
    parse_amount, parse_date, read_table,
)
from .ontology import CREATED, UNCHANGED, UPDATED, OntologyWriter, begin_tenant_tx
from .specs import KIND_ORDER, SPECS, dialect_specs

Source = Union[str, "os.PathLike[str]", bytes]

DEFAULT_CURRENCY = "KES"
_KRA_PIN_RE = re.compile(r"^[AP]\d{9}[A-Z]$")
_CCY_RE = re.compile(r"^[A-Z]{3}$")
_STATUSES = {
    "paid": "paid", "open": "open", "unpaid": "open", "overdue": "overdue", "pending": "open",
    "partial": "partial", "partially paid": "partial", "void": "void", "voided": "void",
    "draft": "draft", "sent": "open",
}
_METHODS = {
    "cash": "cash", "cheque": "cheque", "check": "cheque", "eft": "bank", "bank": "bank",
    "bank transfer": "bank", "rtgs": "bank", "mpesa": "mpesa", "m-pesa": "mpesa", "m pesa": "mpesa",
    "card": "card", "credit card": "card", "debit card": "card",
}
# keyword -> account class; first match wins, so more specific words come first.
_ACCOUNT_CLASS = [
    ("liabilit", "liability"), ("payable", "liability"), ("a/p", "liability"), ("credit card", "liability"),
    ("creditor", "liability"), ("loan", "liability"),
    ("equity", "equity"), ("capital", "equity"), ("retained", "equity"), ("reserve", "equity"), ("drawing", "equity"),
    ("income", "revenue"), ("revenue", "revenue"), ("sales", "revenue"), ("turnover", "revenue"),
    ("cost of", "expense"), ("cogs", "expense"), ("expense", "expense"), ("overhead", "expense"),
    ("purchase", "expense"), ("expenditure", "expense"), ("depreciation", "expense"),
    ("asset", "asset"), ("bank", "asset"), ("receivable", "asset"), ("a/r", "asset"), ("debtor", "asset"),
    ("stock", "asset"), ("inventory", "asset"), ("cash", "asset"), ("prepayment", "asset"),
]


class RejectRow(Exception):
    """Row is well-formed CSV but cannot be imported (validation or unresolved reference)."""


# ----------------------------------------------------------------------------- report

@dataclass
class RowError:
    file: str
    kind: str
    line: int
    reason: str
    values: dict[str, str]


@dataclass
class KindReport:
    kind: str
    file: str
    dialect: Optional[str] = None
    rows_read: int = 0
    created: int = 0
    updated: int = 0
    unchanged: int = 0
    rejected: int = 0
    relationships_created: int = 0
    relationships_existing: int = 0
    skipped_summary_rows: int = 0
    warnings: list[str] = field(default_factory=list)
    file_error: Optional[str] = None


@dataclass
class ImportReport:
    tenant_id: str
    kinds: dict[str, KindReport] = field(default_factory=dict)
    errors: list[RowError] = field(default_factory=list)

    @property
    def ok(self) -> bool:
        return not self.errors and all(k.file_error is None for k in self.kinds.values())

    @property
    def relationships_created(self) -> int:
        return sum(k.relationships_created for k in self.kinds.values())

    def total(self, attr: str) -> int:
        return sum(getattr(k, attr) for k in self.kinds.values())

    def to_dict(self) -> dict[str, Any]:
        return {
            "tenant_id": self.tenant_id,
            "ok": self.ok,
            "kinds": {k: v.__dict__ for k, v in self.kinds.items()},
            "errors": [e.__dict__ for e in self.errors],
        }


# ----------------------------------------------------------------------------- helpers

def _currency(cells: Mapping[str, str], *amount_fields: str) -> str:
    explicit = cells.get("currency", "").strip().upper()
    if explicit and not _CCY_RE.match(explicit):
        raise ValueError(f"invalid currency {cells.get('currency')!r}")
    hints = {h for f in amount_fields if (h := amount_currency_hint(cells.get(f, "")))}
    if len(hints) > 1:
        raise ValueError(f"amounts carry conflicting currencies {sorted(hints)}")
    hint = next(iter(hints), None)
    if explicit and hint and explicit != hint:
        raise ValueError(f"currency column {explicit} conflicts with amount currency {hint}")
    return explicit or hint or DEFAULT_CURRENCY


def _req(cells: Mapping[str, str], f: str, label: Optional[str] = None) -> str:
    v = cells.get(f, "").strip()
    if not v:
        raise ValueError(f"{label or f} is required")
    return v


def _opt_amount(cells: Mapping[str, str], f: str) -> Optional[Decimal]:
    v = cells.get(f, "").strip()
    if not v:
        return None
    try:
        return parse_amount(v)
    except ValueError as e:
        raise ValueError(f"{f}: {e}")


def _party_ident(cells: Mapping[str, str], ref_f: str, name_f: str, label: str) -> tuple[str, str]:
    ref = cells.get(ref_f, "").strip()
    name = cells.get(name_f, "").strip()
    if not ref and not name:
        raise ValueError(f"{label} is required")
    return ref, name


def _account_class(raw_type: str) -> str:
    t = raw_type.strip().lower()
    for kw, cls in _ACCOUNT_CLASS:
        if kw in t:
            return cls
    raise ValueError(f"unknown account type {raw_type!r} (cannot classify as asset/liability/equity/revenue/expense)")


def _party_key(ref: str, name: str) -> str:
    return f"ref:{ref}" if ref else f"name:{norm_name(name)}"


def _resolve_party(w: OntologyWriter, etype: str, ref: str, name: str):
    label = etype
    if ref:
        f = w.get_entity(etype, f"ref:{ref}")
        if f:
            return f
        raise RejectRow(f"{label} with ref {ref!r} not found (import the {label} list first)")
    f = w.get_entity(etype, f"name:{norm_name(name)}")
    if f:
        return f
    matches = w.find_by_property(etype, "name_norm", norm_name(name))
    if len(matches) == 1:
        return matches[0]
    if len(matches) > 1:
        raise RejectRow(f"{label} name {name!r} is ambiguous ({len(matches)} matches); reference it by code")
    raise RejectRow(f"{label} {name!r} not found (import the {label} list first)")


def _resolve_account(w: OntologyWriter, text: str):
    f = w.get_entity("account", f"code:{text}") or w.get_entity("account", f"name:{norm_name(text)}")
    if f:
        return f
    matches = w.find_by_property("account", "name_norm", norm_name(text))
    if len(matches) == 1:
        return matches[0]
    raise RejectRow(f"account {text!r} not found in the chart of accounts")


def _doc_status(cells: Mapping[str, str], total: Decimal, open_balance: Optional[Decimal]) -> str:
    raw = cells.get("status", "").strip()
    status = None
    if raw:
        status = _STATUSES.get(raw.lower())
        if status is None:
            raise ValueError(f"unknown status {raw!r}")
    if open_balance is not None:
        if open_balance < 0:
            raise ValueError("open balance is negative")
        if open_balance > total:
            raise ValueError("open balance exceeds total")
        if status == "paid" and open_balance != 0:
            raise ValueError("status is paid but open balance is not zero")
        if status is None:
            status = "paid" if open_balance == 0 else ("partial" if open_balance < total else "open")
    return status or "open"


# ----------------------------------------------------------------------------- validators (pure)

def _v_accounts(c, dialect):
    name = _req(c, "name", "account name")
    raw_type = _req(c, "type", "account type")
    v = {
        "name": name, "code": c.get("code", "").strip(), "type_raw": raw_type,
        "account_class": _account_class(raw_type), "detail_type": c.get("detail_type", "").strip(),
        "currency": _currency(c, "balance"),
    }
    bal = _opt_amount(c, "balance")
    v["balance"] = fmt_money(bal) if bal is not None else None
    v["key"] = f"code:{v['code']}" if v["code"] else f"name:{norm_name(name)}"
    # QuickBooks writes a sub-account as "Parent:Child".
    v["parent"] = name.rsplit(":", 1)[0].strip() if ":" in name else ""
    return v


def _v_party(c, dialect):
    ref, name = _party_ident(c, "ref", "name", "customer/supplier name")
    if not name:
        raise ValueError("name is required")
    pin = c.get("kra_pin", "").strip().upper()
    if pin and not _KRA_PIN_RE.match(pin):
        raise ValueError(f"invalid KRA PIN {c.get('kra_pin')!r} (expected e.g. P051234567K)")
    cur = c.get("currency", "").strip().upper()
    if cur and not _CCY_RE.match(cur):
        raise ValueError(f"invalid currency {c.get('currency')!r}")
    return {"name": name, "ref": ref, "kra_pin": pin, "currency": cur, "key": _party_key(ref, name)}


_CREDIT_TYPES = {
    "customer": {"credit memo", "credit note", "sales credit", "sales credit note"},
    "supplier": {"vendor credit", "supplier credit", "credit note", "purchase credit", "purchase credit note"},
}


def _v_document(party_kind: str):
    def _v(c, dialect):
        number = _req(c, "number", "document number")
        pref, pname = _party_ident(c, f"{party_kind}_ref", party_kind, party_kind)
        d = parse_date(c.get("date"))
        due = parse_date(c["due_date"]) if c.get("due_date", "").strip() else None
        if due and due < d:
            raise ValueError("due date is before document date")
        t = c.get("txn_type", "").strip().lower()
        credit = t in _CREDIT_TYPES[party_kind]
        allowed = {"invoice", "sales invoice"} if party_kind == "customer" else {"bill", "purchase invoice", "supplier invoice", "invoice"}
        if t and not credit and t not in allowed:
            raise ValueError(f"transaction type {c.get('txn_type')!r} is not supported here")
        total = parse_amount(c.get("total"))
        if credit:              # some exports write credits as negatives, some do not
            total = abs(total)
        if total <= 0:
            raise ValueError("total must be greater than zero")
        net, tax, open_bal = (_opt_amount(c, f) for f in ("net", "tax", "open_balance"))
        if credit:
            net, tax, open_bal = (abs(x) if x is not None else None for x in (net, tax, open_bal))
        if net is not None and tax is not None and net + tax != total:
            raise ValueError(f"total {total} does not equal net {net} + tax {tax}")
        status = _doc_status(c, total, open_bal)
        cur = _currency(c, "total", "open_balance", "net", "tax")
        return {
            "number": number, "party_ref": pref, "party_name": pname, "date": d.isoformat(),
            "due_date": due.isoformat() if due else None, "total": fmt_money(total),
            "net": fmt_money(net) if net is not None else None,
            "tax": fmt_money(tax) if tax is not None else None,
            "open_balance": fmt_money(open_bal) if open_bal is not None else None,
            "status": status, "currency": cur, "number_norm": norm_name(number), "credit": credit,
        }
    return _v


def _v_payment(party_kind: str, doc_field: str):
    def _v(c, dialect):
        pref, pname = _party_ident(c, f"{party_kind}_ref", party_kind, party_kind)
        d = parse_date(c.get("date"))
        amt = parse_amount(c.get("amount"))
        if amt <= 0:
            raise ValueError("payment amount must be greater than zero")
        method_raw = c.get("method", "").strip()
        return {
            "party_ref": pref, "party_name": pname, "date": d.isoformat(), "amount": amt,
            "reference": c.get("reference", "").strip(), "doc": c.get(doc_field, "").strip(),
            "method_raw": method_raw, "method": _METHODS.get(method_raw.lower(), "other") if method_raw else None,
            "deposit_to": c.get("deposit_to", "").strip(), "currency": _currency(c, "amount"),
        }
    return _v


VALIDATORS = {
    "accounts": _v_accounts,
    "customers": _v_party,
    "suppliers": _v_party,
    "invoices": _v_document("customer"),
    "bills": _v_document("supplier"),
    "payments": _v_payment("customer", "invoice"),
    "bill_payments": _v_payment("supplier", "bill"),
}


# ----------------------------------------------------------------------------- writers (DB)

class _Ctx:
    def __init__(self, w: OntologyWriter, rep: KindReport, system: str):
        self.w, self.rep, self.system = w, rep, system

    def outcome(self, o: str) -> None:
        if o == CREATED:
            self.rep.created += 1
        elif o == UPDATED:
            self.rep.updated += 1
        else:
            self.rep.unchanged += 1

    def rel(self, a, b, rtype: str, props: Optional[dict] = None) -> None:
        if self.w.ensure_relationship(a, b, rtype, props):
            self.rep.relationships_created += 1
        else:
            self.rep.relationships_existing += 1


def _w_accounts(x: _Ctx, v):
    props = {k: v[k] for k in ("name", "code", "type_raw", "account_class", "detail_type", "currency", "balance")}
    props.update(name_norm=norm_name(v["name"]), source_system=x.system)
    if v["parent"]:
        props["parent_norm"] = norm_name(v["parent"])
    ref = x.w.upsert_entity("account", v["key"], v["name"], props)
    x.outcome(ref.outcome)
    # Linked from both ends, since a list may name a sub-account before its parent.
    if v["parent"]:
        parents = x.w.find_by_property("account", "name_norm", props["parent_norm"])
        if len(parents) == 1:
            x.rel(ref.entity_id, parents[0].entity_id, "child_of")
    for child in x.w.find_by_property("account", "parent_norm", props["name_norm"]):
        x.rel(child.entity_id, ref.entity_id, "child_of")


def _w_party(etype: str):
    def _w(x: _Ctx, v):
        props = {"name": v["name"], "name_norm": norm_name(v["name"]), "source_system": x.system}
        for k in ("ref", "kra_pin", "currency"):
            if v[k]:
                props[k] = v[k]
        x.outcome(x.w.upsert_entity(etype, v["key"], v["name"], props).outcome)
    return _w


def _write_credit_note(x: _Ctx, v, party, party_type: str) -> None:
    """Amounts are positive; `direction` says who is owed: "issued" to a customer, "received" from a supplier."""
    issued = party_type == "customer"
    props = {k: v[k] for k in ("number", "date", "total", "net", "tax", "open_balance", "status", "currency")}
    props.update(direction="issued" if issued else "received", party_name=party.name, party_key=party.canonical_key,
                 source_system=x.system)
    ref = x.w.upsert_entity("credit_note", f"{party_type}:{party.canonical_key}|number:{v['number_norm']}",
                            f"Credit note {v['number']}", props)
    x.outcome(ref.outcome)
    x.rel(ref.entity_id, party.entity_id, "credited_to" if issued else "credited_by")


def _w_document(etype: str, party_type: str, rel: str):
    def _w(x: _Ctx, v):
        party = _resolve_party(x.w, party_type, v["party_ref"], v["party_name"])
        if v["credit"]:         # its own type, so nothing that sums invoices or bills counts it as one
            _write_credit_note(x, v, party, party_type)
            return
        if etype == "invoice":
            key = f"number:{v['number_norm']}"
        else:  # supplier bill numbers are only unique per supplier
            key = f"supplier:{party.canonical_key}|number:{v['number_norm']}"
        props = {k: v[k] for k in ("number", "date", "due_date", "total", "net", "tax", "open_balance", "status", "currency")}
        props.update(party_name=party.name, party_key=party.canonical_key, source_system=x.system)
        ref = x.w.upsert_entity(etype, key, f"{etype.capitalize()} {v['number']}", props)
        x.outcome(ref.outcome)
        x.rel(ref.entity_id, party.entity_id, rel)
    return _w


def _w_payment(direction: str, party_type: str, doc_type: str, party_rel: str):
    def _w(x: _Ctx, v):
        party = _resolve_party(x.w, party_type, v["party_ref"], v["party_name"])
        doc = None
        if v["doc"]:
            dn = norm_name(v["doc"])
            key = f"number:{dn}" if doc_type == "invoice" else f"supplier:{party.canonical_key}|number:{dn}"
            doc = x.w.get_entity(doc_type, key)
            if not doc:
                raise RejectRow(f"{doc_type} {v['doc']!r} not found for this {party_type}")
            if doc.properties.get("currency") != v["currency"]:
                raise RejectRow(f"payment currency {v['currency']} differs from {doc_type} currency {doc.properties.get('currency')}")
            if v["amount"] > Decimal(doc.properties["total"]):
                raise RejectRow(f"payment {fmt_money(v['amount'])} exceeds {doc_type} total {doc.properties['total']}")
        acct = _resolve_account(x.w, v["deposit_to"]) if v["deposit_to"] else None
        ident = "|".join([direction, party.canonical_key, v["date"], fmt_money(v["amount"]), v["reference"].casefold(), v["doc"].casefold()])
        pkey = f"pay:{direction}:{hashlib.sha1(ident.encode()).hexdigest()[:20]}"
        props = {
            "direction": direction, "date": v["date"], "amount": fmt_money(v["amount"]), "currency": v["currency"],
            "reference": v["reference"] or None, "method": v["method"], "method_raw": v["method_raw"] or None,
            f"{doc_type}_number": v["doc"] or None, "party_name": party.name, "party_key": party.canonical_key,
            "deposit_to": v["deposit_to"] or None, "source_system": x.system,
        }
        props = {k: val for k, val in props.items() if val is not None}
        label = v["reference"] or v["date"]
        ref = x.w.upsert_entity("payment", pkey, f"Payment {label} {v['currency']} {fmt_money(v['amount'])}", props)
        x.outcome(ref.outcome)
        x.rel(ref.entity_id, party.entity_id, party_rel)
        if doc:
            x.rel(ref.entity_id, doc.entity_id, "settles", {"amount_applied": fmt_money(v["amount"])})
        if acct:
            x.rel(ref.entity_id, acct.entity_id, "deposited_to")
    return _w


WRITERS = {
    "accounts": _w_accounts,
    "customers": _w_party("customer"),
    "suppliers": _w_party("supplier"),
    "invoices": _w_document("invoice", "customer", "billed_to"),
    "bills": _w_document("bill", "supplier", "billed_by"),
    "payments": _w_payment("inbound", "customer", "invoice", "received_from"),
    "bill_payments": _w_payment("outbound", "supplier", "bill", "paid_to"),
}


# ----------------------------------------------------------------------------- driver

def _load(source: Source) -> tuple[str, str]:
    if isinstance(source, (bytes, bytearray)):
        return "<bytes>", bytes(source)  # type: ignore[return-value]
    p = Path(source)
    return p.name, p.read_bytes()  # type: ignore[return-value]


def _process(cur, tenant_id: str, kind: str, source: Source, dialect: str, report: ImportReport) -> None:
    if kind not in SPECS:
        raise ValueError(f"unknown kind {kind!r}; expected one of {KIND_ORDER}")
    fname, data = _load(source)
    krep = KindReport(kind=kind, file=fname)
    report.kinds[kind] = krep
    try:
        text, warns = decode_bytes(data)
        krep.warnings.extend(warns)
        tbl = read_table(text, dialect_specs(kind), SPECS[kind]["required"], dialect)
    except (FileFormatError, ValueError) as e:
        krep.file_error = str(e)
        return
    krep.dialect = tbl.dialect
    krep.skipped_summary_rows = tbl.skipped_summary_rows
    system = f"accounting_import:{tbl.dialect}"
    ctx = _Ctx(OntologyWriter(cur, tenant_id, system), krep, system)
    validate, write = VALIDATORS[kind], WRITERS[kind]
    seen: dict[str, int] = {}

    def reject(row: RawRow, reason: str) -> None:
        krep.rejected += 1
        vals = {k: v for k, v in row.cells.items() if k != "__extra_cells__"}
        report.errors.append(RowError(fname, kind, row.line, reason, vals))

    for row in tbl.rows:
        krep.rows_read += 1
        if row.cells.get("__extra_cells__"):
            reject(row, "row has more cells than the header (unquoted comma in a value?)")
            continue
        try:
            v = validate(row.cells, tbl.dialect)
        except ValueError as e:
            reject(row, str(e))
            continue
        dup_id = _dup_identity(kind, v)
        if dup_id in seen:
            reject(row, f"duplicate of row at line {seen[dup_id]} in this file")
            continue
        try:
            cur.execute("SAVEPOINT row_write")
            write(ctx, v)
            cur.execute("RELEASE SAVEPOINT row_write")
        except RejectRow as e:
            cur.execute("ROLLBACK TO SAVEPOINT row_write")
            cur.execute("RELEASE SAVEPOINT row_write")
            reject(row, str(e))
            continue
        seen[dup_id] = row.line


def _dup_identity(kind: str, v: dict) -> str:
    if kind in ("accounts", "customers", "suppliers"):
        return v["key"]
    if kind in ("invoices", "bills"):
        return f"{v['party_ref'] or norm_name(v['party_name'])}|{v['number_norm']}" if kind == "bills" else v["number_norm"]
    return "|".join([v["party_ref"] or norm_name(v["party_name"]), v["date"], fmt_money(v["amount"]),
                     v["reference"].casefold(), v["doc"].casefold()])


def import_export(conn, tenant_id: str, files: Mapping[str, Source], dialect: str = "auto") -> ImportReport:
    """Import several files in dependency order inside ONE transaction. See module docstring."""
    unknown = [k for k in files if k not in SPECS]
    if unknown:
        raise ValueError(f"unknown kind(s) {unknown}; expected any of {KIND_ORDER}")
    report = ImportReport(tenant_id=tenant_id)
    with conn.transaction():
        with conn.cursor() as cur:
            begin_tenant_tx(cur, tenant_id)
            for kind in KIND_ORDER:
                if kind in files:
                    _process(cur, tenant_id, kind, files[kind], dialect, report)
    return report


def import_file(conn, tenant_id: str, kind: str, source: Source, dialect: str = "auto") -> ImportReport:
    return import_export(conn, tenant_id, {kind: source}, dialect)
