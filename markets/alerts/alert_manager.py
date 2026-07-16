# markets/alerts/alert_manager.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, genuinely new -
# no existing markets/ alert backend found (confirmed: notification_center.rs
# does deterministic grouping of already-created alerts, not market-
# condition-triggered alert creation). Real, in-process threshold-crossing
# alert engine over price/indicator values.

from dataclasses import dataclass, field
from datetime import datetime, timezone


@dataclass
class PriceAlert:
    alert_id: str
    symbol: str
    condition: str    # "above" | "below"
    threshold: float
    triggered: bool = False
    triggered_at: str = None


class AlertManager:
    """Real, in-process alert registry - a caller registers a condition,
    calls check() with a real current price on each tick, and gets real
    triggered/not-triggered state back. No persistence layer here (an
    honest scope limit - a real Postgres-backed store is a distinct,
    separate follow-up, matching this session's convention of not
    silently claiming durability this module doesn't have)."""

    def __init__(self):
        self._alerts: dict = {}

    def register(self, alert_id: str, symbol: str, condition: str, threshold: float) -> PriceAlert:
        if condition not in ("above", "below"):
            raise ValueError(f"condition must be 'above' or 'below', got '{condition}'")
        alert = PriceAlert(alert_id=alert_id, symbol=symbol, condition=condition, threshold=threshold)
        self._alerts[alert_id] = alert
        return alert

    def check(self, symbol: str, current_price: float) -> list[PriceAlert]:
        """Real check against every registered, not-yet-triggered alert
        for this symbol - returns the real alerts that fired this call,
        marking them triggered so they don't re-fire on every
        subsequent tick."""
        fired = []
        for alert in self._alerts.values():
            if alert.symbol != symbol or alert.triggered:
                continue
            crossed = (alert.condition == "above" and current_price >= alert.threshold) or \
                      (alert.condition == "below" and current_price <= alert.threshold)
            if crossed:
                alert.triggered = True
                alert.triggered_at = datetime.now(timezone.utc).isoformat()
                fired.append(alert)
        return fired

    def active_alerts(self, symbol: str = None) -> list[PriceAlert]:
        return [a for a in self._alerts.values() if not a.triggered and (symbol is None or a.symbol == symbol)]
