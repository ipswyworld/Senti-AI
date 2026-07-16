"""
temporal_reasoning/deadline_tracker/ - Monitors upcoming regulatory and task deadlines.
"""
from datetime import date, datetime
from typing import Dict, List, Any


class DeadlineTracker:
    """Manages critical tax filing and invoice settlement deadlines."""

    def __init__(self):
        # Maps event tag to month day
        self.regulatory_deadlines = {
            "PAYE": 9,      # 9th of following month
            "SHIF": 9,      # 9th of following month
            "HousingLevy": 9, # 9th of following month
            "VAT": 20,      # 20th of following month
            "TOT": 20       # 20th of following month
        }

    def check_approaching_deadlines(self, current_date: date) -> List[Dict[str, Any]]:
        """Identifies and returns alerts for deadlines within a 5-day window."""
        alerts = []
        for name, due_day in self.regulatory_deadlines.items():
            # Construct target deadline date
            try:
                due_date = date(current_date.year, current_date.month, due_day)
                if due_date < current_date:
                    # If passed, check next month's deadline
                    if current_date.month == 12:
                        due_date = date(current_date.year + 1, 1, due_day)
                    else:
                        due_date = date(current_date.year, current_date.month + 1, due_day)
            except ValueError:
                continue

            days_left = (due_date - current_date).days
            if 0 <= days_left <= 5:
                alerts.append({
                    "deadline_name": name,
                    "due_date": due_date.isoformat(),
                    "days_remaining": days_left,
                    "urgency": "critical" if days_left <= 1 else "warning"
                })

        return alerts
