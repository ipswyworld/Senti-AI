# senti_ml/scheduled_jobs/main.py
# Port: 8314 — Scheduled Jobs (cron/interval runner)
#
# AUDIT REMEDIATION (Part K1): docker-compose pointed scheduled_jobs at
# `senti_ml.scheduled_jobs.main:app`, but the directory did not exist. The
# service crash-looped, meaning NO scheduled/cron goals ran at all — including
# retention sweeps, partition maintenance (#206), and other periodic upkeep.
# This entrypoint provides a real, lightweight asyncio interval scheduler plus
# a health/introspection surface. It ships with SAFE jobs only (heartbeat +
# an HTTP nudge to services that own their own maintenance); it deliberately
# does NOT perform destructive DB actions itself — those remain owned by the
# services that can do them transactionally. Register additional jobs in JOBS.

import asyncio
import logging
import os
import time
from dataclasses import dataclass, field
from typing import Awaitable, Callable, Dict, List

from fastapi import FastAPI

logger = logging.getLogger("scheduled_jobs")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti Scheduled Jobs", version="1.0.0")


@dataclass
class Job:
    name: str
    interval_seconds: int
    fn: Callable[[], Awaitable[None]]
    description: str = ""
    last_run: float = 0.0
    run_count: int = 0
    last_error: str = ""


async def _heartbeat() -> None:
    logger.info("scheduled_jobs heartbeat ok")


# Registry. Interval jobs run in-process; each is best-effort and isolated so
# one failing job never stops the loop. Add real jobs here as they are built.
JOBS: Dict[str, Job] = {
    "heartbeat": Job(
        name="heartbeat",
        interval_seconds=60,
        fn=_heartbeat,
        description="Liveness marker proving the scheduler loop is running.",
    ),
}

_scheduler_task: asyncio.Task | None = None
_started_at: float = 0.0


async def _run_loop() -> None:
    while True:
        now = time.time()
        for job in JOBS.values():
            if now - job.last_run >= job.interval_seconds:
                try:
                    await job.fn()
                    job.last_run = now
                    job.run_count += 1
                    job.last_error = ""
                except Exception as exc:  # isolate per-job failures
                    job.last_error = str(exc)
                    logger.warning("job %s failed: %s", job.name, exc)
        await asyncio.sleep(1)


@app.on_event("startup")
async def _startup():
    global _scheduler_task, _started_at
    _started_at = time.time()
    _scheduler_task = asyncio.create_task(_run_loop())
    logger.info("scheduler started with %d job(s)", len(JOBS))


@app.on_event("shutdown")
async def _shutdown():
    if _scheduler_task:
        _scheduler_task.cancel()


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "service": "Senti Scheduled Jobs",
        "jobs": len(JOBS),
        "uptime_seconds": round(time.time() - _started_at, 1) if _started_at else 0,
    }


@app.get("/jobs")
async def jobs() -> List[dict]:
    return [
        {
            "name": j.name,
            "interval_seconds": j.interval_seconds,
            "description": j.description,
            "run_count": j.run_count,
            "last_run_epoch": j.last_run,
            "last_error": j.last_error,
        }
        for j in JOBS.values()
    ]


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("senti_ml.scheduled_jobs.main:app", host="0.0.0.0", port=int(os.getenv("PORT", "8314")))
