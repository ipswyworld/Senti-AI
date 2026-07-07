# senti_ml/enterprise/scheduler.py
# Port: 8314 — Scheduled Jobs Worker

"""
Scheduled Jobs:
  - Subscription renewal alerts (daily 08:00 EAT)
  - PAR monitoring (hourly)
  - CBK rate refresh (every 30 min)
  - SLA breach detector (every 5 min)
  - Review queue SLA (every 15 min)
  - Training data export (weekly Sunday 02:00 EAT)
  - Usage analytics rollup (daily 01:00 EAT)
"""

import asyncio, os, logging
from datetime import datetime, timezone, timedelta
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import httpx
from dotenv import load_dotenv

load_dotenv()

SENTI_API   = os.getenv("SENTI_API_URL",  "http://localhost:8000")
KAFKA_URL   = os.getenv("KAFKA_BROKERS",  "localhost:9092")
PG_URL      = os.getenv("DATABASE_URL",   "")
TZ_EAT      = timezone(timedelta(hours=3))  # EAT

logger = logging.getLogger("scheduler")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")


async def run_subscription_alerts():
    """Alert users 3 days before subscription renewal."""
    logger.info("Running subscription renewal alerts")
    async with httpx.AsyncClient(timeout=30) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/subscriptions/alert_upcoming",
            json={"days_ahead": 3},
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        logger.info(f"Alerted {data.get('alerted', 0)} upcoming renewals")


async def run_par_monitor():
    """Check all SACCOs for PAR breaches, alert if > 5%."""
    logger.info("Running PAR monitoring")
    async with httpx.AsyncClient(timeout=60) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/compliance/par_scan",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        breaches = data.get("breaches", 0)
        logger.info(f"PAR scan: {breaches} breaches found and alerted")


async def run_sla_checker():
    """Flag overdue SLA timers and notify owners."""
    logger.info("Running SLA breach check")
    async with httpx.AsyncClient(timeout=30) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/sla/check_breaches",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        logger.info(f"SLA: {data.get('breached', 0)} timers breached")


async def run_cbk_rate_refresh():
    """Refresh CBK rates and publish change events if shifted."""
    logger.info("Refreshing CBK rates")
    async with httpx.AsyncClient(timeout=20) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/rates/refresh",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        if data.get("changed"):
            logger.info(f"Rate change detected: {data.get('changed_rates', [])}")


async def run_review_queue_sla():
    """Escalate review items older than SLA threshold."""
    logger.info("Checking review queue SLA")
    async with httpx.AsyncClient(timeout=20) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/review/escalate_stale",
            json={"stale_after_hours": 24},
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        logger.info(f"Escalated {data.get('escalated', 0)} stale reviews")


async def run_usage_rollup():
    """Aggregate API usage into ClickHouse daily summary."""
    logger.info("Running usage analytics rollup")
    async with httpx.AsyncClient(timeout=60) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/analytics/rollup",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        logger.info(f"Rollup complete: {resp.json()}")


async def run_training_export():
    """Export approved review items to training dataset weekly."""
    logger.info("Running weekly training data export")
    async with httpx.AsyncClient(timeout=120) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/training/export_approved",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        logger.info(f"Exported {data.get('samples', 0)} training samples")


async def run_reminder_dispatcher():
    """Send due reminders via Kafka notification topic."""
    logger.info("Dispatching due reminders")
    async with httpx.AsyncClient(timeout=20) as client:
        resp = await client.post(
            f"{SENTI_API}/internal/reminders/dispatch_due",
            headers={"X-Internal-Key": os.getenv("INTERNAL_KEY", "")},
        )
        data = resp.json()
        logger.info(f"Dispatched {data.get('sent', 0)} reminders")


# ── SCHEDULER LOOP ────────────────────────────────────────────

class ScheduledJob:
    def __init__(self, name: str, fn, interval_seconds: int):
        self.name     = name
        self.fn       = fn
        self.interval = interval_seconds
        self.last_run = None

    async def run_if_due(self, now: datetime):
        if self.last_run is None or (now - self.last_run).total_seconds() >= self.interval:
            try:
                await self.fn()
                self.last_run = now
            except Exception as e:
                logger.error(f"Job {self.name} failed: {e}")


JOBS = [
    ScheduledJob("subscription_alerts",  run_subscription_alerts,  interval_seconds=86400),  # daily
    ScheduledJob("par_monitor",          run_par_monitor,           interval_seconds=3600),   # hourly
    ScheduledJob("cbk_rate_refresh",     run_cbk_rate_refresh,      interval_seconds=1800),   # 30 min
    ScheduledJob("sla_checker",          run_sla_checker,           interval_seconds=300),    # 5 min
    ScheduledJob("review_queue_sla",     run_review_queue_sla,      interval_seconds=900),    # 15 min
    ScheduledJob("reminder_dispatcher",  run_reminder_dispatcher,   interval_seconds=60),     # 1 min
    ScheduledJob("usage_rollup",         run_usage_rollup,          interval_seconds=86400),  # daily
    ScheduledJob("training_export",      run_training_export,       interval_seconds=604800), # weekly
]


async def scheduler_loop():
    logger.info("Senti AI scheduler running — EAT timezone")
    while True:
        now = Chronos.user_now("Africa/Nairobi")
        for job in JOBS:
            await job.run_if_due(now)
        await asyncio.sleep(30)


if __name__ == "__main__":
    asyncio.run(scheduler_loop())
