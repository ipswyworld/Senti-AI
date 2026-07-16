# markets/data_engine/real_time/real_time_driver.py
#
# Real-Time Subscription Sync Driver - Senti Markets
# Coordinates active data subscriptions, listens to streaming feeds,
# updates the digital twin caches, pushes to Kafka, and tracks staleness.

import os
import json
import logging
import asyncio
from datetime import datetime, timezone
from typing import List, Dict, Any, Optional, Callable

# Try importing confluent_kafka for publishing
try:
    from confluent_kafka import Producer
except ImportError:
    Producer = None

logger = logging.getLogger("real_time_driver")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class RealTimeSubscriptionDriver:
    """
    Subscribes to real-time market data providers, validates incoming ticks,
    broadcasts updates via WebSockets and Kafka, and monitors data freshness.
    """

    def __init__(self, kafka_brokers: Optional[str] = None):
        self.kafka_brokers = kafka_brokers or os.getenv("KAFKA_BROKERS", "localhost:9092")
        self.producer: Optional[Producer] = None
        self.subscriptions: set[str] = set()
        self.last_update_times: Dict[str, datetime] = {}
        self.is_running = False
        self.on_message_callbacks: List[Callable[[Dict[str, Any]], None]] = []

    def initialize_kafka(self) -> None:
        """Initialize Kafka Producer for broadcasting ticks."""
        if Producer:
            try:
                self.producer = Producer({"bootstrap.servers": self.kafka_brokers})
                logger.info(f"RealTimeSubscriptionDriver connected to Kafka brokers at {self.kafka_brokers}")
            except Exception as e:
                logger.warning(f"Failed to initialize confluent_kafka producer: {e}. Running in memory-only broadcast mode.")
        else:
            logger.warning("confluent_kafka not installed. Kafka publishing is disabled.")

    def register_callback(self, callback: Callable[[Dict[str, Any]], None]) -> None:
        """Register callbacks for downstream consumers (e.g. Digital Twin or UI websockets)."""
        self.on_message_callbacks.append(callback)

    async def subscribe(self, symbol: str) -> None:
        """Subscribe to real-time feed for a given symbol."""
        if symbol not in self.subscriptions:
            self.subscriptions.add(symbol)
            self.last_update_times[symbol] = datetime.now(timezone.utc)
            logger.info(f"Subscribed to real-time feed for: {symbol}")
            # In a production environment, this would call alpaca/coinbase/polygon websocket subscription frames.

    async def unsubscribe(self, symbol: str) -> None:
        """Unsubscribe from real-time feed for a symbol."""
        if symbol in self.subscriptions:
            self.subscriptions.remove(symbol)
            self.last_update_times.pop(symbol, None)
            logger.info(f"Unsubscribed from: {symbol}")

    async def handle_incoming_tick(self, symbol: str, price: float, volume: float, timestamp: Optional[datetime] = None) -> None:
        """
        Receives a single raw trade/tick event, validates it, updates state,
        publishes to Kafka topic, and invokes downstream callbacks.
        """
        ts = timestamp or datetime.now(timezone.utc)
        
        # Self-correction check: Reject obviously negative or corrupt tick values
        if price <= 0.0 or volume < 0.0:
            logger.warning(f"Discarding anomalous real-time tick for {symbol}: price={price}, volume={volume}")
            return

        self.last_update_times[symbol] = ts

        event_payload = {
            "type": "price_tick",
            "symbol": symbol,
            "price": round(price, 4),
            "volume": round(volume, 2),
            "timestamp": ts.isoformat()
        }

        # Broadcast via Callbacks
        for cb in self.on_message_callbacks:
            try:
                cb(event_payload)
            except Exception as e:
                logger.error(f"Callback error processing tick for {symbol}: {e}")

        # Publish to Kafka
        if self.producer:
            try:
                self.producer.produce(
                    "senti.market_prices",
                    key=symbol.encode("utf-8"),
                    value=json.dumps(event_payload).encode("utf-8")
                )
                # Flush periodically or rely on auto-flush, do non-blocking flush
                self.producer.poll(0)
            except Exception as e:
                logger.error(f"Kafka write error for tick {symbol}: {e}")

    async def monitor_freshness_loop(self, threshold_seconds: float = 300.0) -> None:
        """
        Periodically sweeps subscriptions and checks if any active data feeds have gone stale.
        Logs warning if data has ceased flowing during open market hours.
        """
        self.is_running = True
        logger.info("Real-time freshness monitoring loop started.")
        
        while self.is_running:
            try:
                await asyncio.sleep(60)
                now = datetime.now(timezone.utc)
                for symbol in list(self.subscriptions):
                    last_time = self.last_update_times.get(symbol)
                    if last_time:
                        elapsed = (now - last_time).total_seconds()
                        if elapsed > threshold_seconds:
                            logger.warning(
                                f"STALENESS DETECTED: Symbol '{symbol}' has not received a real-time update "
                                f"for {elapsed:.1f} seconds (limit: {threshold_seconds}s)."
                            )
                            # In production, this can fire a Kafka alert event or trigger websocket reconnection.
            except asyncio.CancelledError:
                break
            except Exception as e:
                logger.error(f"Error in freshness monitor: {e}")

    def stop(self) -> None:
        """Stops the real-time driver operations and flushes Kafka producers."""
        self.is_running = False
        if self.producer:
            try:
                self.producer.flush(timeout=5)
            except Exception as e:
                logger.error(f"Failed flushing real-time producer on stop: {e}")
        logger.info("Real-time subscription driver stopped.")
