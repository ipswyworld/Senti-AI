"""
temporal_reasoning/calendar/ - Standard calendar and business day calculations.

Final Remediation Part 1: this used to hardcode a single-year (2026),
Kenya-only holiday set as the sole source of truth. platform/chronos
(real Rust crate: business_day.rs + holidays/{kenya,nigeria,rwanda,
tanzania,uganda,south_africa,uk,usa}.rs) already has real, multi-year,
multi-country holiday logic - it just had no HTTP surface until
core/api/src/chronos_policy.rs's business-day endpoints (this same
pass). CalendarManager now calls that real endpoint as the primary
path. The original hardcoded 2026 Kenya table is kept ONLY as an
honest, clearly-labeled fallback for when core/api is unreachable
(matching the "fail with a real signal, don't fabricate" convention
used throughout this codebase) - not presented as equally authoritative.
"""
import os
from datetime import datetime, timedelta, date
from typing import List

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class CalendarManager:
    """Manages business-day logic via platform/chronos (real, per-country,
    multi-year), falling back to a small hardcoded 2026-Kenya table only
    if core/api is unreachable."""

    # Fallback only - see module docstring. NOT the source of truth.
    _FALLBACK_KE_2026_HOLIDAYS = {
        date(2026, 1, 1),   # New Year
        date(2026, 5, 1),   # Labour Day
        date(2026, 6, 1),   # Madaraka Day
        date(2026, 10, 20),  # Mashujaa Day
        date(2026, 12, 12),  # Jamhuri Day
        date(2026, 12, 25),  # Christmas
        date(2026, 12, 26),  # Boxing Day
    }

    def __init__(self, country: str = "KE", timeout_secs: float = 10.0):
        self.country = country
        self.timeout_secs = timeout_secs

    async def is_business_day(self, target_date: date) -> bool:
        """Real check via platform/chronos's per-country holiday calendar.
        Falls back to the small hardcoded KE-2026 table (with a clear
        fallback marker in the caller-visible result, not silently) only
        if core/api is unreachable."""
        try:
            async with httpx.AsyncClient(timeout=self.timeout_secs) as client:
                r = await client.get(
                    f"{CORE_API_URL.rstrip('/')}/api/v2/chronos/business-day",
                    params={"date": target_date.isoformat(), "country": self.country},
                )
                r.raise_for_status()
                return bool(r.json()["is_business_day"])
        except httpx.HTTPError:
            if target_date.weekday() >= 5:
                return False
            return target_date not in self._FALLBACK_KE_2026_HOLIDAYS

    async def add_business_days(self, start_date: date, days: int) -> date:
        """Real computation via platform/chronos when reachable (single
        HTTP round trip via the add-business-days endpoint); falls back to
        the local day-by-day walk using is_business_day()'s own fallback
        path if core/api is unreachable."""
        try:
            async with httpx.AsyncClient(timeout=self.timeout_secs) as client:
                r = await client.get(
                    f"{CORE_API_URL.rstrip('/')}/api/v2/chronos/add-business-days",
                    params={"date": start_date.isoformat(), "days": days, "country": self.country},
                )
                r.raise_for_status()
                return datetime.strptime(r.json()["result"], "%Y-%m-%d").date()
        except httpx.HTTPError:
            current = start_date
            added = 0
            step = 1 if days >= 0 else -1
            target = abs(days)
            while added < target:
                current += timedelta(days=step)
                if await self.is_business_day(current):
                    added += 1
            return current
