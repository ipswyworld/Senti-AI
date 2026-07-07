# senti_ml/business/credit/engine.py

import uuid, logging
from datetime import date, timedelta
from decimal import Decimal
from typing import Optional
import asyncpg

from ..gl.engine import d

logger = logging.getLogger("credit_engine")


class CreditEngine:
    """
    Credit intelligence engine.
    Scores customers based on payment history, invoice aging,
    outstanding balance vs credit limit, and frequency of late payments.
    Scores are on a 0-1000 scale (higher = lower risk).
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def score_customer(self, customer_id: str, tenant_id: str) -> dict:
        """
        Score a customer's creditworthiness.
        Returns score (0-1000), risk_rating, and detailed factors.
        """
        # Payment history — paid invoices
        paid = await self.db.fetch(
            """SELECT ci.total, ci.amount_paid, ci.due_date,
                      (SELECT MAX(cp.date) FROM canonical_payments cp WHERE cp.invoice_id = ci.canonical_id) AS paid_date
               FROM canonical_invoices ci
               WHERE ci.customer_id = $1 AND ci.tenant_id = $2
                 AND ci.status IN ('paid', 'partial')
               ORDER BY ci.date DESC LIMIT 24""",
            uuid.UUID(customer_id), tenant_id,
        )

        # Outstanding invoices
        outstanding = await self.db.fetch(
            """SELECT total, balance, due_date, status
               FROM canonical_invoices
               WHERE customer_id = $1 AND tenant_id = $2
                 AND status IN ('sent','partial','overdue')""",
            uuid.UUID(customer_id), tenant_id,
        )

        # Compute scoring factors
        on_time_count    = 0
        late_count       = 0
        total_late_days  = 0
        total_paid       = Decimal("0.00")

        for inv in paid:
            if inv["paid_date"] and inv["due_date"]:
                days_late = (inv["paid_date"].date() - inv["due_date"]).days
                if days_late <= 0:
                    on_time_count += 1
                else:
                    late_count       += 1
                    total_late_days  += days_late
            total_paid += d(inv["amount_paid"])

        total_outstanding = sum(d(i["balance"]) for i in outstanding)
        overdue_count     = sum(1 for i in outstanding if i["status"] == "overdue")
        max_days_overdue  = 0
        today             = date.today()
        for inv in outstanding:
            if inv["due_date"] and inv["status"] == "overdue":
                days = (today - inv["due_date"]).days
                max_days_overdue = max(max_days_overdue, days)

        total_invoices = on_time_count + late_count
        on_time_rate   = (on_time_count / total_invoices * 100) if total_invoices > 0 else 100.0
        avg_days_late  = (total_late_days / late_count) if late_count > 0 else 0

        # Scoring model (0-1000)
        score = 1000

        # Payment timeliness (0-400 points)
        score -= int((100 - on_time_rate) * 4)

        # Average days late penalty (-10 per day avg, up to -200)
        score -= min(200, int(avg_days_late * 10))

        # Overdue invoices now (-50 per overdue invoice, up to -200)
        score -= min(200, overdue_count * 50)

        # Max days currently overdue (-1 per day, up to -200)
        score -= min(200, max_days_overdue)

        score = max(0, min(1000, score))

        risk_rating = (
            "low"       if score >= 750 else
            "medium"    if score >= 500 else
            "high"      if score >= 250 else
            "very_high"
        )

        # Persist/update profile
        existing = await self.db.fetchrow(
            "SELECT profile_id FROM credit_profiles WHERE customer_id = $1 AND tenant_id = $2",
            uuid.UUID(customer_id), tenant_id,
        )

        if existing:
            await self.db.execute(
                """UPDATE credit_profiles SET
                   credit_score = $1, risk_rating = $2, outstanding = $3,
                   days_overdue = $4, last_scored_at = NOW(), updated_at = NOW()
                   WHERE customer_id = $5 AND tenant_id = $6""",
                score, risk_rating, float(total_outstanding),
                max_days_overdue, uuid.UUID(customer_id), tenant_id,
            )
        else:
            await self.db.execute(
                """INSERT INTO credit_profiles
                   (tenant_id, customer_id, credit_score, risk_rating, outstanding, days_overdue, last_scored_at)
                   VALUES ($1, $2, $3, $4, $5, $6, NOW())""",
                tenant_id, uuid.UUID(customer_id), score, risk_rating,
                float(total_outstanding), max_days_overdue,
            )

        return {
            "customer_id":     customer_id,
            "score":           score,
            "risk_rating":     risk_rating,
            "on_time_rate":    round(on_time_rate, 1),
            "avg_days_late":   round(avg_days_late, 1),
            "max_days_overdue":max_days_overdue,
            "total_outstanding":float(total_outstanding),
            "overdue_invoices": overdue_count,
            "invoices_scored":  total_invoices,
        }

    async def set_credit_limit(
        self,
        customer_id:  str,
        tenant_id:    str,
        credit_limit: Decimal,
        set_by:       str,
    ) -> dict:
        profile = await self.db.fetchrow(
            "SELECT profile_id, credit_score FROM credit_profiles WHERE customer_id = $1 AND tenant_id = $2",
            uuid.UUID(customer_id), tenant_id,
        )
        outstanding = await self.db.fetchval(
            "SELECT COALESCE(SUM(balance), 0) FROM canonical_invoices WHERE customer_id = $1 AND tenant_id = $2 AND status IN ('sent','partial','overdue')",
            uuid.UUID(customer_id), tenant_id,
        )
        available = credit_limit - d(outstanding or 0)

        if profile:
            await self.db.execute(
                "UPDATE credit_profiles SET credit_limit = $1, available_credit = $2, updated_at = NOW() WHERE customer_id = $3 AND tenant_id = $4",
                float(credit_limit), float(available), uuid.UUID(customer_id), tenant_id,
            )
        else:
            await self.db.execute(
                """INSERT INTO credit_profiles (tenant_id, customer_id, credit_limit, available_credit, outstanding)
                   VALUES ($1, $2, $3, $4, $5)""",
                tenant_id, uuid.UUID(customer_id),
                float(credit_limit), float(available), float(outstanding or 0),
            )

        return {
            "customer_id":    customer_id,
            "credit_limit":   float(credit_limit),
            "outstanding":    float(outstanding or 0),
            "available":      float(available),
            "set_by":         set_by,
        }

    async def check_credit_availability(
        self,
        customer_id: str,
        tenant_id:   str,
        requested:   Decimal,
    ) -> dict:
        profile = await self.db.fetchrow(
            "SELECT credit_limit, available_credit, credit_score, risk_rating FROM credit_profiles WHERE customer_id = $1 AND tenant_id = $2",
            uuid.UUID(customer_id), tenant_id,
        )
        if not profile:
            return {"approved": False, "reason": "No credit profile found"}

        available = d(profile["available_credit"])
        approved  = available >= requested and profile["risk_rating"] not in ("very_high",)

        return {
            "approved":        approved,
            "requested":       float(requested),
            "available":       float(available),
            "credit_limit":    float(profile["credit_limit"]),
            "credit_score":    profile["credit_score"],
            "risk_rating":     profile["risk_rating"],
            "reason":          None if approved else f"Insufficient credit ({float(available)} available) or high risk rating",
        }
