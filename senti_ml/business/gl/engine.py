# senti_ml/business/gl/engine.py
# Double-entry GL engine - authoritative accounting core

import uuid, logging
from datetime import date, datetime, timezone
from decimal import Decimal, ROUND_HALF_UP
from typing import Optional
import asyncpg

logger = logging.getLogger("gl_engine")

PENNY = Decimal("0.01")


def d(val) -> Decimal:
    """Safe Decimal conversion."""
    try:
        return Decimal(str(val or 0)).quantize(PENNY, rounding=ROUND_HALF_UP)
    except Exception:
        return Decimal("0.00")


class GLEngine:
    """
    Double-entry GL engine.
    Every financial event in Senti that touches money MUST
    pass through here. No exceptions.

    Invariant: sum(debits) == sum(credits) on every journal entry.
    Violation raises ValueError - the entry is never persisted.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    # -- ACCOUNT MANAGEMENT ----------------------------------------

    async def provision_chart_of_accounts(self, tenant_id: str, industry: str = "all") -> int:
        """
        Seed the Kenya standard chart of accounts for a new tenant.
        Called at tenant onboarding. Returns number of accounts created.
        """
        templates = await self.db.fetch(
            """SELECT * FROM gl_account_templates
               WHERE (industry = $1 OR industry = 'all') AND country = 'KE'
               ORDER BY sort_order""",
            industry,
        )
        count = 0
        for t in templates:
            await self.db.execute(
                """INSERT INTO gl_accounts
                   (tenant_id, code, name, account_type, account_subtype,
                    normal_balance, is_system, currency)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'KES')
                   ON CONFLICT (tenant_id, code) DO NOTHING""",
                tenant_id, t["code"], t["name"], t["account_type"],
                t["account_subtype"], t["normal_balance"], t["is_system"],
            )
            count += 1
        logger.info(f"Provisioned {count} GL accounts for tenant {tenant_id}")
        return count

    async def get_account_by_code(self, tenant_id: str, code: str) -> Optional[dict]:
        row = await self.db.fetchrow(
            "SELECT * FROM gl_accounts WHERE tenant_id = $1 AND code = $2 AND is_active = TRUE",
            tenant_id, code,
        )
        return dict(row) if row else None

    async def get_account_balance(self, account_id: str, period: str = None) -> Decimal:
        """Get current or period balance for an account."""
        if period:
            row = await self.db.fetchrow(
                "SELECT closing_balance FROM gl_account_balances WHERE account_id = $1 AND period = $2",
                uuid.UUID(account_id), period,
            )
            return d(row["closing_balance"]) if row else Decimal("0.00")

        # Sum all posted journal lines
        row = await self.db.fetchrow(
            """SELECT COALESCE(SUM(jl.debit - jl.credit), 0) AS balance
               FROM gl_journal_lines jl
               JOIN gl_journal_entries je ON je.journal_id = jl.journal_id
               WHERE jl.account_id = $1 AND je.status = 'posted'""",
            uuid.UUID(account_id),
        )
        return d(row["balance"]) if row else Decimal("0.00")

    # -- JOURNAL ENTRY ---------------------------------------------

    async def post_journal_entry(
        self,
        tenant_id:  str,
        date_val:   date,
        narration:  str,
        lines:      list[dict],   # [{account_code, debit, credit, description}]
        source:     str = "manual",
        source_id:  str = None,
        reference:  str = None,
        created_by: str = None,
    ) -> str:
        """
        Post a balanced double-entry journal entry.
        lines: list of {account_code, debit, credit, description}
        Returns journal_id.
        Raises ValueError if debits != credits.
        """
        total_debit  = sum(d(ln.get("debit",  0)) for ln in lines)
        total_credit = sum(d(ln.get("credit", 0)) for ln in lines)

        if total_debit != total_credit:
            raise ValueError(
                f"Journal entry out of balance: debit={total_debit} credit={total_credit} "
                f"difference={abs(total_debit - total_credit)}"
            )
        if total_debit == Decimal("0.00"):
            raise ValueError("Journal entry has zero value - nothing to post")

        period       = date_val.strftime("%Y-%m")
        journal_id   = str(uuid.uuid4())
        entry_number = await self._next_entry_number(tenant_id)

        async with self.db.acquire() as conn:
            async with conn.transaction():
                await conn.execute(
                    """INSERT INTO gl_journal_entries
                       (journal_id, tenant_id, entry_number, date, period, narration,
                        reference, source, source_id, total_debit, total_credit,
                        status, created_by)
                       VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'posted', $12)""",
                    uuid.UUID(journal_id), tenant_id, entry_number, date_val, period,
                    narration, reference, source, source_id,
                    float(total_debit), float(total_credit), created_by,
                )

                for i, ln in enumerate(lines):
                    account = await conn.fetchrow(
                        "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = $2",
                        tenant_id, ln["account_code"],
                    )
                    if not account:
                        raise ValueError(f"Account not found: {ln['account_code']}")

                    await conn.execute(
                        """INSERT INTO gl_journal_lines
                           (journal_id, account_id, debit, credit, description, line_order)
                           VALUES ($1, $2, $3, $4, $5, $6)""",
                        uuid.UUID(journal_id), account["account_id"],
                        float(d(ln.get("debit",  0))),
                        float(d(ln.get("credit", 0))),
                        ln.get("description", narration), i,
                    )

                # Update materialized balances
                await self._update_balances(conn, tenant_id, period, lines)

        logger.info(f"GL posted: {entry_number} | {narration} | DR={total_debit} CR={total_credit}")
        return journal_id

    async def reverse_journal_entry(self, journal_id: str, reason: str, created_by: str = None) -> str:
        """Create a reversing entry. Returns new journal_id."""
        original = await self.db.fetchrow(
            "SELECT * FROM gl_journal_entries WHERE journal_id = $1 AND status = 'posted'",
            uuid.UUID(journal_id),
        )
        if not original:
            raise ValueError(f"Journal entry {journal_id} not found or not posted")

        lines = await self.db.fetch(
            """SELECT jl.*, ga.code as account_code
               FROM gl_journal_lines jl
               JOIN gl_accounts ga ON ga.account_id = jl.account_id
               WHERE jl.journal_id = $1""",
            uuid.UUID(journal_id),
        )

        # Swap debits and credits
        reversal_lines = [
            {
                "account_code": ln["account_code"],
                "debit":        ln["credit"],
                "credit":       ln["debit"],
                "description":  f"Reversal: {ln['description'] or ''}",
            }
            for ln in lines
        ]

        reversal_id = await self.post_journal_entry(
            tenant_id  = original["tenant_id"],
            date_val   = date.today(),
            narration  = f"Reversal of {original['entry_number']}: {reason}",
            lines      = reversal_lines,
            source     = "reversal",
            source_id  = journal_id,
            created_by = created_by,
        )

        await self.db.execute(
            "UPDATE gl_journal_entries SET status = 'reversed', reversed_by = $1 WHERE journal_id = $2",
            uuid.UUID(reversal_id), uuid.UUID(journal_id),
        )
        return reversal_id

    # -- FINANCIAL STATEMENTS --------------------------------------

    async def trial_balance(self, tenant_id: str, period: str = None) -> dict:
        """Generate trial balance. Period = YYYY-MM or None for all-time."""
        if period:
            rows = await self.db.fetch(
                """SELECT ga.code, ga.name, ga.account_type, ga.normal_balance,
                          COALESCE(gab.total_debit, 0) AS total_debit,
                          COALESCE(gab.total_credit, 0) AS total_credit,
                          COALESCE(gab.closing_balance, 0) AS balance
                   FROM gl_accounts ga
                   LEFT JOIN gl_account_balances gab ON gab.account_id = ga.account_id AND gab.period = $2
                   WHERE ga.tenant_id = $1 AND ga.is_active = TRUE
                   ORDER BY ga.code""",
                tenant_id, period,
            )
        else:
            rows = await self.db.fetch(
                """SELECT ga.code, ga.name, ga.account_type, ga.normal_balance,
                          COALESCE(SUM(jl.debit), 0)  AS total_debit,
                          COALESCE(SUM(jl.credit), 0) AS total_credit,
                          COALESCE(SUM(jl.debit - jl.credit), 0) AS balance
                   FROM gl_accounts ga
                   LEFT JOIN gl_journal_lines jl ON jl.account_id = ga.account_id
                   LEFT JOIN gl_journal_entries je ON je.journal_id = jl.journal_id AND je.status = 'posted'
                   WHERE ga.tenant_id = $1 AND ga.is_active = TRUE
                   GROUP BY ga.account_id, ga.code, ga.name, ga.account_type, ga.normal_balance
                   ORDER BY ga.code""",
                tenant_id,
            )

        accounts     = [dict(r) for r in rows]
        total_debit  = sum(d(r["total_debit"])  for r in accounts)
        total_credit = sum(d(r["total_credit"]) for r in accounts)

        return {
            "period":       period or "all-time",
            "accounts":     accounts,
            "total_debit":  float(total_debit),
            "total_credit": float(total_credit),
            "balanced":     total_debit == total_credit,
        }

    async def income_statement(self, tenant_id: str, period_from: str, period_to: str) -> dict:
        """Generate P&L for a date range."""
        rows = await self.db.fetch(
            """SELECT ga.code, ga.name, ga.account_type, ga.account_subtype,
                      COALESCE(SUM(jl.debit - jl.credit), 0) AS net_movement
               FROM gl_accounts ga
               JOIN gl_journal_lines jl ON jl.account_id = ga.account_id
               JOIN gl_journal_entries je ON je.journal_id = jl.journal_id
               WHERE ga.tenant_id = $1
                 AND ga.account_type IN ('revenue', 'expense')
                 AND je.status = 'posted'
                 AND je.period >= $2 AND je.period <= $3
               GROUP BY ga.account_id, ga.code, ga.name, ga.account_type, ga.account_subtype
               ORDER BY ga.code""",
            tenant_id, period_from, period_to,
        )

        revenue  = [r for r in rows if r["account_type"] == "revenue"]
        expenses = [r for r in rows if r["account_type"] == "expense"]

        # Revenue accounts have credit normal balance - negate net_movement
        total_revenue  = sum(d(-r["net_movement"]) for r in revenue)
        total_cogs     = sum(d(r["net_movement"])  for r in expenses if r["account_subtype"] == "cogs")
        gross_profit   = total_revenue - total_cogs
        total_opex     = sum(d(r["net_movement"])  for r in expenses if r["account_subtype"] != "cogs" and r["account_subtype"] != "tax")
        ebit           = gross_profit - total_opex
        total_tax      = sum(d(r["net_movement"])  for r in expenses if r["account_subtype"] == "tax")
        net_profit     = ebit - total_tax

        return {
            "period_from":   period_from,
            "period_to":     period_to,
            "revenue":       [dict(r) for r in revenue],
            "total_revenue": float(total_revenue),
            "cogs":          [r for r in [dict(r) for r in expenses] if r["account_subtype"] == "cogs"],
            "total_cogs":    float(total_cogs),
            "gross_profit":  float(gross_profit),
            "gross_margin":  float(gross_profit / total_revenue * 100) if total_revenue else 0,
            "opex":          [r for r in [dict(r) for r in expenses] if r["account_subtype"] not in ("cogs","tax")],
            "total_opex":    float(total_opex),
            "ebit":          float(ebit),
            "tax":           float(total_tax),
            "net_profit":    float(net_profit),
            "net_margin":    float(net_profit / total_revenue * 100) if total_revenue else 0,
        }

    async def balance_sheet(self, tenant_id: str, as_at_period: str) -> dict:
        """Generate balance sheet as at end of period."""
        rows = await self.db.fetch(
            """SELECT ga.code, ga.name, ga.account_type, ga.account_subtype, ga.normal_balance,
                      COALESCE(SUM(jl.debit - jl.credit), 0) AS net_movement
               FROM gl_accounts ga
               JOIN gl_journal_lines jl ON jl.account_id = ga.account_id
               JOIN gl_journal_entries je ON je.journal_id = jl.journal_id
               WHERE ga.tenant_id = $1
                 AND ga.account_type IN ('asset','liability','equity')
                 AND je.status = 'posted'
                 AND je.period <= $2
               GROUP BY ga.account_id, ga.code, ga.name, ga.account_type, ga.account_subtype, ga.normal_balance
               ORDER BY ga.code""",
            tenant_id, as_at_period,
        )

        assets      = [r for r in rows if r["account_type"] == "asset"]
        liabilities = [r for r in rows if r["account_type"] == "liability"]
        equity      = [r for r in rows if r["account_type"] == "equity"]

        total_assets      = sum(d(r["net_movement"])  for r in assets)
        total_liabilities = sum(d(-r["net_movement"]) for r in liabilities)
        total_equity      = sum(d(-r["net_movement"]) for r in equity)

        return {
            "as_at":            as_at_period,
            "assets":           [dict(r) for r in assets],
            "total_assets":     float(total_assets),
            "liabilities":      [dict(r) for r in liabilities],
            "total_liabilities":float(total_liabilities),
            "equity":           [dict(r) for r in equity],
            "total_equity":     float(total_equity),
            "balanced":         abs(total_assets - (total_liabilities + total_equity)) < Decimal("0.01"),
        }

    # -- HELPERS ---------------------------------------------------

    async def _next_entry_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1", tenant_id
        )
        return f"JNL-{(count or 0) + 1:06d}"

    async def _update_balances(self, conn, tenant_id: str, period: str, lines: list[dict]):
        """Incrementally update gl_account_balances for affected accounts."""
        for ln in lines:
            account = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = $2",
                tenant_id, ln["account_code"],
            )
            if not account:
                continue
            debit  = float(d(ln.get("debit",  0)))
            credit = float(d(ln.get("credit", 0)))
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, $4, $5, $6)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_debit     = gl_account_balances.total_debit  + EXCLUDED.total_debit,
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance + ($4 - $5),
                       updated_at      = NOW()""",
                tenant_id, account["account_id"], period, debit, credit, debit - credit,
            )
