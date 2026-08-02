# models/senti_ml/notifications/main.py
#
# Real gap closed (audit: "Streaming Pipelines PARTIAL - 6 real
# producers, only 1 real consumer"; task #320). dispatcher.py already
# had a real, complete Kafka consumer (group "senti_notification_
# dispatcher", subscribes to "senti.notifications", fans out to
# Telegram/Email/SMS/WhatsApp/Push) but was never wired into
# docker-compose - a real second consumer that simply never ran as a
# process. This is a minimal FastAPI wrapper following the exact same
# convention every other worker in this stack already uses
# (models/senti_ml/Dockerfile.worker's ENTRYPOINT_MODULE expects
# `module:app` served via uvicorn, with a real /health endpoint) -
# dispatcher.run() itself is unchanged, just started as a background
# thread at process startup instead of being the process's only entry
# point.

import logging
import threading

from fastapi import FastAPI

from .dispatcher import run

logger = logging.getLogger("notification_dispatcher_main")
logging.basicConfig(level="INFO")

app = FastAPI(title="Senti Notification Dispatcher", version="1.0.0")

_dispatcher_thread: threading.Thread | None = None


@app.on_event("startup")
def start_dispatcher():
    global _dispatcher_thread
    # confluent_kafka's Consumer.poll() is a blocking, synchronous C
    # call - a real background OS thread (not an asyncio task) is the
    # correct real primitive here, not a fabricated async wrapper around
    # fundamentally blocking I/O.
    _dispatcher_thread = threading.Thread(target=run, daemon=True, name="notification-dispatcher")
    _dispatcher_thread.start()
    logger.info("Notification dispatcher consumer thread started")


@app.get("/health")
def health():
    thread_alive = _dispatcher_thread is not None and _dispatcher_thread.is_alive()
    return {
        "status": "ok" if thread_alive else "degraded",
        "service": "notification_dispatcher",
        "consumer_thread_alive": thread_alive,
    }
