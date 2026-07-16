# markets/replay/playback/playback_manager.py
#
# Playback Manager - Senti Markets
# Feeds recorded session data step-by-step into backtesting engines
# while strictly maintaining simulated clock boundaries to prevent look-ahead bias.

import json
import logging
from datetime import datetime, timezone
from typing import List, Dict, Any, Optional

logger = logging.getLogger("playback_manager")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class PlaybackManager:
    """
    Manages chronological playback of recorded market data sessions.
    Strictly controls simulated time boundaries to ensure backtests and models
    cannot read data points ahead of the current replay step.
    """

    def __init__(self, session_file_path: str):
        self.session_file_path = session_file_path
        self.session_id: str = ""
        self.ohlcv_timeline: List[Dict[str, Any]] = []
        self.event_timeline: List[Dict[str, Any]] = []
        self.cursor_ohlcv = 0
        self.cursor_event = 0
        
        # Simulation clock
        self.sim_time: Optional[datetime] = None
        self.load_session()

    def load_session(self) -> None:
        """Loads and parses the recorded session file, preparing timeline arrays."""
        try:
            with open(self.session_file_path, "r", encoding="utf-8") as f:
                data = json.load(f)

            self.session_id = data.get("session_id", "unknown")
            self.ohlcv_timeline = data.get("ohlcv", [])
            self.event_timeline = data.get("events", [])

            # Sort both arrays chronologically to enforce step-by-step logic
            self.ohlcv_timeline.sort(key=lambda x: x["timestamp"])
            self.event_timeline.sort(key=lambda x: x["timestamp"])

            self.cursor_ohlcv = 0
            self.cursor_event = 0

            # Set initial sim_time to the earliest record
            all_timestamps = []
            if self.ohlcv_timeline:
                all_timestamps.append(self.ohlcv_timeline[0]["timestamp"])
            if self.event_timeline:
                all_timestamps.append(self.event_timeline[0]["timestamp"])

            if all_timestamps:
                first_ts = min(all_timestamps)
                self.sim_time = datetime.fromisoformat(first_ts)
                logger.info(f"Loaded session '{self.session_id}'. Initial sim_time={self.sim_time}")
            else:
                logger.warning(f"Session '{self.session_id}' contains no records.")
                self.sim_time = None

        except Exception as e:
            logger.error(f"Failed to load replay session from {self.session_file_path}: {e}")
            raise

    def reset(self) -> None:
        """Resets the cursors and sim_time to initial state."""
        self.cursor_ohlcv = 0
        self.cursor_event = 0
        if self.ohlcv_timeline or self.event_timeline:
            all_timestamps = []
            if self.ohlcv_timeline:
                all_timestamps.append(self.ohlcv_timeline[0]["timestamp"])
            if self.event_timeline:
                all_timestamps.append(self.event_timeline[0]["timestamp"])
            self.sim_time = datetime.fromisoformat(min(all_timestamps))
        else:
            self.sim_time = None
        logger.info(f"Reset playback cursors for session '{self.session_id}'")

    def has_more(self) -> bool:
        """Returns True if there is still unplayed data in either timeline."""
        return (self.cursor_ohlcv < len(self.ohlcv_timeline)) or (self.cursor_event < len(self.event_timeline))

    def step(self) -> Dict[str, Any]:
        """
        Advances the simulated clock to the next chronological event/bar timestamp
        and returns all data items matching that exact timestamp.
        """
        if not self.has_more():
            return {"sim_time": self.sim_time.isoformat() if self.sim_time else None, "ohlcv": [], "events": []}

        # Determine the next timestamp
        next_timestamps = []
        if self.cursor_ohlcv < len(self.ohlcv_timeline):
            next_timestamps.append(self.ohlcv_timeline[self.cursor_ohlcv]["timestamp"])
        if self.cursor_event < len(self.event_timeline):
            next_timestamps.append(self.event_timeline[self.cursor_event]["timestamp"])

        if not next_timestamps:
            return {"sim_time": self.sim_time.isoformat() if self.sim_time else None, "ohlcv": [], "events": []}

        next_ts_str = min(next_timestamps)
        self.sim_time = datetime.fromisoformat(next_ts_str)

        step_ohlcv = []
        step_events = []

        # Pull all OHLCV matching this timestamp
        while (self.cursor_ohlcv < len(self.ohlcv_timeline) and 
               self.ohlcv_timeline[self.cursor_ohlcv]["timestamp"] == next_ts_str):
            step_ohlcv.append(self.ohlcv_timeline[self.cursor_ohlcv])
            self.cursor_ohlcv += 1

        # Pull all events matching this timestamp
        while (self.cursor_event < len(self.event_timeline) and 
               self.event_timeline[self.cursor_event]["timestamp"] == next_ts_str):
            step_events.append(self.event_timeline[self.cursor_event])
            self.cursor_event += 1

        return {
            "sim_time": self.sim_time.isoformat(),
            "ohlcv": step_ohlcv,
            "events": step_events
        }

    def get_bars_up_to_current(self, symbol: str) -> List[Dict[str, Any]]:
        """
        Returns all OHLCV bars for a given symbol up to the current sim_time.
        Guarantees that no future bars are exposed (prevents look-ahead bias).
        """
        if not self.sim_time:
            return []

        results = []
        current_ts_str = self.sim_time.isoformat()
        
        # Iterate over all loaded bars and filter
        for bar in self.ohlcv_timeline:
            if bar["symbol"] == symbol and bar["timestamp"] <= current_ts_str:
                results.append(bar)
        return results

    def get_events_up_to_current(self) -> List[Dict[str, Any]]:
        """Returns all events up to the current sim_time."""
        if not self.sim_time:
            return []

        results = []
        current_ts_str = self.sim_time.isoformat()
        for evt in self.event_timeline:
            if evt["timestamp"] <= current_ts_str:
                results.append(evt)
        return results
