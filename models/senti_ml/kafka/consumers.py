"""
Senti Kafka Consumers (Python)
Handles: notifications dispatch, ML feedback collection,
         ClickHouse ingestion, rate updates.

Run: python kafka/consumers.py
"""
import asyncio
import json
import os
from confluent_kafka import Consumer, KafkaException, KafkaError
from datetime import datetime
from typing import Callable
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import httpx
import logging

logging.basicConfig(level=os.getenv("LOG_LEVEL", "INFO").upper())
logger = logging.getLogger("senti_consumers")

KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")
GROUP_ID      = "senti_python_consumers"


def make_consumer(group_id: str, topics: list[str]) -> Consumer:
    c = Consumer({
        "bootstrap.servers":  KAFKA_BROKERS,
        "group.id":           group_id,
        "auto.offset.reset":  "latest",
        "enable.auto.commit": True,
        "max.poll.interval.ms": 300000,
    })
    c.subscribe(topics)
    return c


# ── NOTIFICATION DISPATCHER ───────────────────────────────────

async def dispatch_notification(event: dict):
    """Route notification to correct channel."""
    channel = event.get("channel", "InApp")
    title   = event.get("title", "")
    body    = event.get("body", "")
    user    = event.get("user_hash", "")

    if channel == "Push":
        # FCM push notification
        logger.info(f"PUSH → {user[:8]}... : {title}")

    elif channel == "Email":
        # SendGrid/SMTP
        logger.info(f"EMAIL → {user[:8]}... : {title}")

    elif channel == "SMS":
        # Africa's Talking
        logger.info(f"SMS → {user[:8]}... : {title}")

    elif channel == "InApp":
        # Already handled by WebSocket hub
        pass

    elif channel == "Telegram":
        # Telegram Bot API
        logger.info(f"TELEGRAM → {user[:8]}... : {title}")


def run_notification_consumer():
    """Consume notifications topic and dispatch."""
    consumer = make_consumer(
        "senti_notification_consumer",
        ["senti.notifications"]
    )
    logger.info("Notification consumer started")

    while True:
        msg = consumer.poll(1.0)
        if msg is None:
            continue
        if msg.error():
            if msg.error().code() != KafkaError._PARTITION_EOF:
                logger.error(f"Notification consumer error: {msg.error()}")
            continue

        try:
            event = json.loads(msg.value().decode("utf-8"))
            asyncio.run(dispatch_notification(event))
        except Exception as e:
            logger.error(f"Notification dispatch error: {e}")


# ── ML FEEDBACK COLLECTOR ────────────────────────────────────

FEEDBACK_BUFFER     = []
FEEDBACK_FLUSH_SIZE = 50   # Write to SQLite every 50 events

def run_feedback_consumer():
    """Collect ML feedback for retraining pipeline."""
    import sqlite3

    db_dir = os.path.dirname(os.getenv("FEEDBACK_DB", "data/ml_feedback.db"))
    if db_dir:
        os.makedirs(db_dir, exist_ok=True)
    db_path  = os.getenv("FEEDBACK_DB", "data/ml_feedback.db")
    conn     = sqlite3.connect(db_path)
    conn.execute("""
        CREATE TABLE IF NOT EXISTS feedback (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            event_id     TEXT,
            timestamp    TEXT,
            user_hash    TEXT,
            feedback_type TEXT,
            intent       TEXT,
            score        INTEGER,
            correction   TEXT,
            domain       TEXT,
            created_at   TEXT DEFAULT (datetime('now'))
        )
    """)
    conn.commit()

    consumer = make_consumer(
        "senti_ml_feedback_consumer",
        ["senti.ml.feedback"]
    )
    logger.info("ML feedback consumer started")

    while True:
        msg = consumer.poll(1.0)
        if msg is None:
            continue
        if msg.error():
            continue

        try:
            event = json.loads(msg.value().decode("utf-8"))
            conn.execute("""
                INSERT INTO feedback
                (event_id, timestamp, user_hash, feedback_type, intent, score, correction, domain)
                VALUES (?,?,?,?,?,?,?,?)
            """, (
                event.get("event_id"),
                event.get("timestamp"),
                event.get("user_hash", "")[:16],
                event.get("feedback_type"),
                event.get("intent"),
                event.get("score"),
                event.get("correction"),
                event.get("domain"),
            ))
            conn.commit()
            logger.debug(f"Feedback saved: {event.get('feedback_type')} score={event.get('score')}")
        except Exception as e:
            logger.error(f"Feedback consumer error: {e}")


# ── CLICKHOUSE INGESTER ───────────────────────────────────────

def run_clickhouse_consumer():
    """
    Consume query events and write to ClickHouse OLAP.
    Replaces the direct Postgres audit_sink for OLAP events.
    """
    import clickhouse_connect

    ch_host = os.getenv("CLICKHOUSE_HOST", "localhost")
    try:
        client  = clickhouse_connect.get_client(host=ch_host, port=8123,
                                                database="senti_olap")
    except Exception as e:
        logger.warning(f"ClickHouse connection failed: {e}. ClickHouse ingestion will be disabled.")
        client = None

    consumer = make_consumer(
        "senti_clickhouse_consumer",
        ["senti.query.events", "senti.fee.executions", "senti.safety.events"]
    )
    logger.info("ClickHouse consumer started")

    buffer = []
    FLUSH_SIZE = 100

    while True:
        msg = consumer.poll(0.5)
        if msg is None:
            if buffer and client:
                _flush_to_clickhouse(client, buffer)
                buffer = []
            continue
        if msg.error():
            continue

        try:
            event = json.loads(msg.value().decode("utf-8"))
            event["topic"] = msg.topic()
            buffer.append(event)

            if len(buffer) >= FLUSH_SIZE:
                if client:
                    _flush_to_clickhouse(client, buffer)
                buffer = []
        except Exception as e:
            logger.error(f"ClickHouse consumer error: {e}")


def _flush_to_clickhouse(client, events: list[dict]):
    """Batch insert events into ClickHouse."""
    try:
        query_events = [e for e in events if e.get("topic") == "senti.query.events"]
        if query_events:
            rows = [
                (
                    e.get("event_id", ""),
                    e.get("timestamp", Chronos.utc_now().isoformat()),
                    e.get("request_id", ""),
                    e.get("user_hash", "")[:16],
                    e.get("tenant_id", ""),
                    e.get("mode", ""),
                    e.get("request_class", ""),
                    e.get("intent", ""),
                    e.get("language", "en"),
                    1 if e.get("fee_triggered") else 0,
                    e.get("fee_formula", ""),
                    e.get("latency_ms", 0),
                )
                for e in query_events
            ]
            client.insert(
                "events",
                rows,
                column_names=[
                    "event_id", "timestamp", "request_id", "user_hash",
                    "tenant_id", "mode", "request_class", "intent",
                    "language", "fee_triggered", "fee_formula", "latency_ms",
                ]
            )
        logger.debug(f"ClickHouse: flushed {len(events)} events")
    except Exception as e:
        logger.error(f"ClickHouse flush error: {e}")


# ── START ALL CONSUMERS ───────────────────────────────────────

if __name__ == "__main__":
    import threading

    consumers = [
        ("notification_consumer", run_notification_consumer),
        ("feedback_consumer",     run_feedback_consumer),
        ("clickhouse_consumer",   run_clickhouse_consumer),
    ]

    threads = []
    for name, fn in consumers:
        t = threading.Thread(target=fn, name=name, daemon=True)
        t.start()
        threads.append(t)
        logger.info(f"Started consumer: {name}")

    logger.info("All Kafka consumers running. Ctrl+C to stop.")
    try:
        for t in threads:
            t.join()
    except KeyboardInterrupt:
        logger.info("Shutting down consumers...")
