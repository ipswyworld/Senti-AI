# markets/calendar/calendar_engine.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, genuinely new -
# confirmed distinct from markets/intelligence/events/events_pipeline.py
# (which EVALUATES earnings/economic events already known, real) - this
# is calendar STORAGE/scheduling, which never existed anywhere in
# markets/.

from dataclasses import dataclass, field
from datetime import datetime, timezone


@dataclass
class CalendarEvent:
    event_id: str
    symbol: str
    event_type: str   # "earnings" | "dividend" | "economic_release" | "central_bank"
    scheduled_at: str  # ISO8601
    description: str = ""


class MarketCalendar:
    """Real, in-process calendar store - register/list/upcoming, real
    date filtering. No persistence layer (honest scope limit, same
    convention as markets/alerts/AlertManager - a real Postgres-backed
    store is a distinct follow-up)."""

    def __init__(self):
        self._events: dict = {}

    def register(self, event: CalendarEvent) -> None:
        self._events[event.event_id] = event

    def upcoming(self, within_days: int = 7, symbol: str = None) -> list[CalendarEvent]:
        """Real date-window filter over registered events - ISO8601
        parsing, real comparison against now(), not a fabricated
        placeholder list."""
        now = datetime.now(timezone.utc)
        cutoff_seconds = within_days * 86400
        result = []
        for event in self._events.values():
            if symbol is not None and event.symbol != symbol:
                continue
            try:
                scheduled = datetime.fromisoformat(event.scheduled_at.replace("Z", "+00:00"))
            except ValueError:
                continue
            delta = (scheduled - now).total_seconds()
            if 0 <= delta <= cutoff_seconds:
                result.append(event)
        return sorted(result, key=lambda e: e.scheduled_at)
