# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# senti_ml/platform/webhook_simulator.py

import uuid, logging, json, time
from datetime import datetime, timezone
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import httpx
import asyncpg

logger = logging.getLogger("platform.webhook_simulator")

# All webhook event types Senti can fire
WEBHOOK_EVENT_TEMPLATES = {
    "payment.completed": {
        "event":     "payment.completed",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "transaction_id": "txn_test_{{id}}",
            "amount":         1500.00,
            "currency":       "KES",
            "method":         "mpesa",
            "mpesa_receipt":  "QGH7XKTP84",
            "payer_phone":    "254712345678",
            "status":         "completed",
            "timestamp":      "{{timestamp}}",
        },
    },
    "invoice.paid": {
        "event":     "invoice.paid",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "invoice_id":     "inv_test_{{id}}",
            "invoice_number": "INV-00042",
            "amount":         45000.00,
            "currency":       "KES",
            "paid_at":        "{{timestamp}}",
        },
    },
    "user.created": {
        "event":     "user.created",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "user_id":    "usr_test_{{id}}",
            "tier":       "business",
            "created_at": "{{timestamp}}",
        },
    },
    "subscription.upgraded": {
        "event":     "subscription.upgraded",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "subscription_id":"sub_test_{{id}}",
            "from_tier":      "business",
            "to_tier":        "institutional",
            "effective_at":   "{{timestamp}}",
        },
    },
    "ai.query.completed": {
        "event":     "ai.query.completed",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "query_id":       "qry_test_{{id}}",
            "model":          "senti-shujaa-v2",
            "tokens_used":    342,
            "latency_ms":     1240,
            "completed_at":   "{{timestamp}}",
        },
    },
    "erp.sync.completed": {
        "event":     "erp.sync.completed",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "connection_id":  "conn_test_{{id}}",
            "erp_type":       "zoho_books",
            "records_synced": 127,
            "duration_ms":    4200,
            "synced_at":      "{{timestamp}}",
        },
    },
    "document.generated": {
        "event":     "document.generated",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "document_id":    "doc_test_{{id}}",
            "doc_type":       "invoice",
            "file_size_kb":   84,
            "download_url":   "https://storage.senti.ai/test/doc.pdf",
            "generated_at":   "{{timestamp}}",
        },
    },
    "market.signal": {
        "event":     "market.signal",
        "tenant_id": "{{tenant_id}}",
        "data": {
            "symbol":     "EURUSD",
            "signal":     "buy",
            "strength":   78,
            "price":      1.0923,
            "timeframe":  "4h",
            "strategy":   "momentum_ma_crossover",
            "generated_at":"{{timestamp}}",
        },
    },
}


class WebhookSimulator:
    """
    Webhook simulator for developer testing.
    Generates realistic event payloads and delivers them
    to the developer's configured webhook URL.
    Stores delivery history with response details.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db     = db
        self.client = httpx.AsyncClient(timeout=30)

    def _build_payload(self, event_type: str, tenant_id: str, overrides: dict = None) -> dict:
        template = WEBHOOK_EVENT_TEMPLATES.get(event_type)
        if not template:
            return {"event": event_type, "tenant_id": tenant_id, "data": overrides or {}}

        import copy, secrets
        payload = copy.deepcopy(template)
        now     = Chronos.utc_now().isoformat()
        rand_id = secrets.token_hex(6)

        def replace_vars(obj):
            if isinstance(obj, dict):
                return {k: replace_vars(v) for k, v in obj.items()}
            if isinstance(obj, str):
                return obj.replace("{{tenant_id}}", tenant_id)\
                           .replace("{{timestamp}}", now)\
                           .replace("{{id}}", rand_id)
            return obj

        payload = replace_vars(payload)
        if overrides:
            payload["data"].update(overrides)

        return payload

    async def simulate(
        self,
        tenant_id:  str,
        event_type: str,
        target_url: str,
        overrides:  dict = None,
        sign:       bool = True,
    ) -> dict:
        sim_id  = str(uuid.uuid4())
        payload = self._build_payload(event_type, tenant_id, overrides)

        headers = {
            "Content-Type":       "application/json",
            "X-Senti-Event":      event_type,
            "X-Senti-Timestamp":  Chronos.utc_now().isoformat(),
            "X-Senti-Delivery":   sim_id,
            "User-Agent":         "Senti-Webhook-Simulator/1.0",
        }

        if sign:
            import hmac, hashlib, os
            secret   = os.getenv("WEBHOOK_SECRET", "test-secret")
            body_str = json.dumps(payload)
            sig      = hmac.new(secret.encode(), body_str.encode(), hashlib.sha256).hexdigest()
            headers["X-Senti-Signature"] = f"sha256={sig}"

        start    = time.time()
        status   = None
        response = None
        error    = None

        try:
            resp     = await self.client.post(target_url, json=payload, headers=headers)
            status   = resp.status_code
            response = resp.text[:2000]  # Truncate large responses
        except httpx.TimeoutException:
            error = "Request timed out after 30 seconds"
        except httpx.ConnectError:
            error = "Connection refused — is your server running?"
        except Exception as e:
            error = str(e)

        delivery_ms = int((time.time() - start) * 1000)
        delivered   = status is not None and 200 <= status < 300

        # Store in DB
        async with self.db.acquire() as conn:
            await conn.execute(
                """INSERT INTO webhook_simulator_events
                   (sim_id, tenant_id, event_type, payload, target_url,
                    delivered, delivery_status, response_body, delivery_time_ms, last_attempt_at)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,NOW())""",
                sim_id, tenant_id, event_type,
                json.dumps(payload), target_url,
                delivered, status, response, delivery_ms,
            )

        return {
            "sim_id":       sim_id,
            "event_type":   event_type,
            "delivered":    delivered,
            "status_code":  status,
            "delivery_ms":  delivery_ms,
            "error":        error,
            "payload_sent": payload,
            "response":     response,
        }

    async def get_event_types(self) -> list:
        return list(WEBHOOK_EVENT_TEMPLATES.keys())

    async def get_history(
        self, tenant_id: str, limit: int = 20,
    ) -> list:
        async with self.db.acquire() as conn:
            rows = await conn.fetch(
                """SELECT sim_id, event_type, target_url, delivered, delivery_status,
                   delivery_time_ms, last_attempt_at
                   FROM webhook_simulator_events
                   WHERE tenant_id = $1
                   ORDER BY last_attempt_at DESC LIMIT $2""",
                tenant_id, limit,
            )
        return [dict(r) for r in rows]
