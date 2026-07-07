# senti_ml/integrations/whatsapp_sender.py
# WhatsApp Business Cloud API messaging
# Webhook receiving already exists — this adds outbound messaging

import os, logging, httpx
from typing import Optional
import asyncpg

logger = logging.getLogger("integrations.whatsapp")

WA_API_VERSION = "v18.0"
WA_BASE_URL    = f"https://graph.facebook.com/{WA_API_VERSION}"


class WhatsAppSender:
    """
    WhatsApp Business Cloud API — outbound message sender.
    Supports: text, templates, interactive buttons, lists, media.
    All messages route through Senti AI policy layer.
    """

    def __init__(self):
        self.phone_number_id = os.getenv("WA_PHONE_NUMBER_ID") or os.getenv("WHATSAPP_PHONE_NUMBER_ID", "")
        self.access_token    = os.getenv("WA_ACCESS_TOKEN") or os.getenv("WHATSAPP_TOKEN", "")
        self.client          = httpx.AsyncClient(timeout=30)
        self.base_url        = f"{WA_BASE_URL}/{self.phone_number_id}/messages"

    def _headers(self) -> dict:
        return {
            "Authorization": f"Bearer {self.access_token}",
            "Content-Type":  "application/json",
        }

    async def send_text(
        self,
        to:        str,   # Phone number with country code: 254712345678
        body:      str,
        preview_url:bool = False,
    ) -> dict:
        payload = {
            "messaging_product": "whatsapp",
            "recipient_type":    "individual",
            "to":                to.lstrip("+"),
            "type":              "text",
            "text":              {"preview_url": preview_url, "body": body},
        }
        return await self._send(payload)

    async def send_template(
        self,
        to:            str,
        template_name: str,
        language_code: str = "en_US",
        components:    list = None,
    ) -> dict:
        payload = {
            "messaging_product": "whatsapp",
            "to":                to.lstrip("+"),
            "type":              "template",
            "template": {
                "name":       template_name,
                "language":   {"code": language_code},
                "components": components or [],
            },
        }
        return await self._send(payload)

    async def send_interactive_buttons(
        self,
        to:      str,
        body:    str,
        header:  Optional[str],
        footer:  Optional[str],
        buttons: list,   # [{"id": "btn1", "title": "Yes"}]
    ) -> dict:
        payload = {
            "messaging_product": "whatsapp",
            "to":                to.lstrip("+"),
            "type":              "interactive",
            "interactive": {
                "type": "button",
                "body": {"text": body},
                "action": {
                    "buttons": [
                        {"type":"reply","reply":{"id":b["id"],"title":b["title"]}}
                        for b in buttons[:3]  # WhatsApp max 3 buttons
                    ],
                },
            },
        }
        if header:
            payload["interactive"]["header"] = {"type":"text","text":header}
        if footer:
            payload["interactive"]["footer"] = {"type":"text","text":footer}
        return await self._send(payload)

    async def send_list(
        self,
        to:           str,
        body:         str,
        button_label: str,
        sections:     list,
        header:       Optional[str] = None,
        footer:       Optional[str] = None,
    ) -> dict:
        payload = {
            "messaging_product": "whatsapp",
            "to":                to.lstrip("+"),
            "type":              "interactive",
            "interactive": {
                "type": "list",
                "body": {"text": body},
                "action": {"button": button_label, "sections": sections},
            },
        }
        if header:
            payload["interactive"]["header"] = {"type":"text","text":header}
        if footer:
            payload["interactive"]["footer"] = {"type":"text","text":footer}
        return await self._send(payload)

    async def send_document(
        self,
        to:       str,
        doc_url:  str,
        filename: str,
        caption:  Optional[str] = None,
    ) -> dict:
        doc = {"link": doc_url, "filename": filename}
        if caption:
            doc["caption"] = caption
        payload = {
            "messaging_product": "whatsapp",
            "to":                to.lstrip("+"),
            "type":              "document",
            "document":          doc,
        }
        return await self._send(payload)

    async def mark_as_read(self, message_id: str) -> dict:
        payload = {
            "messaging_product": "whatsapp",
            "status":            "read",
            "message_id":        message_id,
        }
        return await self._send(payload)

    async def _send(self, payload: dict) -> dict:
        if not self.access_token or not self.phone_number_id:
            logger.warning("WhatsApp not configured — WA_ACCESS_TOKEN and WA_PHONE_NUMBER_ID required")
            return {"error": "whatsapp_not_configured"}

        try:
            resp = await self.client.post(
                self.base_url, json=payload, headers=self._headers(),
            )
            data = resp.json()
            if resp.status_code not in (200, 201):
                logger.error(f"WhatsApp API error: {data}")
                return {"error": data.get("error", {}).get("message", "Unknown error")}
            return data
        except Exception as e:
            logger.error(f"WhatsApp send failed: {e}")
            return {"error": str(e)}

    # ── SENTI AI HELPERS ──────────────────────────────────────────

    async def send_ai_response(
        self,
        to:       str,
        message:  str,
        truncate: int = 4096,
    ) -> dict:
        """Send an AI-generated response. Truncates to WhatsApp limit."""
        if len(message) > truncate:
            message = message[:truncate-3] + "..."
        return await self.send_text(to, message)

    async def send_market_alert(
        self,
        to:      str,
        symbol:  str,
        signal:  str,
        price:   float,
        details: str,
    ) -> dict:
        """Send a formatted market signal alert."""
        direction_label = "[BUY]" if "buy" in signal.lower() else "[SELL]" if "sell" in signal.lower() else "[HOLD]"
        body = (
            f"{direction_label} *SENTI MARKETS ALERT*\n\n"
            f"Symbol: *{symbol}*\n"
            f"Signal: *{signal.upper()}*\n"
            f"Price: *{price:,.4f}*\n\n"
            f"{details}"
        )
        return await self.send_text(to, body)

    async def send_payment_confirmation(
        self,
        to:        str,
        amount:    float,
        currency:  str,
        reference: str,
        recipient: str,
    ) -> dict:
        body = (
            f"*Payment Confirmed*\n\n"
            f"Amount: *{currency} {amount:,.2f}*\n"
            f"To: {recipient}\n"
            f"Ref: {reference}\n\n"
            f"Powered by Senti AI"
        )
        return await self.send_text(to, body)

    async def send_payslip_notification(
        self,
        to:          str,
        employee:    str,
        net_pay:     float,
        pay_period:  str,
        doc_url:     str,
    ) -> dict:
        await self.send_text(
            to,
            f"*Payslip Ready — {pay_period}*\n\n"
            f"Hi {employee}, your payslip for {pay_period} is ready.\n"
            f"Net Pay: *KES {net_pay:,.2f}*\n\n"
            f"Your payslip document is attached below.",
        )
        return await self.send_document(to, doc_url, f"Payslip_{pay_period}.pdf", "Your payslip")
