# senti_ml/business/webhook_simulator_engine.py

import uuid, logging, hmac, hashlib, time, json, asyncio
import urllib.request
import urllib.error
from datetime import datetime, timezone
from typing import Optional
import asyncpg

logger = logging.getLogger("business.webhook_sim")


class WebhookSimulatorEngine:
    """
    Webhook simulator engine.
    Allows developers to simulate webhooks, sign payloads with HMAC-SHA256,
    trigger network POST requests, and log delivery metrics.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_event(
        self,
        tenant_id: str,
        event_type: str,
        payload: dict,
        target_url: str,
    ) -> dict:
        sim_id = str(uuid.uuid4())
        
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                """INSERT INTO webhook_simulator_events
                   (sim_id, tenant_id, event_type, payload, target_url, delivered)
                   VALUES ($1, $2, $3, $4, $5, FALSE)
                   RETURNING sim_id, event_type, target_url, delivered""",
                uuid.UUID(sim_id), tenant_id, event_type, json.dumps(payload), target_url,
            )

        return {
            "sim_id": str(row["sim_id"]),
            "event_type": row["event_type"],
            "target_url": row["target_url"],
            "delivered": row["delivered"],
        }

    async def deliver_event(self, sim_id: str) -> dict:
        async with self.db.acquire() as conn:
            event = await conn.fetchrow(
                "SELECT * FROM webhook_simulator_events WHERE sim_id = $1",
                uuid.UUID(sim_id),
            )
            if not event:
                raise ValueError("Simulated event not found")

            tenant_id = event["tenant_id"]
            payload_str = event["payload"]
            target_url = event["target_url"]
            retry_count = event["retry_count"]

            # Try to fetch webhook signing secret from developer configuration if exists
            # Fallback to standard test webhook secret
            secret = "whsec_sim_senti_secret_key_9988"  # secret-scan: allow (simulator-only signing key, never a real endpoint secret)
            dev_webhook = await conn.fetchrow(
                "SELECT secret FROM webhook_endpoints WHERE tenant_id = $1 AND is_active = TRUE LIMIT 1",
                tenant_id,
            )
            if dev_webhook and dev_webhook["secret"]:
                secret = dev_webhook["secret"]

        payload_bytes = payload_str.encode("utf-8")
        timestamp = int(time.time())
        signature_payload = f"{timestamp}.{payload_str}".encode("utf-8")
        sig = hmac.new(secret.encode("utf-8"), signature_payload, hashlib.sha256).hexdigest()

        # Send HTTP POST synchronously in a separate thread to prevent blocking the async loop
        def perform_post():
            headers = {
                "Content-Type": "application/json",
                "X-Senti-Signature": f"t={timestamp},v1={sig}",
                "User-Agent": "Senti-Webhook-Simulator/2.0",
            }
            req = urllib.request.Request(target_url, data=payload_bytes, headers=headers, method="POST")
            start = time.perf_counter()
            try:
                with urllib.request.urlopen(req, timeout=5) as response:
                    status = response.status
                    resp_body = response.read().decode("utf-8", errors="ignore")
            except urllib.error.HTTPError as e:
                status = e.code
                resp_body = e.read().decode("utf-8", errors="ignore")
            except Exception as e:
                status = 500
                resp_body = str(e)
            duration = int((time.perf_counter() - start) * 1000)
            return status, resp_body[:2000], duration

        status_code, response_body, elapsed_ms = await asyncio.to_thread(perform_post)
        delivered = (200 <= status_code < 300)

        async with self.db.acquire() as conn:
            await conn.execute(
                """UPDATE webhook_simulator_events
                   SET delivered = $1, delivery_status = $2, response_body = $3,
                       delivery_time_ms = $4, retry_count = $5, last_attempt_at = NOW()
                   WHERE sim_id = $6""",
                delivered, status_code, response_body, elapsed_ms, retry_count + 1, uuid.UUID(sim_id),
            )

        return {
            "sim_id": sim_id,
            "delivered": delivered,
            "status_code": status_code,
            "response_body": response_body,
            "elapsed_ms": elapsed_ms,
        }

    async def list_events(self, tenant_id: str) -> list[dict]:
        rows = await self.db.fetch(
            "SELECT * FROM webhook_simulator_events WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 100",
            tenant_id,
        )
        return [dict(r) for r in rows]
