# senti_ml/business/receipt_engine.py
#
# A-45: send a receipt to the customer's phone over WhatsApp or SMS, for a POS sale, an invoice payment, or an
# issued invoice. The text is built here; delivery goes through the existing notification dispatcher
# (models/senti_ml/notifications/dispatcher.py), which consumes the `senti.notifications` Kafka topic and sends via
# Africa's Talking (SMS) or the WhatsApp Cloud API. Every request is logged in receipt_deliveries, queued or failed.
#
# The dispatcher prefixes SMS with "Senti: " and cuts at 160 characters, so SMS receipts are kept to 150.

import asyncio
import json
import logging
import os
import re
import uuid
from decimal import Decimal
from typing import Optional

logger = logging.getLogger("receipt_engine")

NOTIFICATIONS_TOPIC = "senti.notifications"
SMS_LIMIT = 150
WHATSAPP_ITEM_LIMIT = 25
METHOD_LABELS = {"cash": "cash", "mpesa": "M-Pesa", "card": "card", "bank": "bank transfer", "credit": "credit",
                 "split": "split payment"}


class ReceiptError(ValueError):
    pass


class ReceiptSourceNotFound(LookupError):
    pass


def normalise_ke_phone(raw: str) -> str:
    """07XX / 01XX / +254 / 254 / 7XX forms -> 2547XXXXXXXX or 2541XXXXXXXX. Anything else is refused."""
    digits = re.sub(r"[\s\-()+]", "", str(raw or ""))
    if not digits.isdigit():
        raise ReceiptError("phone must be a Kenyan mobile number")
    if digits.startswith("254"):
        local = digits[3:]
    elif digits.startswith("0"):
        local = digits[1:]
    else:
        local = digits
    if len(local) != 9 or local[0] not in "17":
        raise ReceiptError("phone must be a Kenyan mobile number (07XX XXX XXX or 01XX XXX XXX)")
    return "254" + local


def _kes(amount) -> str:
    return f"KES {Decimal(str(amount)):,.2f}"


def _fit_sms(text: str) -> str:
    return text if len(text) <= SMS_LIMIT else text[: SMS_LIMIT - 3].rstrip() + "..."


def render_receipt(kind: str, data: dict, business_name: str, channel: str) -> str:
    """Receipt text. `kind` is pos_sale | invoice_payment | invoice; `data` is the row(s) the engine loaded."""
    biz = (business_name or "Your shop").strip()
    if kind == "pos_sale":
        method = METHOD_LABELS.get(data.get("payment_method"), data.get("payment_method") or "")
        ref = f" ref {data['mpesa_receipt']}" if data.get("mpesa_receipt") else ""
        when = str(data.get("created_at", ""))[:10]
        if channel == "sms":
            short_biz = biz[:30]
            return _fit_sms(f"{short_biz} receipt {data['receipt_number']}: {_kes(data['total'])} paid by "
                            f"{method}{ref} on {when}. VAT {_kes(data.get('tax_amount', 0))}. Thank you.")
        lines = [f"*{biz}*", f"Receipt {data['receipt_number']}  {when}", ""]
        items = data.get("items") or []
        for it in items[:WHATSAPP_ITEM_LIMIT]:
            qty = Decimal(str(it.get("qty", 1)))
            amount = qty * Decimal(str(it.get("unit_price", 0)))
            lines.append(f"{it.get('name', 'Item')} x{qty.normalize()}  {_kes(amount)}")
        if len(items) > WHATSAPP_ITEM_LIMIT:
            lines.append(f"...and {len(items) - WHATSAPP_ITEM_LIMIT} more items")
        lines += ["", f"VAT: {_kes(data.get('tax_amount', 0))}", f"*Total: {_kes(data['total'])}*",
                  f"Paid by {method}{ref}", "", "Thank you for your business."]
        return "\n".join(lines)

    if kind == "invoice_payment":
        method = METHOD_LABELS.get(data.get("method"), data.get("method") or "")
        ref = f" ref {data['reference']}" if data.get("reference") else ""
        balance = Decimal(str(data.get("balance_due", 0)))
        tail = "Paid in full." if balance <= 0 else f"Balance {_kes(balance)}."
        if channel == "sms":
            return _fit_sms(f"{biz[:30]}: received {_kes(data['amount'])} by {method}{ref} for invoice "
                            f"{data['invoice_number']}. {tail} Thank you.")
        return "\n".join([f"*{biz}*", "Payment received", "",
                          f"Invoice: {data['invoice_number']}", f"Amount: {_kes(data['amount'])}",
                          f"Method: {method}{ref}", f"Date: {str(data.get('paid_on', ''))[:10]}", "", tail,
                          "", "Thank you."])

    if kind == "invoice":
        due = str(data.get("due_date") or "")[:10]
        if channel == "sms":
            return _fit_sms(f"{biz[:30]} invoice {data['invoice_number']}: {_kes(data['balance_due'])} due "
                            f"{due}. Thank you.")
        lines = [f"*{biz}*", f"Invoice {data['invoice_number']}  {str(data.get('invoice_date') or '')[:10]}", ""]
        for ln in (data.get("lines") or [])[:WHATSAPP_ITEM_LIMIT]:
            lines.append(f"{ln['description']}  {_kes(ln['line_total'])}")
        lines += ["", f"VAT: {_kes(data.get('vat_amount', 0))}", f"*Total: {_kes(data['total_amount'])}*",
                  f"Balance due: {_kes(data['balance_due'])} by {due}"]
        return "\n".join(lines)

    raise ReceiptError("source_type must be pos_sale, invoice_payment or invoice")


class KafkaPublisher:
    """Thin wrapper so the engine can be tested with a fake. Created lazily; a missing broker is a failed delivery,
    never a crash of the sale or payment that asked for the receipt."""

    def __init__(self, brokers: Optional[str] = None):
        self.brokers = brokers or os.getenv("KAFKA_BROKERS", "localhost:9092")
        self._producer = None

    def publish(self, topic: str, event: dict) -> None:
        if self._producer is None:
            from confluent_kafka import Producer  # imported here so the engine loads without Kafka installed
            self._producer = Producer({"bootstrap.servers": self.brokers})
        self._producer.produce(topic, json.dumps(event, default=str).encode())
        remaining = self._producer.flush(5)
        if remaining:
            raise RuntimeError("notification broker did not acknowledge the receipt")


class ReceiptEngine:
    def __init__(self, db, invoices, publisher=None):
        self.db = db
        self.invoices = invoices
        self.publisher = publisher or KafkaPublisher()

    async def _load(self, tenant_id: str, source_type: str, source_id: uuid.UUID) -> dict:
        if source_type == "pos_sale":
            row = await self.db.fetchrow(
                """SELECT receipt_number, items, total, tax_amount, payment_method, mpesa_receipt, created_at
                   FROM pos_transactions WHERE transaction_id = $1 AND tenant_id = $2""", source_id, tenant_id)
            if not row:
                raise ReceiptSourceNotFound(str(source_id))
            data = dict(row)
            if isinstance(data.get("items"), str):
                data["items"] = json.loads(data["items"])
            return data
        if source_type == "invoice_payment":
            row = await self.db.fetchrow(
                """SELECT p.amount, p.method, p.reference, p.paid_on, i.invoice_number, i.balance_due
                   FROM sales_invoice_payments p JOIN sales_invoices i ON i.invoice_id = p.invoice_id
                   WHERE p.payment_id = $1 AND p.tenant_id = $2""", source_id, tenant_id)
            if not row:
                raise ReceiptSourceNotFound(str(source_id))
            return dict(row)
        if source_type == "invoice":
            data = await self.invoices.get_invoice(tenant_id, str(source_id))
            if data["status"] in ("draft", "void"):
                raise ReceiptError(f"a {data['status']} invoice cannot be sent")
            return data
        raise ReceiptError("source_type must be pos_sale, invoice_payment or invoice")

    async def send_receipt(self, tenant_id: str, body: dict, requested_by: Optional[str] = None) -> dict:
        channel = body.get("channel", "whatsapp")
        if channel not in ("sms", "whatsapp"):
            raise ReceiptError("channel must be sms or whatsapp")
        source_type = body.get("source_type", "")
        try:
            source_id = uuid.UUID(str(body.get("source_id")))
        except ValueError as exc:
            raise ReceiptError("source_id must be a UUID") from exc
        phone = normalise_ke_phone(body.get("phone", ""))
        data = await self._load(tenant_id, source_type, source_id)
        business_name = await self.db.fetchval("SELECT name FROM tenants WHERE tenant_id = $1", tenant_id)
        text = render_receipt(source_type, data, business_name or "", channel)

        status, error = "queued", None
        try:
            # flush() blocks for up to 5s; keep it off the event loop
            await asyncio.to_thread(self.publisher.publish, NOTIFICATIONS_TOPIC, {
                "channel": "SMS" if channel == "sms" else "WhatsApp",
                "title": "", "body": text, "priority": "Normal",
                "metadata": {"phone": phone, "tenant_id": tenant_id, "kind": "receipt", "source_type": source_type},
            })
        except Exception as exc:  # broker down, library missing: record it, do not fail the caller's sale
            status, error = "failed", str(exc)[:500]
            logger.warning("receipt delivery failed for %s %s: %s", source_type, source_id, exc)

        row = await self.db.fetchrow(
            """INSERT INTO receipt_deliveries
                   (tenant_id, source_type, source_id, channel, phone, body, status, error, requested_by)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
               RETURNING delivery_id, status, created_at""",
            tenant_id, source_type, source_id, channel, phone, text, status, error, requested_by)
        return {"delivery_id": str(row["delivery_id"]), "status": row["status"], "channel": channel,
                "phone": phone, "body": text, "error": error}

    async def list_deliveries(self, tenant_id: str, source_id: str) -> list:
        rows = await self.db.fetch(
            """SELECT delivery_id, source_type, channel, phone, status, error, created_at FROM receipt_deliveries
               WHERE tenant_id = $1 AND source_id = $2 ORDER BY created_at DESC""",
            tenant_id, uuid.UUID(source_id))
        return [{k: (str(v) if not isinstance(v, (str, type(None))) else v) for k, v in dict(r).items()}
                for r in rows]
