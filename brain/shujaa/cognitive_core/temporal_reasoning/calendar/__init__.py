"""
temporal_reasoning/calendar/ - Standard calendar and business day calculations.
"""
from datetime import datetime, timedelta, date
from typing import List


class CalendarManager:
    """Manages business-day logic, weekends, and holiday evaluations."""

    def __init__(self):
        # Default Kenyan public holidays list
        self.holidays = {
            date(2026, 1, 1),   # New Year
            date(2026, 5, 1),   # Labour Day
            date(2026, 6, 1),   # Madaraka Day
            date(2026, 10, 20),  # Mashujaa Day
            date(2026, 12, 12),  # Jamhuri Day
            date(2026, 12, 25),  # Christmas
            date(2026, 12, 26),  # Boxing Day
        }

    def is_business_day(self, target_date: date) -> bool:
        """Checks if target_date is a weekday and not a registered public holiday."""
        if target_date.weekday() >= 5:  # Saturday or Sunday
            return False
        return target_date not in self.holidays

    def add_business_days(self, start_date: date, days: int) -> date:
        """Adds business days to start_date, skipping weekends and holidays."""
        current = start_date
        added = 0
        step = 1 if days >= 0 else -1
        target = abs(days)

        while added < target:
            current += timedelta(days=step)
            if self.is_business_day(current):
                added += 1
        return current
