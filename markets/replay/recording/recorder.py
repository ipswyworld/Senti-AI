# markets/replay/recording/recorder.py
#
# Market Session Recorder - Senti Markets
# Captures live or historical market streams (OHLCV, news, events)
# and serializes them into structured replay session logs.

import os
import json
import logging
from datetime import datetime, timezone
from typing import Dict, Any, List

logger = logging.getLogger("session_recorder")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class MarketSessionRecorder:
    """
    Captures live price feeds, news events, macro releases, and order flows,
    saving them sequentially into a replayable session package.
    """

    def __init__(self, session_id: str):
        self.session_id = session_id
        self.created_at = datetime.now(timezone.utc).isoformat()
        self.ohlcv_records: List[Dict[str, Any]] = []
        self.event_records: List[Dict[str, Any]] = []
        self.active = False

    def start(self) -> None:
        """Starts the session recording."""
        self.active = True
        logger.info(f"Replay Session Recorder started: {self.session_id}")

    def stop(self) -> None:
        """Stops the session recording."""
        self.active = False
        logger.info(f"Replay Session Recorder stopped: {self.session_id}")

    def record_ohlcv(self, symbol: str, timeframe: str, timestamp: datetime, open_val: float, high_val: float, low_val: float, close_val: float, volume: float) -> None:
        """Records an OHLCV bar with validation."""
        if not self.active:
            return

        # Simple data validation to avoid recording corrupt data
        if open_val <= 0 or high_val <= 0 or low_val <= 0 or close_val <= 0:
            logger.warning(f"Recorder skipped invalid price bar: {symbol} at {timestamp}")
            return

        ts_str = timestamp.isoformat() if isinstance(timestamp, datetime) else str(timestamp)
        self.ohlcv_records.append({
            "type": "ohlcv",
            "symbol": symbol,
            "timeframe": timeframe,
            "timestamp": ts_str,
            "open": float(open_val),
            "high": float(high_val),
            "low": float(low_val),
            "close": float(close_val),
            "volume": float(volume)
        })

    def record_market_event(self, event_type: str, title: str, details: Dict[str, Any], timestamp: datetime) -> None:
        """Records general events (earnings, rates, announcements)."""
        if not self.active:
            return

        ts_str = timestamp.isoformat() if isinstance(timestamp, datetime) else str(timestamp)
        self.event_records.append({
            "type": "event",
            "event_type": event_type,
            "title": title,
            "details": details,
            "timestamp": ts_str
        })

    def export_session(self, output_path: str) -> None:
        """Serializes the recorded session to a JSON file."""
        # Sort both lists by timestamp to guarantee sequential playback
        self.ohlcv_records.sort(key=lambda x: x["timestamp"])
        self.event_records.sort(key=lambda x: x["timestamp"])

        payload = {
            "session_id": self.session_id,
            "created_at": self.created_at,
            "exported_at": datetime.now(timezone.utc).isoformat(),
            "ohlcv_count": len(self.ohlcv_records),
            "event_count": len(self.event_records),
            "ohlcv": self.ohlcv_records,
            "events": self.event_records
        }

        # Create parent directories if they don't exist
        os.makedirs(os.path.dirname(output_path), exist_ok=True)
        with open(output_path, "w", encoding="utf-8") as f:
            json.dump(payload, f, indent=2)

        logger.info(f"Session '{self.session_id}' exported successfully to '{output_path}'")
