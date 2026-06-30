# senti_ml/integrations/erp/sync_orchestrator.py
# The brain of the ERP integration - orchestrates bidirectional sync

import asyncio, json, logging, uuid
from datetime import datetime, timezone
from typing import Optional
import httpx
from confluent_kafka import Producer, Consumer

from .canonical import CanonicalCustomer, CanonicalInvoice, CanonicalPayment, SyncEvent
from .base_connector import ERPConnector

logger = logging.getLogger("erp_orchestrator")


class SyncOrchestrator:
    """
    Orchestrates bidirectional sync between ERPs and Senti.

    Flow:
      ERP Webhook -> parse -> canonical -> PG -> Kafka event -> AI/alerts
      Senti action -> Kafka -> outbound queue -> ERP API write
    """

    def __init__(self, kafka_brokers: str, senti_api_url: str):
        self.kafka_brokers  = kafka_brokers
        self.senti_api_url  = senti_api_url
        self.kafka_producer = Producer({"bootstrap.servers": kafka_brokers})
        self.http           = httpx.AsyncClient(timeout=30)

    async def process_inbound_webhook(
        self,
        connector:     ERPConnector,
        webhook_payload: dict,
        db_pool,
    ) -> list[str]:
        """
        Process an inbound webhook from an ERP.
        Returns list of canonical IDs that were created/updated.
        """
        events    = await connector.parse_webhook(webhook_payload)
        processed = []

        for event in events:
            try:
                canonical_id = await self._upsert_canonical(
                    event["entity_type"],
                    event["data"],
                    connector.config.tenant_id,
                    connector.config.connection_id,
                    db_pool,
                )
                processed.append(canonical_id)

                # Emit to Kafka for downstream (AI, alerts, analytics)
                self._emit_kafka_event(SyncEvent(
                    connection_id=connector.config.connection_id,
                    tenant_id=connector.config.tenant_id,
                    direction="inbound",
                    entity_type=event["entity_type"],
                    event_type=event["event_type"],
                    payload={**event["data"], "canonical_id": canonical_id},
                ))

                # Log the sync
                await self._log_sync(
                    connector.config.connection_id,
                    connector.config.tenant_id,
                    "inbound", event["entity_type"],
                    event.get("entity_id", ""),
                    canonical_id, "create_or_update",
                    None, event["data"], None, True, None,
                    db_pool,
                )

            except Exception as e:
                logger.error(f"Inbound event processing failed: {e}")
                await self._log_sync(
                    connector.config.connection_id,
                    connector.config.tenant_id,
                    "inbound", event.get("entity_type", "unknown"),
                    event.get("entity_id", ""), None, "error",
                    None, event.get("data", {}), None, False, str(e),
                    db_pool,
                )

        return processed

    async def run_full_sync(
        self,
        connector: ERPConnector,
        modules:   list[str],
        db_pool,
        modified_since: str = None,
    ) -> dict:
        """
        Run a full bidirectional sync for specified modules.
        Called on initial setup or manual sync trigger.
        """
        results = {"synced": {}, "errors": {}}

        for module in modules:
            try:
                if module == "customers":
                    records = await connector.fetch_customers(modified_since=modified_since)
                    count   = 0
                    for r in records:
                        await self._upsert_canonical("customer", r, connector.config.tenant_id, connector.config.connection_id, db_pool)
                        count += 1
                    results["synced"]["customers"] = count

                elif module == "invoices":
                    records = await connector.fetch_invoices(modified_since=modified_since)
                    count   = 0
                    for r in records:
                        await self._upsert_canonical("invoice", r, connector.config.tenant_id, connector.config.connection_id, db_pool)
                        count += 1
                    results["synced"]["invoices"] = count

                elif module == "payments":
                    records = await connector.fetch_payments(modified_since=modified_since)
                    count   = 0
                    for r in records:
                        await self._upsert_canonical("payment", r, connector.config.tenant_id, connector.config.connection_id, db_pool)
                        # Publish payment event to Kafka (triggers reconciliation with M-Pesa)
                        self._emit_kafka_event(SyncEvent(
                            connection_id=connector.config.connection_id,
                            tenant_id=connector.config.tenant_id,
                            direction="inbound",
                            entity_type="payment",
                            event_type="payment.synced",
                            payload=r,
                        ))
                        count += 1
                    results["synced"]["payments"] = count

                elif module == "accounts":
                    records = await connector.fetch_accounts()
                    count   = 0
                    for r in records:
                        await self._upsert_canonical("account", r, connector.config.tenant_id, connector.config.connection_id, db_pool)
                        count += 1
                    results["synced"]["accounts"] = count

                elif module == "products":
                    records = await connector.fetch_products()
                    count   = 0
                    for r in records:
                        await self._upsert_canonical("product", r, connector.config.tenant_id, connector.config.connection_id, db_pool)
                        count += 1
                    results["synced"]["products"] = count

            except Exception as e:
                logger.error(f"Module sync failed [{module}]: {e}")
                results["errors"][module] = str(e)

        return results

    async def push_mpesa_payment_to_erp(
        self,
        connector:   ERPConnector,
        payment_data: dict,
        db_pool,
    ) -> dict:
        """
        When an M-Pesa payment is received in Senti (Phase C callback),
        automatically push it to the connected ERP.
        This is the Kenya-specific killer feature.
        """
        result = await connector.push_payment(payment_data)
        if result.get("erp_id"):
            self._emit_kafka_event(SyncEvent(
                connection_id=connector.config.connection_id,
                tenant_id=connector.config.tenant_id,
                direction="outbound",
                entity_type="payment",
                event_type="payment.pushed_to_erp",
                payload={**payment_data, "erp_id": result["erp_id"]},
            ))
        return result

    async def detect_conflicts(
        self,
        entity_type:  str,
        canonical_id: str,
        erp_data:     dict,
        senti_data:   dict,
        db_pool,
    ) -> list[str]:
        """
        Compare ERP data vs canonical (Senti) data.
        Returns list of field names that conflict.
        """
        COMPARABLE_FIELDS = {
            "invoice":  ["total", "status", "balance", "due_date"],
            "customer": ["name", "email", "balance"],
            "payment":  ["amount", "date", "reference"],
            "account":  ["balance", "is_active"],
        }

        fields   = COMPARABLE_FIELDS.get(entity_type, [])
        conflicts = []

        for field in fields:
            erp_val   = erp_data.get(field)
            senti_val = senti_data.get(field)
            if erp_val is not None and senti_val is not None:
                if str(erp_val).strip() != str(senti_val).strip():
                    conflicts.append(field)

        return conflicts

    async def resolve_conflict(
        self,
        conflict_id: str,
        resolution:  str,  # erp_wins|senti_wins|manual
        db_pool,
    ):
        """Apply a conflict resolution decision."""
        await db_pool.execute(
            "UPDATE erp_conflicts SET resolution = $1, resolved_at = NOW() WHERE conflict_id = $2",
            resolution, conflict_id,
        )

    # -- INTERNAL HELPERS ------------------------------------------

    async def _upsert_canonical(
        self, entity_type: str, data: dict, tenant_id: str, connection_id: str, db_pool
    ) -> str:
        """Insert or update a canonical record. Returns canonical_id."""
        erp_id   = str(data.get("erp_id", ""))
        ext_key  = f'{{"{connection_id}": "{erp_id}"}}'

        if entity_type == "customer":
            result = await db_pool.fetchrow(
                r"""INSERT INTO canonical_customers
                    (tenant_id, external_ids, name, email, phone, currency, tax_number, balance, is_active)
                    VALUES ($1, $2::jsonb, $3, $4, $5, $6, $7, $8, $9)
                    ON CONFLICT ((external_ids->>'""" + connection_id + r"""'))
                    DO UPDATE SET
                        name       = EXCLUDED.name,
                        email      = EXCLUDED.email,
                        phone      = EXCLUDED.phone,
                        balance    = EXCLUDED.balance,
                        version    = canonical_customers.version + 1,
                        updated_at = NOW()
                    RETURNING canonical_id""",
                tenant_id, ext_key,
                data.get("name", ""), data.get("email"), data.get("phone"),
                data.get("currency", "KES"), data.get("tax_number"),
                float(data.get("balance", 0)), data.get("is_active", True),
            )
            return str(result["canonical_id"]) if result else str(uuid.uuid4())

        elif entity_type == "invoice":
            result = await db_pool.fetchrow(
                """INSERT INTO canonical_invoices
                   (tenant_id, external_ids, invoice_number, date, due_date, subtotal, tax_amount, total, balance, amount_paid, currency, status)
                   VALUES ($1, $2::jsonb, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                   ON CONFLICT DO NOTHING
                   RETURNING canonical_id""",
                tenant_id, ext_key,
                data.get("invoice_number", erp_id),
                data.get("date"), data.get("due_date"),
                float(data.get("subtotal", 0)), float(data.get("tax_amount", 0)),
                float(data.get("total", 0)), float(data.get("balance", 0)),
                float(data.get("amount_paid", 0)),
                data.get("currency", "KES"), data.get("status", "draft"),
            )
            return str(result["canonical_id"]) if result else str(uuid.uuid4())

        elif entity_type == "payment":
            result = await db_pool.fetchrow(
                """INSERT INTO canonical_payments
                   (tenant_id, external_ids, amount, date, method, reference, mpesa_receipt, currency, status)
                   VALUES ($1, $2::jsonb, $3, $4, $5, $6, $7, $8, $9)
                   ON CONFLICT DO NOTHING
                   RETURNING canonical_id""",
                tenant_id, ext_key,
                float(data.get("amount", 0)), data.get("date"),
                data.get("method", "bank"), data.get("reference"),
                data.get("mpesa_receipt"),
                data.get("currency", "KES"), data.get("status", "settled"),
            )
            return str(result["canonical_id"]) if result else str(uuid.uuid4())

        return str(uuid.uuid4())

    def _emit_kafka_event(self, event: SyncEvent):
        try:
            self.kafka_producer.produce(
                "senti.erp.events",
                key=event.tenant_id.encode(),
                value=json.dumps({
                    "connection_id": event.connection_id,
                    "tenant_id":     event.tenant_id,
                    "direction":     event.direction,
                    "entity_type":   event.entity_type,
                    "event_type":    event.event_type,
                    "trace_id":      event.trace_id,
                    "timestamp":     event.timestamp,
                    "payload":       event.payload,
                }).encode(),
            )
            self.kafka_producer.poll(0)
        except Exception as e:
            logger.warning(f"Kafka emit failed: {e}")

    async def _log_sync(
        self, connection_id, tenant_id, direction, entity_type,
        entity_id, canonical_id, event_type, before, after, erp_response,
        success, error, db_pool,
    ):
        try:
            await db_pool.execute(
                """INSERT INTO erp_sync_log
                   (connection_id, tenant_id, direction, entity_type, entity_id, canonical_id,
                    event_type, before_state, after_state, erp_response, success, error_message)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)""",
                connection_id, tenant_id, direction, entity_type, entity_id, canonical_id,
                event_type,
                json.dumps(before) if before else None,
                json.dumps(after)  if after  else None,
                json.dumps(erp_response) if erp_response else None,
                success, error,
            )
        except Exception as e:
            logger.warning(f"Sync log insert failed: {e}")
