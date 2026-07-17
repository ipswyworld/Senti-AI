"""
temporal/solver.py - Temporal Reasoning Solver.
Deterministic reference clock based reasoning, resolving durations, recurrence, and time-boundaries.

Final Remediation Part 1: this used to hardcode a placeholder note
("platform/chronos has no HTTP endpoint yet") because platform/chronos
(the real deterministic time engine - business_day.rs, holidays/*.rs,
all real, confirmed by reading them in full) had no HTTP surface. That
gap is now closed: core/api/src/chronos_policy.rs exposes
GET /api/v2/chronos/business-day?date=...&country=... over
senti_chronos::business_day's already-real functions. This module now
calls it whenever a caller supplies a `date`/`country` (same "optional
pre-computed input" pattern reasoning/financial/solver.py already uses
for fee_result - business-day computation is deterministic, not a
model call, so it's an opt-in parameter, not a query-text-parsing
guess). Falls back to the plain system-clock report (no HTTP call)
when no date/country is supplied, since not every temporal query is
about business-day math.
"""
import os
from datetime import datetime, timezone
from typing import Optional

import httpx

from reasoning import ReasoningResult, ReasoningMode, ReasoningError

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class TemporalSolver:
    """
    Structured solver for Temporal Reasoning.
    Deterministic system clock (UTC), not a model inference. Real
    business-day/holiday-calendar math when date+country are supplied,
    via platform/chronos over HTTP - not reimplemented here.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.TEMPORAL

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
        date: Optional[str] = None,
        country: Optional[str] = None,
    ) -> ReasoningResult:
        now = datetime.now(timezone.utc)

        if date and country:
            try:
                async with httpx.AsyncClient(timeout=timeout_secs) as client:
                    r = await client.get(
                        f"{CORE_API_URL.rstrip('/')}/api/v2/chronos/business-day",
                        params={"date": date, "country": country},
                    )
                    r.raise_for_status()
                    biz = r.json()
                return ReasoningResult(
                    mode=self.mode,
                    decision_draft=(
                        f"{date} in {country}: "
                        f"{'a business day' if biz['is_business_day'] else 'NOT a business day'} "
                        f"(next business day: {biz['next_business_day']}, "
                        f"previous: {biz['prev_business_day']})"
                    ),
                    justification=(
                        f"Real business-day/holiday calendar computation via "
                        f"platform/chronos (senti_chronos::business_day, real "
                        f"per-country holiday tables). Query: '{query}'. Context: '{context}'."
                    ),
                    confidence=1.0,
                    evidence=[
                        f"chronos_business_day={biz['is_business_day']}",
                        f"chronos_next_business_day={biz['next_business_day']}",
                        f"chronos_prev_business_day={biz['prev_business_day']}",
                    ],
                    model_version="chronos-business-day-v1",
                )
            except httpx.HTTPError as e:
                raise ReasoningError(f"platform/chronos business-day lookup failed for {date}/{country}: {e}") from e

        # No date/country supplied - plain deterministic clock report,
        # exactly the same shape this solver always returned.
        return ReasoningResult(
            mode=self.mode,
            decision_draft=f"Current reference time: {now.isoformat()}",
            justification=(
                f"Deterministic system clock (UTC). Query: '{query}'. Context: '{context}'. "
                "Pass date= and country= to get real business-day/holiday "
                "calendar reasoning via platform/chronos instead of a plain "
                "clock reading."
            ),
            confidence=1.0,
            evidence=[f"system_clock_utc={now.isoformat()}"],
            model_version="deterministic-clock-v1",
        )
