# senti_ml/business/expense_engine.py

import os, logging, uuid
from datetime import datetime, timezone, date
from typing import Optional
import asyncpg

logger = logging.getLogger("business.expense")


class ExpenseEngine:
    """
    Staff expense management engine.
    Handles: claim submission, line items, receipt validation,
    multi-level approval, GL auto-posting on approval.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_claim(
        self,
        tenant_id:   str,
        employee_id: str,
        title:       str,
        description: str = "",
        line_items:  list = None,
    ) -> dict:
        claim_id = str(uuid.uuid4())

        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                """INSERT INTO expense_claims
                   (claim_id, tenant_id, employee_id, title, description, status)
                   VALUES ($1, $2, $3, $4, $5, 'draft')
                   RETURNING claim_id, claim_number, status, created_at""",
                uuid.UUID(claim_id), tenant_id, uuid.UUID(employee_id), title, description,
            )

            total = 0.0
            items_created = []
            if line_items:
                for item in line_items:
                    item_id = str(uuid.uuid4())
                    amt     = float(item.get("amount", 0))
                    total  += amt
                    await conn.execute(
                        """INSERT INTO expense_line_items
                           (item_id, claim_id, category_id, description, amount, expense_date, vendor, receipt_url)
                           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)""",
                        uuid.UUID(item_id), uuid.UUID(claim_id),
                        uuid.UUID(item["category_id"]) if item.get("category_id") else None,
                        item.get("description", ""),
                        amt,
                        item.get("expense_date", date.today()),
                        item.get("vendor"),
                        item.get("receipt_url"),
                    )
                    items_created.append(item_id)

                await conn.execute(
                    "UPDATE expense_claims SET total_amount = $1 WHERE claim_id = $2",
                    total, uuid.UUID(claim_id),
                )

        return {
            "claim_id":     str(row["claim_id"]),
            "claim_number": row["claim_number"],
            "status":       row["status"],
            "total_amount": total,
            "items_created":len(items_created),
        }

    async def submit_claim(self, claim_id: str, tenant_id: str) -> dict:
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                "SELECT * FROM expense_claims WHERE claim_id = $1 AND tenant_id = $2",
                uuid.UUID(claim_id), tenant_id,
            )
            if not row:
                raise ValueError("Claim not found")
            if row["status"] != "draft":
                raise ValueError(f"Cannot submit claim in status: {row['status']}")

            # Validate all items have receipts if required
            missing_receipts = await conn.fetch(
                """SELECT ei.item_id FROM expense_line_items ei
                   JOIN expense_categories ec ON ec.category_id = ei.category_id
                   WHERE ei.claim_id = $1 AND ec.requires_receipt = TRUE AND ei.receipt_url IS NULL""",
                uuid.UUID(claim_id),
            )
            if missing_receipts:
                raise ValueError(f"{len(missing_receipts)} line items missing required receipts")

            await conn.execute(
                """UPDATE expense_claims
                   SET status = 'submitted', submitted_at = NOW(), updated_at = NOW()
                   WHERE claim_id = $1""",
                uuid.UUID(claim_id),
            )

        return {"claim_id": claim_id, "status": "submitted"}

    async def approve_claim(
        self,
        claim_id:     str,
        tenant_id:    str,
        approved_by:  str,
        approve:      bool,
        notes:        str = "",
    ) -> dict:
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                "SELECT * FROM expense_claims WHERE claim_id = $1 AND tenant_id = $2",
                uuid.UUID(claim_id), tenant_id,
            )
            if not row:
                raise ValueError("Claim not found")
            if row["status"] not in ("submitted", "under_review"):
                raise ValueError(f"Claim in wrong status for approval: {row['status']}")

            if approve:
                new_status = "approved"
                await conn.execute(
                    """UPDATE expense_claims
                       SET status = 'approved', approved_by = $1, approved_at = NOW(),
                           review_notes = $2, updated_at = NOW()
                       WHERE claim_id = $3""",
                    uuid.UUID(approved_by), notes, uuid.UUID(claim_id),
                )
                # Auto-post to GL
                gl_result = await self._post_expense_to_gl(conn, row)
                if gl_result:
                    await conn.execute(
                        "UPDATE expense_claims SET gl_journal_id = $1 WHERE claim_id = $2",
                        uuid.UUID(gl_result), uuid.UUID(claim_id),
                    )
            else:
                new_status = "rejected"
                await conn.execute(
                    """UPDATE expense_claims
                       SET status = 'rejected', reviewed_by = $1, reviewed_at = NOW(),
                           rejection_reason = $2, updated_at = NOW()
                       WHERE claim_id = $3""",
                    uuid.UUID(approved_by), notes, uuid.UUID(claim_id),
                )

        return {"claim_id": claim_id, "status": new_status}

    async def _post_expense_to_gl(self, conn, claim) -> Optional[str]:
        """Auto-post approved expense to GL as debit to expense accounts, credit to accrued payables."""
        try:
            journal_id = str(uuid.uuid4())

            # Find default expense payable account
            payable_acct = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '2100' LIMIT 1",
                claim["tenant_id"],
            )
            if not payable_acct:
                logger.error(f"Default payable account 2100 not found for tenant {claim['tenant_id']}")
                return None

            count = await conn.fetchval(
                "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1",
                claim["tenant_id"],
            )
            entry_number = f"EXP-{(count or 0) + 1:06d}"
            date_val = date.today()
            period = date_val.strftime("%Y-%m")
            total_amount = float(claim["total_amount"])

            await conn.execute(
                """INSERT INTO gl_journal_entries
                   (journal_id, tenant_id, entry_number, date, period, narration, reference, source, source_id, total_debit, total_credit, status, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'expense_claim', $8, $9, $9, 'posted', 'system')""",
                uuid.UUID(journal_id),
                claim["tenant_id"],
                entry_number,
                date_val,
                period,
                f"Expense claim {claim['claim_number']} - {claim['title']}",
                claim["claim_number"],
                str(claim["claim_id"]),
                total_amount,
            )

            # Get line items with their GL accounts
            items = await conn.fetch(
                """SELECT ei.*, ec.gl_account_id
                   FROM expense_line_items ei
                   LEFT JOIN expense_categories ec ON ec.category_id = ei.category_id
                   WHERE ei.claim_id = $1""",
                claim["claim_id"],
            )

            line_num = 1
            for item in items:
                # Find expense account (fallback to default 6000 if not mapped)
                expense_acct = item["gl_account_id"]
                if not expense_acct:
                    fallback = await conn.fetchrow(
                        "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '6000' LIMIT 1",
                        claim["tenant_id"],
                    )
                    expense_acct = fallback["account_id"] if fallback else None

                if expense_acct:
                    await conn.execute(
                        """INSERT INTO gl_journal_lines
                           (line_id, journal_id, account_id, debit, credit, description, line_order)
                           VALUES ($1, $2, $3, $4, 0, $5, $6)""",
                        uuid.uuid4(),
                        uuid.UUID(journal_id),
                        expense_acct,
                        float(item["amount"]),
                        item["description"],
                        line_num,
                    )
                    
                    # Update balances for debit account
                    await conn.execute(
                        """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                           VALUES ($1, $2, $3, $4, 0, $5)
                           ON CONFLICT (account_id, period) DO UPDATE SET
                               total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                               closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                               updated_at      = NOW()""",
                        claim["tenant_id"],
                        expense_acct,
                        period,
                        float(item["amount"]),
                        float(item["amount"]),
                    )
                    line_num += 1

            # Credit to payable
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, 0, $4, $5, $6)""",
                uuid.uuid4(),
                uuid.UUID(journal_id),
                payable_acct["account_id"],
                total_amount,
                f"Accrued payable - {claim['claim_number']}",
                line_num,
            )

            # Update balances for credit account
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, 0, $4, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance - EXCLUDED.total_credit,
                       updated_at      = NOW()""",
                claim["tenant_id"],
                payable_acct["account_id"],
                period,
                total_amount,
                -total_amount,
            )

            return journal_id
        except Exception as e:
            logger.error(f"Expense GL posting failed: {e}")
            return None

    async def get_claims(
        self,
        tenant_id:   str,
        status:      str = None,
        employee_id: str = None,
        page:        int = 1,
        limit:       int = 20,
    ) -> dict:
        conditions = ["ec.tenant_id = $1"]
        params     = [tenant_id]
        idx        = 2

        if status:
            conditions.append(f"ec.status = ${idx}"); params.append(status); idx += 1
        if employee_id:
            conditions.append(f"ec.employee_id = ${idx}"); params.append(uuid.UUID(employee_id)); idx += 1

        where = " AND ".join(conditions)
        offset = (page - 1) * limit

        async with self.db.acquire() as conn:
            rows = await conn.fetch(
                f"""SELECT ec.*, COUNT(ei.item_id) as item_count
                    FROM expense_claims ec
                    LEFT JOIN expense_line_items ei ON ei.claim_id = ec.claim_id
                    WHERE {where}
                    GROUP BY ec.claim_id
                    ORDER BY ec.created_at DESC
                    LIMIT ${idx} OFFSET ${idx+1}""",
                *params, limit, offset,
            )
            total = await conn.fetchval(
                f"SELECT COUNT(*) FROM expense_claims ec WHERE {where}", *params,
            )

        return {
            "claims": [dict(r) for r in rows],
            "total":  total,
            "page":   page,
        }
