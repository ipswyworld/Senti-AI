"""
temporal_reasoning/relative_time/ - Resolves relative phrase structures to absolute timestamps.
"""
from datetime import date, timedelta
import re
from typing import Tuple


class RelativeTimeResolver:
    """Parses verbal timestamps (e.g., 'yesterday', 'Q3') into concrete calendar dates."""

    def resolve_relative_date(self, phrase: str, anchor_date: date) -> date:
        """Translates phrases like 'yesterday' or 'next week' relative to an anchor date."""
        phrase_clean = phrase.strip().lower()

        if phrase_clean == "today":
            return anchor_date
        elif phrase_clean == "yesterday":
            return anchor_date - timedelta(days=1)
        elif phrase_clean == "tomorrow":
            return anchor_date + timedelta(days=1)
        elif phrase_clean == "last week":
            return anchor_date - timedelta(days=7)
        elif phrase_clean == "next week":
            return anchor_date + timedelta(days=7)

        # Match days ago
        days_ago_match = re.search(r"(\d+)\s+days?\s+ago", phrase_clean)
        if days_ago_match:
            days = int(days_ago_match.group(1))
            return anchor_date - timedelta(days=days)

        # Fallback to anchor
        return anchor_date

    def resolve_fiscal_quarter(self, quarter_str: str, year: int) -> Tuple[date, date]:
        """Resolves fiscal quarter definitions (e.g., 'Q1') to start and end date ranges."""
        q = quarter_str.upper().strip()
        if q == "Q1":
            return date(year, 1, 1), date(year, 3, 31)
        elif q == "Q2":
            return date(year, 4, 1), date(year, 6, 30)
        elif q == "Q3":
            return date(year, 7, 1), date(year, 9, 30)
        elif q == "Q4":
            return date(year, 10, 1), date(year, 12, 31)
        
        raise ValueError(f"Unknown quarter definition: '{quarter_str}'")
