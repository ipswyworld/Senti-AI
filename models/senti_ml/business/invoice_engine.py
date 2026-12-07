# senti_ml/business/invoice_engine.py
#
# A-45: sales invoicing (accounts receivable). A business drafts an invoice, issues it (which gives it a gap-free
# number and posts it to the ledger), records payments against it (cash, M-Pesa, bank, card) and can void it while
# nothing has been paid. Aging and the KRA VAT export read the same tables.
#
# Ledger postings (account codes from the KE chart of accounts, migration 20250100000012):
#   issue    DR 1040 Accounts Receivable (total)   CR 4010 Sales Revenue (net)   CR 2020 Output VAT (VAT)
#   payment  DR 1010 cash / 1020 M-Pesa / 1030 bank or card (amount)            CR 1040 Accounts Receivable
#   void     reversal of the issue journal

import uuid
from datetime import date
from decimal import Decimal, ROUND_HALF_UP
from typing import Optional

PENNY = Decimal("0.01")

# Kenyan VAT: 16% standard rate; zero-rated and exempt supplies carry no output VAT (they differ in whether input VAT
# can be claimed, which matters for the return, so the code is kept per line).
VAT_RATES = {"standard": Decimal("0.16"), "zero_rated": Decimal("0"), "exempt": Decimal("0")}

PAYMENT_ACCOUNTS = {"cash": "1010", "mpesa": "1020", "bank": "1030", "card": "1030"}
AR_ACCOUNT, REVENUE_ACCOUNT, OUTPUT_VAT_ACCOUNT = "1040", "4010", "2020"

AGING_BUCKETS = ("current", "1_30", "31_60", "61_90", "over_90")


class InvoiceError(ValueError):
    """A request the invoice rules refuse (shown to the caller as a 400)."""


class InvoiceNotFound(LookupError):
    """No such invoice in this workspace (shown as a 404)."""


def money(value) -> Decimal:
    try:
        return Decimal(str(value)).quantize(PENNY, rounding=ROUND_HALF_UP)
    except Exception as exc:  # decimal.InvalidOperation and friends
        raise InvoiceError(f"not a valid amount: {value!r}") from exc


def compute_line(line: dict) -> dict:
    """One invoice line: net = qty x unit price - discount, VAT on the net at the line's rate."""
    description = str(line.get("description") or "").strip()
    if not description:
        raise InvoiceError("every line needs a description")
    try:
        quantity = Decimal(str(line.get("quantity", 1)))
    except Exception as exc:
        raise InvoiceError("quantity must be a number") from exc
    if quantity <= 0:
        raise InvoiceError("quantity must be more than zero")
    unit_price = money(line.get("unit_price", 0))
    discount = money(line.get("discount", 0))
    if unit_price < 0 or discount < 0:
        raise InvoiceError("unit price and discount cannot be negative")
    vat_code = line.get("vat_code", "standard")
    if vat_code not in VAT_RATES:
        raise InvoiceError(f"vat_code must be one of {sorted(VAT_RATES)}")
    gross = (quantity * unit_price).quantize(PENNY, rounding=ROUND_HALF_UP)
    if discount > gross:
        raise InvoiceError("a line discount cannot exceed the line amount")
    net = gross - discount
    vat = (net * VAT_RATES[vat_code]).quantize(PENNY, rounding=ROUND_HALF_UP)
    return {
        "description": description, "quantity": quantity, "unit_price": unit_price, "discount": discount,
        "vat_code": vat_code, "net_amount": net, "vat_amount": vat, "line_total": net + vat,
    }


def compute_totals(lines: list) -> dict:
    if not lines:
        raise InvoiceError("an invoice needs at least one line")
    if len(lines) > 500:
        raise InvoiceError("an invoice can have at most 500 lines")
    computed = [compute_line(ln) for ln in lines]
    subtotal = sum((c["net_amount"] for c in computed), Decimal("0.00"))
    vat = sum((c["vat_amount"] for c in computed), Decimal("0.00"))
    return {"lines": computed, "subtotal": subtotal, "vat_amount": vat, "total_amount": subtotal + vat}


def format_invoice_number(year: int, sequence: int) -> str:
    return f"INV-{year}-{sequence:06d}"


def status_after_payment(total: Decimal, paid: Decimal) -> str:
    return "paid" if paid >= total else "partially_paid"


def aging_bucket(due: Optional[date], as_of: date) -> str:
    if due is None or due >= as_of:
        return "current"
    days = (as_of - due).days
    if days <= 30:
        return "1_30"
    if days <= 60:
        return "31_60"
    if days <= 90:
        return "61_90"
    return "over_90"


def _row(r) -> dict:
    out = {}
    for k, v in dict(r).items():
        if isinstance(v, Decimal):
            out[k] = str(v)
        elif isinstance(v, (uuid.UUID, date)):
            out[k] = str(v) if isinstance(v, uuid.UUID) else v.isoformat()
        else:
            out[k] = v.isoformat() if hasattr(v, "isoformat") else v
    return out


class InvoiceEngine:
    def __init__(self, db, gl):
        self.db = db
        self.gl = gl

    # ---- drafting ------------------------------------------------------------------------------------------------

    async def create_invoice(self, tenant_id: str, body: dict, created_by: Optional[str] = None) -> dict:
        customer_name = str(body.get("customer_name") or "").strip()
        if not customer_name:
            raise InvoiceError("customer_name is required")
        totals = compute_totals(body.get("lines") or [])
        due = body.get("due_date")
        due_date = date.fromisoformat(due) if due else None
        async with self.db.acquire() as conn, conn.transaction():
            inv = await conn.fetchrow(
                """INSERT INTO sales_invoices
                       (tenant_id, customer_name, customer_pin, customer_phone, customer_email, due_date, currency,
                        subtotal, vat_amount, total_amount, etr_serial, notes, created_by)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
                   RETURNING *""",
                tenant_id, customer_name, body.get("customer_pin"), body.get("customer_phone"),
                body.get("customer_email"), due_date, body.get("currency") or "KES",
                totals["subtotal"], totals["vat_amount"], totals["total_amount"],
                body.get("etr_serial"), body.get("notes"), created_by,
            )
            for i, ln in enumerate(totals["lines"], start=1):
                await conn.execute(
                    """INSERT INTO sales_invoice_lines
                           (invoice_id, tenant_id, line_no, description, quantity, unit_price, discount, vat_code,
                            net_amount, vat_amount, line_total)
                       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)""",
                    inv["invoice_id"], tenant_id, i, ln["description"], ln["quantity"], ln["unit_price"],
                    ln["discount"], ln["vat_code"], ln["net_amount"], ln["vat_amount"], ln["line_total"],
                )
        return await self.get_invoice(tenant_id, str(inv["invoice_id"]))

    # ---- issuing ---------------------------------------------------------------------------------------------------

    async def _ensure_accounts(self, tenant_id: str):
        # A business that never ran /gl/provision has no chart of accounts, and the ledger refuses unknown codes.
        # Provisioning is idempotent (ON CONFLICT DO NOTHING), so it is safe to do on first use.
        if not await self.gl.get_account_by_code(tenant_id, AR_ACCOUNT):
            await self.gl.provision_chart_of_accounts(tenant_id, "all")

    async def issue_invoice(self, tenant_id: str, invoice_id: str, issued_by: Optional[str] = None,
                            invoice_date: Optional[date] = None) -> dict:
        await self._ensure_accounts(tenant_id)
        issue_date = invoice_date or date.today()
        async with self.db.acquire() as conn, conn.transaction():
            inv = await conn.fetchrow(
                "SELECT * FROM sales_invoices WHERE invoice_id = $1 AND tenant_id = $2 FOR UPDATE",
                uuid.UUID(invoice_id), tenant_id,
            )
            if not inv:
                raise InvoiceNotFound(invoice_id)
            if inv["status"] != "draft":
                raise InvoiceError(f"only a draft can be issued (this invoice is {inv['status']})")
            # Number and ledger entry in one transaction: if the ledger refuses, the number is rolled back too, so
            # issued numbers stay gap-free.
            seq = await conn.fetchval(
                """INSERT INTO sales_invoice_counters (tenant_id, year, last_number) VALUES ($1, $2, 1)
                   ON CONFLICT (tenant_id, year) DO UPDATE SET last_number = sales_invoice_counters.last_number + 1
                   RETURNING last_number""",
                tenant_id, issue_date.year,
            )
            number = format_invoice_number(issue_date.year, seq)
            lines = [{"account_code": AR_ACCOUNT, "debit": inv["total_amount"], "credit": 0,
                      "description": f"Invoice {number} - {inv['customer_name']}"},
                     {"account_code": REVENUE_ACCOUNT, "debit": 0, "credit": inv["subtotal"],
                      "description": f"Sales - {number}"}]
            if inv["vat_amount"] > 0:
                lines.append({"account_code": OUTPUT_VAT_ACCOUNT, "debit": 0, "credit": inv["vat_amount"],
                              "description": f"Output VAT - {number}"})
            journal_id = await self.gl.post_journal_entry(
                tenant_id=tenant_id, date_val=issue_date, narration=f"Sales invoice {number}", lines=lines,
                source="sales_invoice", source_id=invoice_id, reference=number, created_by=issued_by,
            )
            await conn.execute(
                """UPDATE sales_invoices SET status = 'issued', invoice_number = $1, invoice_date = $2,
                          due_date = COALESCE(due_date, $2 + 30), gl_journal_id = $3, issued_at = NOW(),
                          updated_at = NOW()
                   WHERE invoice_id = $4""",
                number, issue_date, uuid.UUID(str(journal_id)), inv["invoice_id"],
            )
        return await self.get_invoice(tenant_id, invoice_id)

    # ---- payments --------------------------------------------------------------------------------------------------

    async def record_payment(self, tenant_id: str, invoice_id: str, body: dict,
                             recorded_by: Optional[str] = None) -> dict:
        amount = money(body.get("amount"))
        if amount <= 0:
            raise InvoiceError("amount must be more than zero")
        method = body.get("method", "mpesa")
        if method not in PAYMENT_ACCOUNTS:
            raise InvoiceError(f"method must be one of {sorted(PAYMENT_ACCOUNTS)}")
        paid_on = date.fromisoformat(body["paid_on"]) if body.get("paid_on") else date.today()
        reference = (body.get("reference") or "").strip() or None
        async with self.db.acquire() as conn, conn.transaction():
            inv = await conn.fetchrow(
                "SELECT * FROM sales_invoices WHERE invoice_id = $1 AND tenant_id = $2 FOR UPDATE",
                uuid.UUID(invoice_id), tenant_id,
            )
            if not inv:
                raise InvoiceNotFound(invoice_id)
            if inv["status"] not in ("issued", "partially_paid"):
                raise InvoiceError(f"payments can only be recorded on an issued invoice (this one is {inv['status']})")
            if amount > inv["balance_due"]:
                raise InvoiceError(f"amount {amount} is more than the balance due {inv['balance_due']}")
            if reference and await conn.fetchval(
                "SELECT 1 FROM sales_invoice_payments WHERE tenant_id = $1 AND method = $2 AND reference = $3",
                tenant_id, method, reference,
            ):
                raise InvoiceError(f"a {method} payment with reference {reference} is already recorded")
            journal_id = await self.gl.post_journal_entry(
                tenant_id=tenant_id, date_val=paid_on,
                narration=f"Payment for {inv['invoice_number']}",
                lines=[{"account_code": PAYMENT_ACCOUNTS[method], "debit": amount, "credit": 0,
                        "description": f"{method} {reference or ''}".strip()},
                       {"account_code": AR_ACCOUNT, "debit": 0, "credit": amount,
                        "description": f"{inv['invoice_number']} - {inv['customer_name']}"}],
                source="sales_invoice_payment", source_id=invoice_id, reference=reference, created_by=recorded_by,
            )
            payment = await conn.fetchrow(
                """INSERT INTO sales_invoice_payments
                       (invoice_id, tenant_id, amount, method, reference, paid_on, gl_journal_id, recorded_by)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *""",
                inv["invoice_id"], tenant_id, amount, method, reference, paid_on,
                uuid.UUID(str(journal_id)), recorded_by,
            )
            new_paid = inv["paid_amount"] + amount
            await conn.execute(
                "UPDATE sales_invoices SET paid_amount = $1, status = $2, updated_at = NOW() WHERE invoice_id = $3",
                new_paid, status_after_payment(inv["total_amount"], new_paid), inv["invoice_id"],
            )
        return {"payment": _row(payment), "invoice": await self.get_invoice(tenant_id, invoice_id)}

    # ---- voiding ---------------------------------------------------------------------------------------------------

    async def void_invoice(self, tenant_id: str, invoice_id: str, reason: str,
                           voided_by: Optional[str] = None) -> dict:
        reason = (reason or "").strip()
        if not reason:
            raise InvoiceError("a reason is required to void an invoice")
        async with self.db.acquire() as conn, conn.transaction():
            inv = await conn.fetchrow(
                "SELECT * FROM sales_invoices WHERE invoice_id = $1 AND tenant_id = $2 FOR UPDATE",
                uuid.UUID(invoice_id), tenant_id,
            )
            if not inv:
                raise InvoiceNotFound(invoice_id)
            if inv["status"] == "void":
                raise InvoiceError("this invoice is already void")
            if inv["paid_amount"] > 0:
                raise InvoiceError("an invoice with payments cannot be voided; refund the payments first")
            reversal = None
            if inv["gl_journal_id"]:
                reversal = await self.gl.reverse_journal_entry(str(inv["gl_journal_id"]), reason, voided_by)
            await conn.execute(
                """UPDATE sales_invoices SET status = 'void', void_reason = $1, void_journal_id = $2,
                          voided_at = NOW(), updated_at = NOW()
                   WHERE invoice_id = $3""",
                reason, uuid.UUID(str(reversal)) if reversal else None, inv["invoice_id"],
            )
        return await self.get_invoice(tenant_id, invoice_id)

    # ---- reading ---------------------------------------------------------------------------------------------------

    async def get_invoice(self, tenant_id: str, invoice_id: str) -> dict:
        try:
            iid = uuid.UUID(invoice_id)
        except ValueError as exc:
            raise InvoiceNotFound(invoice_id) from exc
        inv = await self.db.fetchrow(
            "SELECT * FROM sales_invoices WHERE invoice_id = $1 AND tenant_id = $2", iid, tenant_id)
        if not inv:
            raise InvoiceNotFound(invoice_id)
        lines = await self.db.fetch(
            "SELECT * FROM sales_invoice_lines WHERE invoice_id = $1 ORDER BY line_no", iid)
        payments = await self.db.fetch(
            "SELECT * FROM sales_invoice_payments WHERE invoice_id = $1 ORDER BY created_at", iid)
        out = _row(inv)
        out["lines"] = [_row(r) for r in lines]
        out["payments"] = [_row(r) for r in payments]
        return out

    async def list_invoices(self, tenant_id: str, status: Optional[str] = None, limit: int = 100) -> list:
        limit = max(1, min(int(limit), 500))
        if status:
            rows = await self.db.fetch(
                """SELECT * FROM sales_invoices WHERE tenant_id = $1 AND status = $2
                   ORDER BY created_at DESC LIMIT $3""", tenant_id, status, limit)
        else:
            rows = await self.db.fetch(
                "SELECT * FROM sales_invoices WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2",
                tenant_id, limit)
        return [_row(r) for r in rows]

    async def ar_aging(self, tenant_id: str, as_of: Optional[date] = None) -> dict:
        as_of = as_of or date.today()
        rows = await self.db.fetch(
            """SELECT invoice_id, invoice_number, customer_name, due_date, balance_due FROM sales_invoices
               WHERE tenant_id = $1 AND status IN ('issued', 'partially_paid') AND balance_due > 0""",
            tenant_id)
        buckets = {b: Decimal("0.00") for b in AGING_BUCKETS}
        by_customer: dict = {}
        for r in rows:
            b = aging_bucket(r["due_date"], as_of)
            buckets[b] += r["balance_due"]
            cust = by_customer.setdefault(r["customer_name"], {b2: Decimal("0.00") for b2 in AGING_BUCKETS})
            cust[b] += r["balance_due"]
        return {
            "as_of": as_of.isoformat(),
            "total_outstanding": str(sum(buckets.values(), Decimal("0.00"))),
            "buckets": {k: str(v) for k, v in buckets.items()},
            "by_customer": [{"customer_name": n, **{k: str(v) for k, v in c.items()}}
                            for n, c in sorted(by_customer.items())],
        }
