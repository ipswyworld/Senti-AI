# senti_ml/business/supplier_engine.py
# Supplier management portal

import uuid, logging
from datetime import datetime, timezone, date
from typing import Optional
import asyncpg

logger = logging.getLogger("business.supplier")


class SupplierEngine:
    """
    Supplier management portal.
    Handles: supplier CRUD, invoice lifecycle, payment processing,
    AP aging, GL auto-posting, M-Pesa payment initiation.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_supplier(self, tenant_id: str, data: dict) -> dict:
        supplier_id = str(uuid.uuid4())
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                """INSERT INTO suppliers
                   (supplier_id, tenant_id, name, display_name, category, email, phone,
                    kra_pin, vat_registered, vat_number, physical_address, county, country,
                    bank_name, bank_account, mpesa_number, payment_terms_days, currency)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
                   RETURNING supplier_id, supplier_code, name""",
                uuid.UUID(supplier_id), tenant_id,
                data.get("name",""), data.get("display_name"),
                data.get("category","general"),
                data.get("email"), data.get("phone"),
                data.get("kra_pin"), data.get("vat_registered", False),
                data.get("vat_number"),
                data.get("physical_address"), data.get("county", "Nairobi"),
                data.get("country","KE"),
                data.get("bank_name"), data.get("bank_account"),
                data.get("mpesa_number"),
                int(data.get("payment_terms_days", 30)),
                data.get("currency","KES"),
            )
        return {"supplier_id": str(row["supplier_id"]), "supplier_code": row["supplier_code"], "name": row["name"]}

    async def create_supplier_invoice(self, tenant_id: str, data: dict) -> dict:
        invoice_id  = str(uuid.uuid4())
        supplier_id = data["supplier_id"]
        total       = float(data.get("total_amount", 0))
        vat         = float(data.get("vat_amount", 0))
        subtotal    = float(data.get("subtotal", total - vat))
        wht         = float(data.get("withholding_tax", 0))

        invoice_date_val = data.get("invoice_date")
        if isinstance(invoice_date_val, str):
            invoice_date_val = datetime.strptime(invoice_date_val, "%Y-%m-%d").date()
        elif not invoice_date_val:
            invoice_date_val = date.today()

        due_date_val = data.get("due_date")
        if isinstance(due_date_val, str):
            due_date_val = datetime.strptime(due_date_val, "%Y-%m-%d").date()

        async with self.db.acquire() as conn:
            # Validate supplier exists
            supplier = await conn.fetchrow(
                "SELECT * FROM suppliers WHERE supplier_id = $1 AND tenant_id = $2",
                uuid.UUID(supplier_id), tenant_id,
            )
            if not supplier:
                raise ValueError("Supplier not found")

            row = await conn.fetchrow(
                """INSERT INTO supplier_invoices
                   (invoice_id, tenant_id, supplier_id, invoice_number, invoice_date,
                    due_date, subtotal, vat_amount, withholding_tax, total_amount,
                    currency, description, line_items, status)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,'pending')
                   RETURNING invoice_id, invoice_number""",
                uuid.UUID(invoice_id), tenant_id, uuid.UUID(supplier_id),
                data.get("invoice_number", f"INV-{invoice_id[:8].upper()}"),
                invoice_date_val, due_date_val,
                subtotal, vat, wht, total,
                data.get("currency","KES"),
                data.get("description"), __import__("json").dumps(data.get("line_items",[])),
            )

            # Update supplier totals
            await conn.execute(
                """UPDATE suppliers SET
                   total_invoiced = total_invoiced + $1,
                   outstanding_balance = outstanding_balance + $1,
                   last_invoice_at = NOW()
                   WHERE supplier_id = $2""",
                total, uuid.UUID(supplier_id),
            )

        return {"invoice_id": str(row["invoice_id"]), "invoice_number": row["invoice_number"]}

    async def approve_invoice(
        self, invoice_id: str, tenant_id: str, approved_by: str
    ) -> dict:
        async with self.db.acquire() as conn:
            inv = await conn.fetchrow(
                "SELECT * FROM supplier_invoices WHERE invoice_id = $1 AND tenant_id = $2",
                uuid.UUID(invoice_id), tenant_id,
            )
            if not inv:
                raise ValueError("Invoice not found")
            if inv["status"] != "pending":
                raise ValueError(f"Invoice already in status: {inv['status']}")

            await conn.execute(
                "UPDATE supplier_invoices SET status = 'approved', approved_by = $1, approved_at = NOW() WHERE invoice_id = $2",
                uuid.UUID(approved_by), uuid.UUID(invoice_id),
            )

            # Auto-post to GL
            journal_id = await self._post_purchase_to_gl(conn, inv, tenant_id)
            if journal_id:
                await conn.execute(
                    "UPDATE supplier_invoices SET gl_journal_id = $1 WHERE invoice_id = $2",
                    uuid.UUID(journal_id), uuid.UUID(invoice_id),
                )

        return {"invoice_id": invoice_id, "status": "approved"}

    async def _post_purchase_to_gl(self, conn, inv, tenant_id: str) -> Optional[str]:
        try:
            journal_id = str(uuid.uuid4())
            supplier   = await conn.fetchrow("SELECT * FROM suppliers WHERE supplier_id = $1", uuid.UUID(str(inv["supplier_id"])))

            # Find accounts (fallback to standard codes)
            ap_acct = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '2100' LIMIT 1",
                tenant_id,
            )
            purchase_acct = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '5000' LIMIT 1",
                tenant_id,
            )
            if not ap_acct or not purchase_acct:
                logger.error(f"Required GL accounts (2100 or 5000) not found for tenant {tenant_id}")
                return None

            count = await conn.fetchval(
                "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1",
                tenant_id,
            )
            entry_number = f"PUR-{(count or 0) + 1:06d}"
            
            date_val = inv["invoice_date"]
            if isinstance(date_val, str):
                date_val = datetime.strptime(date_val, "%Y-%m-%d").date()
            period = date_val.strftime("%Y-%m")
            
            total_amount = float(inv["total_amount"])

            await conn.execute(
                """INSERT INTO gl_journal_entries
                   (journal_id, tenant_id, entry_number, date, period, narration, reference, source, source_id, total_debit, total_credit, status, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'supplier_invoice', $8, $9, $9, 'posted', 'system')""",
                uuid.UUID(journal_id),
                tenant_id,
                entry_number,
                date_val,
                period,
                f"Purchase - {supplier['name'] if supplier else 'Unknown'} - {inv['invoice_number']}",
                inv["invoice_number"],
                str(inv["invoice_id"]),
                total_amount,
            )

            # Debit purchases/expense
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, $4, 0, $5, 1)""",
                uuid.uuid4(), uuid.UUID(journal_id), purchase_acct["account_id"],
                float(inv["subtotal"]), inv["description"] or inv["invoice_number"],
            )
            
            # Update purchases balance
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, $4, 0, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                       closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                       updated_at      = NOW()""",
                tenant_id, purchase_acct["account_id"], period, float(inv["subtotal"]), float(inv["subtotal"]),
            )

            line_order = 2
            # Debit input VAT
            if float(inv["vat_amount"] or 0) > 0:
                vat_acct = await conn.fetchrow(
                    "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '1600' LIMIT 1",
                    tenant_id,
                )
                if vat_acct:
                    await conn.execute(
                        """INSERT INTO gl_journal_lines
                           (line_id, journal_id, account_id, debit, credit, description, line_order)
                           VALUES ($1, $2, $3, $4, 0, $5, $6)""",
                        uuid.uuid4(), uuid.UUID(journal_id), vat_acct["account_id"],
                        float(inv["vat_amount"]), f"Input VAT - {inv['invoice_number']}", line_order,
                    )
                    
                    # Update VAT balance
                    await conn.execute(
                        """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                           VALUES ($1, $2, $3, $4, 0, $5)
                           ON CONFLICT (account_id, period) DO UPDATE SET
                               total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                               closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                               updated_at      = NOW()""",
                        tenant_id, vat_acct["account_id"], period, float(inv["vat_amount"]), float(inv["vat_amount"]),
                    )
                    line_order += 1

            # Credit AP
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, 0, $4, $5, $6)""",
                uuid.uuid4(), uuid.UUID(journal_id), ap_acct["account_id"],
                total_amount,
                f"AP - {supplier['name'] if supplier else ''} - {inv['invoice_number']}", line_order,
            )
            
            # Update AP balance
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, 0, $4, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance - EXCLUDED.total_credit,
                       updated_at      = NOW()""",
                tenant_id, ap_acct["account_id"], period, total_amount, -total_amount,
            )

            return journal_id
        except Exception as e:
            logger.error(f"Supplier invoice GL posting failed: {e}")
            return None

    async def get_ap_aging(self, tenant_id: str) -> dict:
        """Accounts payable aging report: current, 1-30, 31-60, 61-90, 90+ days."""
        async with self.db.acquire() as conn:
            rows = await conn.fetch(
                """SELECT
                   s.name as supplier_name, si.invoice_number, si.invoice_date, si.due_date,
                   si.total_amount, si.paid_amount, si.balance_due,
                   (CURRENT_DATE - si.due_date)::INT as days_overdue
                   FROM supplier_invoices si
                   JOIN suppliers s ON s.supplier_id = si.supplier_id
                   WHERE si.tenant_id = $1
                   AND si.balance_due > 0
                   AND si.status IN ('approved','partially_paid','overdue')
                   ORDER BY days_overdue DESC""",
                tenant_id,
            )

            def bucket(days):
                if days <= 0:     return "current"
                if days <= 30:    return "1_30"
                if days <= 60:    return "31_60"
                if days <= 90:    return "61_90"
                return "over_90"

            totals = {"current":0.0, "1_30":0.0, "31_60":0.0, "61_90":0.0, "over_90":0.0}
            items  = []
            for r in rows:
                b = bucket(r["days_overdue"])
                bal = float(r["balance_due"] or 0)
                totals[b] = totals.get(b, 0.0) + bal
                items.append({
                    "supplier": r["supplier_name"],
                    "invoice":  r["invoice_number"],
                    "due_date": str(r["due_date"]),
                    "balance":  round(bal, 2),
                    "days_overdue": r["days_overdue"],
                    "bucket":   b,
                })

        return {
            "aging": items,
            "totals": {k: round(v, 2) for k, v in totals.items()},
            "grand_total": round(sum(totals.values()), 2),
        }
