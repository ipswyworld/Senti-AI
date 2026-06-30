# senti_ml/business/budget_engine.py
# Budget vs Actual tracker

import uuid, logging
from datetime import datetime, timezone, date
from typing import Optional
import asyncpg

logger = logging.getLogger("business.budget")

MONTH_COLS = ["jan","feb","mar","apr","may","jun","jul","aug","sep","oct","nov","dec"]


class BudgetEngine:
    """
    Budget vs Actual analysis engine.
    Pulls actuals from GL journal lines and compares against budget allocations.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_budget(
        self,
        tenant_id:   str,
        name:        str,
        fiscal_year: int,
        period_type: str = "annual",
        lines:       list = None,
        created_by:  str = None,
    ) -> dict:
        budget_id = str(uuid.uuid4())
        async with self.db.acquire() as conn:
            await conn.execute(
                """INSERT INTO budgets (budget_id, tenant_id, name, fiscal_year, period_type, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6)""",
                uuid.UUID(budget_id), tenant_id, name, fiscal_year, period_type,
                uuid.UUID(created_by) if created_by else None,
            )

            total = 0.0
            if lines:
                for line in lines:
                    monthly = [float(line.get(f"{m}_amount", 0)) for m in MONTH_COLS]
                    await conn.execute(
                        f"""INSERT INTO budget_lines
                           (line_id, budget_id, gl_account_id, account_name,
                            {','.join(f'{m}_amount' for m in MONTH_COLS)})
                           VALUES ($1,$2,$3,$4,{','.join(f'${i+5}' for i in range(12))})""",
                        uuid.UUID(str(uuid.uuid4())), uuid.UUID(budget_id),
                        uuid.UUID(line["gl_account_id"]) if line.get("gl_account_id") else None,
                        line.get("account_name", ""),
                        *monthly,
                    )
                    total += sum(monthly)

            await conn.execute(
                "UPDATE budgets SET total_budget = $1 WHERE budget_id = $2",
                total, uuid.UUID(budget_id),
            )

        return {"budget_id": budget_id, "name": name, "total_budget": total}

    async def get_budget_vs_actual(
        self,
        tenant_id:   str,
        budget_id:   str,
        month_start: int = 1,
        month_end:   int = 12,
    ) -> dict:
        """
        Compare budget lines against actual GL movements.
        Returns variance analysis per account per month.
        """
        async with self.db.acquire() as conn:
            budget = await conn.fetchrow(
                "SELECT * FROM budgets WHERE budget_id = $1 AND tenant_id = $2",
                uuid.UUID(budget_id), tenant_id,
            )
            if not budget:
                raise ValueError("Budget not found")

            lines = await conn.fetch(
                "SELECT * FROM budget_lines WHERE budget_id = $1 ORDER BY account_name",
                uuid.UUID(budget_id),
            )

            result_lines = []
            for line in lines:
                # Get actual GL movements for this account and fiscal year
                actuals = await conn.fetch(
                    """SELECT
                       EXTRACT(MONTH FROM je.date)::INT as month,
                       SUM(jl.debit - jl.credit) as net_amount
                       FROM gl_journal_lines jl
                       JOIN gl_journal_entries je ON je.journal_id = jl.journal_id
                       WHERE jl.account_id = $1
                       AND je.tenant_id = $2
                       AND je.status = 'posted'
                       AND EXTRACT(YEAR FROM je.date)::INT = $3
                       AND EXTRACT(MONTH FROM je.date)::INT BETWEEN $4 AND $5
                       GROUP BY EXTRACT(MONTH FROM je.date)::INT""",
                    uuid.UUID(str(line["gl_account_id"])), tenant_id,
                    budget["fiscal_year"], month_start, month_end,
                )
                actual_by_month = {r["month"]: float(r["net_amount"] or 0) for r in actuals}

                monthly_analysis = []
                total_budget = 0.0
                total_actual = 0.0

                for i, month_name in enumerate(MONTH_COLS, 1):
                    if i < month_start or i > month_end:
                        continue
                    budget_amt = float(line[f"{month_name}_amount"] or 0)
                    actual_amt = actual_by_month.get(i, 0.0)
                    variance   = actual_amt - budget_amt
                    variance_pct = (variance / budget_amt * 100) if budget_amt != 0 else 0

                    total_budget += budget_amt
                    total_actual += actual_amt

                    monthly_analysis.append({
                        "month":        i,
                        "month_name":   month_name.upper(),
                        "budget":       round(budget_amt, 2),
                        "actual":       round(actual_amt, 2),
                        "variance":     round(variance, 2),
                        "variance_pct": round(variance_pct, 1),
                        "over_budget":  variance > 0,
                    })

                result_lines.append({
                    "gl_account_id": str(line["gl_account_id"]),
                    "account_name":  line["account_name"],
                    "total_budget":  round(total_budget, 2),
                    "total_actual":  round(total_actual, 2),
                    "total_variance":round(total_actual - total_budget, 2),
                    "utilization_pct": round(total_actual / total_budget * 100, 1) if total_budget else 0,
                    "monthly":       monthly_analysis,
                })

        return {
            "budget_id":    budget_id,
            "name":         budget["name"],
            "fiscal_year":  budget["fiscal_year"],
            "status":       budget["status"],
            "lines":        result_lines,
            "summary": {
                "total_budget": sum(l["total_budget"] for l in result_lines),
                "total_actual": sum(l["total_actual"] for l in result_lines),
                "total_variance":sum(l["total_variance"] for l in result_lines),
            },
        }

    async def activate_budget(self, budget_id: str, tenant_id: str, approved_by: str) -> dict:
        async with self.db.acquire() as conn:
            await conn.execute(
                "UPDATE budgets SET status = 'active', approved_by = $1, approved_at = NOW() WHERE budget_id = $2 AND tenant_id = $3",
                uuid.UUID(approved_by), uuid.UUID(budget_id), tenant_id,
            )
        return {"budget_id": budget_id, "status": "active"}
