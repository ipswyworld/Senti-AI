"""
temporal_reasoning/forecasting/ - Forecasts timeline dates for multi-stage processes.
"""
from datetime import date, timedelta
from typing import List


class TemporalEventForecaster:
    """Predicts completion dates for workflows and payout/clearance events."""

    def forecast_completion_date(self, start_date: date, stage_durations: List[int]) -> date:
        """Projects final completion date by summing stage durations (in calendar days)."""
        total_days = sum(stage_durations)
        return start_date + timedelta(days=total_days)

    def forecast_payment_clearance(self, transaction_date: date, payment_method: str) -> date:
        """Projects expected clearance date based on standard settlement intervals (T+N)."""
        method_clearing = {
            "mpesa": 0,       # Instant settlement / same day
            "eft": 2,         # T+2 business days
            "rtgs": 0,        # Same day
            "cheque": 3       # T+3 business days
        }

        days = method_clearing.get(payment_method.lower(), 1)
        return transaction_date + timedelta(days=days)
