"""
temporal_reasoning/historical/ - Traces and orders historical interaction and transaction timelines.
"""
from datetime import datetime
from typing import List, Dict, Any


class HistoricalTimelineTracker:
    """Arranges events in chronological sequence and calculates transaction gaps."""

    def build_chronology(self, events: List[Dict[str, Any]]) -> List[Dict[str, Any]]:
        """Sorts list of events chronologically based on their iso-timestamp keys."""
        def parse_ts(item):
            ts = item.get("timestamp")
            if not ts:
                return datetime.min
            try:
                return datetime.fromisoformat(str(ts).replace("Z", "+00:00"))
            except ValueError:
                return datetime.min

        return sorted(events, key=parse_ts)

    def calculate_velocity_days(self, sorted_events: List[Dict[str, Any]]) -> List[float]:
        """Calculates time gaps (in days) between consecutive events in a sorted list."""
        if len(sorted_events) < 2:
            return []

        def parse_ts(item):
            return datetime.fromisoformat(str(item["timestamp"]).replace("Z", "+00:00"))

        velocities = []
        for i in range(1, len(sorted_events)):
            t1 = parse_ts(sorted_events[i - 1])
            t2 = parse_ts(sorted_events[i])
            diff = (t2 - t1).total_seconds() / (24 * 3600)
            velocities.append(round(diff, 2))

        return velocities
