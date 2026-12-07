# senti_ml/business/kra_export.py
#
# A-45: KRA VAT export. For a month (YYYY-MM) it produces the registers a VAT return is filed from:
#   sales          standard-rated sales to VAT-registered buyers (the buyer has a KRA PIN), one row per invoice
#   sales_unregistered  standard-rated sales to buyers without a PIN (invoices without a PIN, plus POS sales)
#   purchases      approved supplier invoices carrying VAT (input VAT claimed)
# plus a summary (output VAT, input VAT, net VAT payable or credit carried forward).
#
# The column layout follows the iTax VAT3 return sheets as used at the time of writing (dates dd/mm/yyyy, plain
# two-decimal amounts). KRA revises that template; check the headers against the current one on iTax before
# uploading. Nothing here files anything: it is an export for the owner or their accountant.

import csv
import io
from datetime import date
from decimal import Decimal
from typing import Optional

SALES_HEADERS = [
    "PIN of Purchaser", "Name of Purchaser", "ETR Serial Number", "Invoice Date", "Invoice Number",
    "Description of Goods / Services", "Taxable Value (Ksh)", "Amount of VAT (Ksh)",
    "Relevant Invoice Number", "Relevant Invoice Date",
]
PURCHASES_HEADERS = [
    "Type of Purchases (Local/Import)", "PIN of Supplier", "Name of Supplier", "ETR Serial Number", "Invoice Date",
    "Invoice Number", "Description of Goods / Services", "Custom Entry Number", "Taxable Value (Ksh)",
    "Amount of VAT (Ksh)", "Relevant Invoice Number", "Relevant Invoice Date",
]
REGISTERS = ("sales", "sales_unregistered", "purchases")
ZERO = Decimal("0.00")


class ExportError(ValueError):
    pass


def parse_period(period: str) -> tuple:
    """'2026-11' -> (date(2026,11,1), date(2026,12,1)) as a half-open range."""
    try:
        year, month = (int(x) for x in str(period).split("-"))
        start = date(year, month, 1)
    except (ValueError, TypeError) as exc:
        raise ExportError("period must be YYYY-MM") from exc
    end = date(year + 1, 1, 1) if month == 12 else date(year, month + 1, 1)
    return start, end


def kra_date(d: Optional[date]) -> str:
    return d.strftime("%d/%m/%Y") if d else ""


def amount(v) -> str:
    return f"{Decimal(str(v or 0)):.2f}"


def _describe(descriptions: list) -> str:
    text = "; ".join(d for d in descriptions if d)
    return text if len(text) <= 100 else text[:97] + "..."


def sales_rows(invoices: list, registered: bool) -> list:
    """invoices: dicts with customer_pin, customer_name, etr_serial, invoice_date, invoice_number,
    standard_net, standard_vat, descriptions. Only the standard-rated part of each invoice goes in the VAT register."""
    rows = []
    for inv in invoices:
        has_pin = bool((inv.get("customer_pin") or "").strip())
        if has_pin != registered or Decimal(str(inv.get("standard_net") or 0)) == ZERO:
            continue
        rows.append([
            (inv.get("customer_pin") or "").strip().upper() if registered else "",
            inv.get("customer_name") or "", inv.get("etr_serial") or "", kra_date(inv.get("invoice_date")),
            inv.get("invoice_number") or "", _describe(inv.get("descriptions") or []),
            amount(inv.get("standard_net")), amount(inv.get("standard_vat")), "", "",
        ])
    return rows


def pos_rows(day_totals: list) -> list:
    """POS sales have no buyer PIN: one row per trading day, as the till's daily Z-report would show.
    Limitation: the taxable value is the day's VAT-bearing sales net of VAT, so a basket that mixed standard and
    zero-rated items counts the zero-rated part too. The VAT amount itself is exact."""
    return [["", "Cash sales (POS)", "", kra_date(d["day"]), f"POS-{d['day'].strftime('%Y%m%d')}",
             "Point of sale takings", amount(d["net"]), amount(d["vat"]), "", ""]
            for d in day_totals if Decimal(str(d["net"] or 0)) != ZERO]


def purchase_rows(invoices: list) -> list:
    rows = []
    for inv in invoices:
        if Decimal(str(inv.get("vat_amount") or 0)) == ZERO:
            continue
        rows.append([
            "Local", (inv.get("kra_pin") or "").strip().upper(), inv.get("supplier_name") or "", "",
            kra_date(inv.get("invoice_date")), inv.get("invoice_number") or "",
            _describe([inv.get("description") or ""]), "", amount(inv.get("subtotal")),
            amount(inv.get("vat_amount")), "", "",
        ])
    return rows


def to_csv(headers: list, rows: list) -> str:
    buf = io.StringIO()
    writer = csv.writer(buf, lineterminator="\r\n")
    writer.writerow(headers)
    writer.writerows(rows)
    return buf.getvalue()


def summarise(sales_reg: list, sales_unreg: list, purchases: list) -> dict:
    out_vat = sum((Decimal(r[7]) for r in sales_reg + sales_unreg), ZERO)
    in_vat = sum((Decimal(r[9]) for r in purchases), ZERO)
    net = out_vat - in_vat
    return {
        "output_vat": str(out_vat), "input_vat": str(in_vat),
        "vat_payable": str(net if net > 0 else ZERO), "credit_carried_forward": str(-net if net < 0 else ZERO),
        "rows": {"sales": len(sales_reg), "sales_unregistered": len(sales_unreg), "purchases": len(purchases)},
    }


class KraExportEngine:
    def __init__(self, db):
        self.db = db

    async def _sales(self, tenant_id: str, start: date, end: date) -> list:
        rows = await self.db.fetch(
            """SELECT i.invoice_id, i.customer_pin, i.customer_name, i.etr_serial, i.invoice_date, i.invoice_number,
                      COALESCE(SUM(l.net_amount) FILTER (WHERE l.vat_code = 'standard'), 0) AS standard_net,
                      COALESCE(SUM(l.vat_amount) FILTER (WHERE l.vat_code = 'standard'), 0) AS standard_vat,
                      ARRAY_AGG(l.description ORDER BY l.line_no) AS descriptions
               FROM sales_invoices i JOIN sales_invoice_lines l ON l.invoice_id = i.invoice_id
               WHERE i.tenant_id = $1 AND i.status <> 'draft' AND i.status <> 'void'
                 AND i.invoice_date >= $2 AND i.invoice_date < $3
               GROUP BY i.invoice_id ORDER BY i.invoice_date, i.invoice_number""",
            tenant_id, start, end)
        return [dict(r) for r in rows]

    async def _pos_days(self, tenant_id: str, start: date, end: date) -> list:
        rows = await self.db.fetch(
            """SELECT created_at::date AS day, SUM(total - tax_amount) AS net, SUM(tax_amount) AS vat
               FROM pos_transactions
               WHERE tenant_id = $1 AND transaction_type = 'sale' AND status IN ('completed', 'partial_refund')
                 AND tax_amount > 0 AND created_at >= $2 AND created_at < $3
               GROUP BY 1 ORDER BY 1""",
            tenant_id, start, end)
        return [dict(r) for r in rows]

    async def _purchases(self, tenant_id: str, start: date, end: date) -> list:
        rows = await self.db.fetch(
            """SELECT s.kra_pin, s.name AS supplier_name, si.invoice_date, si.invoice_number, si.description,
                      si.subtotal, si.vat_amount
               FROM supplier_invoices si JOIN suppliers s ON s.supplier_id = si.supplier_id
               WHERE si.tenant_id = $1 AND si.status IN ('approved', 'partially_paid', 'paid', 'overdue')
                 AND si.invoice_date >= $2 AND si.invoice_date < $3
               ORDER BY si.invoice_date, si.invoice_number""",
            tenant_id, start, end)
        return [dict(r) for r in rows]

    async def build(self, tenant_id: str, period: str) -> dict:
        start, end = parse_period(period)
        sales = await self._sales(tenant_id, start, end)
        registered = sales_rows(sales, registered=True)
        unregistered = sales_rows(sales, registered=False) + pos_rows(await self._pos_days(tenant_id, start, end))
        purchases = purchase_rows(await self._purchases(tenant_id, start, end))
        return {"period": period, "registered": registered, "unregistered": unregistered, "purchases": purchases,
                "summary": summarise(registered, unregistered, purchases)}

    async def export_csv(self, tenant_id: str, period: str, register: str) -> str:
        if register not in REGISTERS:
            raise ExportError(f"register must be one of {list(REGISTERS)}")
        data = await self.build(tenant_id, period)
        if register == "sales":
            return to_csv(SALES_HEADERS, data["registered"])
        if register == "sales_unregistered":
            return to_csv(SALES_HEADERS, data["unregistered"])
        return to_csv(PURCHASES_HEADERS, data["purchases"])
