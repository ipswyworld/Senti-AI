import os, json, logging
from confluent_kafka import Consumer
from dotenv import load_dotenv
import httpx
# AUDIT REMEDIATION (Part K1): was `from senti_ml.integrations.whatsapp_sender`
# — a module path that does not exist (there is no senti_ml/integrations/). The
# real module is connectors/ml_integrations/whatsapp_sender.py, which
# Dockerfile.worker already copies into the image (see its header comment). This
# broken import made the notification_dispatcher service crash on startup. The
# try/except mirrors knowledge_worker/main.py for container-vs-local dev.
try:
    from connectors.ml_integrations.whatsapp_sender import WhatsAppSender
except (ImportError, ModuleNotFoundError):
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
    from connectors.ml_integrations.whatsapp_sender import WhatsAppSender

load_dotenv()

# A-06: channel credentials resolve through SECRETS_PROVIDER (env by default; file / gcp / vault), <NAME>_FILE honoured.
from ..common.secret_loader import get_secret  # noqa: E402

KAFKA_BROKERS       = os.getenv("KAFKA_BROKERS", "localhost:9092")
TELEGRAM_BOT_TOKEN  = get_secret("TELEGRAM_BOT_TOKEN")
SENDGRID_API_KEY    = get_secret("SENDGRID_API_KEY")
AT_API_KEY          = get_secret("AT_API_KEY")
AT_USERNAME         = os.getenv("AT_USERNAME", "sandbox")
FCM_SERVER_KEY      = get_secret("FCM_SERVER_KEY")
SENTI_API_URL       = os.getenv("SENTI_API_URL", "http://localhost:8000")
WHATSAPP_TOKEN      = get_secret("WHATSAPP_TOKEN")
WHATSAPP_PHONE_NUMBER_ID = os.getenv("WHATSAPP_PHONE_NUMBER_ID", "")

logger = logging.getLogger("notification_dispatcher")
logging.basicConfig(level="INFO")

PRIORITY_MAP = {
    "Critical": "[CRITICAL]",
    "High":     "[HIGH]",
    "Normal":   "[INFO]",
    "Low":      "[LOW]",
}


async def send_telegram(chat_id: str, message: str, priority: str):
    if not TELEGRAM_BOT_TOKEN:
        logger.warning("Telegram token not set")
        return
    prefix = PRIORITY_MAP.get(priority, "[INFO]")
    text  = f"{prefix} *Senti AI*\n\n{message}"
    async with httpx.AsyncClient() as client:
        await client.post(
            f"https://api.telegram.org/bot{TELEGRAM_BOT_TOKEN}/sendMessage",
            json={"chat_id": chat_id, "text": text, "parse_mode": "Markdown"},
        )


async def send_email(to_email: str, subject: str, body: str):
    if not SENDGRID_API_KEY:
        logger.warning("SendGrid not configured")
        return
    async with httpx.AsyncClient() as client:
        await client.post(
            "https://api.sendgrid.com/v3/mail/send",
            headers={"Authorization": f"Bearer {SENDGRID_API_KEY}"},
            json={
                "personalizations": [{"to": [{"email": to_email}]}],
                "from": {"email": "noreply@senti.ai", "name": "Senti AI"},
                "subject": subject,
                "content": [{"type": "text/plain", "value": body}],
            }
        )


async def send_sms(phone: str, message: str):
    if not AT_API_KEY:
        logger.warning("Africa's Talking not configured")
        return
    try:
        import africastalking
        africastalking.initialize(AT_USERNAME, AT_API_KEY)
        sms = africastalking.SMS
        sms.send(message[:160], [phone], sender_id="SENTI")
    except Exception as e:
        logger.error(f"SMS failed: {e}")


async def send_whatsapp(phone: str, message: str):
    if not WHATSAPP_TOKEN or WHATSAPP_TOKEN.startswith("senti_"):
        logger.info(f"[WhatsApp Dev Mode Notification] To: {phone} | Msg: {message}")
        return
    try:
        sender = WhatsAppSender()
        resp = await sender.send_text(phone, message)
        if "error" in resp:
            logger.error(f"WhatsApp API failed: {resp['error']}")
        else:
            logger.info("WhatsApp notification sent successfully")
    except Exception as e:
        logger.error(f"WhatsApp API failed: {e}")


async def dispatch_notification(event: dict):
    """Route notification to the right channel."""
    channel  = event.get("channel", "InApp")
    title    = event.get("title", "")
    body     = event.get("body", "")
    priority = event.get("priority", "Normal")
    metadata = event.get("metadata", {})
    message  = f"{title}\n\n{body}" if title else body

    if channel == "Telegram":
        chat_id = metadata.get("telegram_id", "")
        if chat_id:
            await send_telegram(str(chat_id), message, priority)

    elif channel == "Email":
        email = metadata.get("email", "")
        if email:
            await send_email(email, title or "Senti AI Notification", body)

    elif channel == "SMS":
        phone = metadata.get("phone", "")
        if phone:
            await send_sms(phone, f"Senti: {message}"[:160])

    elif channel == "WhatsApp":
        phone = metadata.get("phone", "")
        if phone:
            await send_whatsapp(phone, message)

    elif channel == "Push":
        fcm_token = metadata.get("fcm_token", "")
        if fcm_token and FCM_SERVER_KEY:
            async with httpx.AsyncClient() as client:
                await client.post(
                    "https://fcm.googleapis.com/fcm/send",
                    headers={"Authorization": f"key={FCM_SERVER_KEY}"},
                    json={
                        "to": fcm_token,
                        "notification": {"title": title, "body": body},
                        "data": metadata,
                    }
                )

    logger.info(f"Notification sent: {channel} | {priority} | {title[:50]}")


def run():
    import asyncio
    consumer = Consumer({
        "bootstrap.servers": KAFKA_BROKERS,
        "group.id":         "senti_notification_dispatcher",
        "auto.offset.reset":"latest",
    })
    consumer.subscribe(["senti.notifications"])
    logger.info("Notification dispatcher running...")

    while True:
        msg = consumer.poll(1.0)
        if msg is None or msg.error():
            continue
        try:
            event = json.loads(msg.value().decode())
            asyncio.run(dispatch_notification(event))
        except Exception as e:
            logger.error(f"Dispatch error: {e}")


if __name__ == "__main__":
    run()
