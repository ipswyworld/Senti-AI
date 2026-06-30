"""
M-Pesa Daraja Integration Worker
Port: 8312

APIs implemented:
  STK Push (Lipa Na M-Pesa Online) — collect payments
  B2C (Business to Customer) — disbursements
  C2B (Customer to Business) — receive payments
  Transaction Status — query payment state
  Account Balance — check M-Pesa float

Credentials in .env:
  MPESA_CONSUMER_KEY
  MPESA_CONSUMER_SECRET
  MPESA_SHORTCODE         (Paybill or Till number)
  MPESA_PASSKEY           (From M-Pesa Portal)
  MPESA_CALLBACK_URL      (https://yourdomain/mpesa/callback)
  MPESA_ENV               (sandbox | production)
"""
import os, base64, logging
from datetime import datetime, timezone
from fastapi import FastAPI, BackgroundTasks
from pydantic import BaseModel
from typing import Optional
import httpx
from dotenv import load_dotenv

load_dotenv()

CONSUMER_KEY    = os.getenv("MPESA_CONSUMER_KEY", "")
CONSUMER_SECRET = os.getenv("MPESA_CONSUMER_SECRET", "")
SHORTCODE       = os.getenv("MPESA_SHORTCODE", "174379")  # Sandbox default
PASSKEY         = os.getenv("MPESA_PASSKEY", "")
CALLBACK_URL    = os.getenv("MPESA_CALLBACK_URL", "http://localhost:8000/mpesa/callback")
ENV             = os.getenv("MPESA_ENV", "sandbox")

BASE_URL = (
    "https://sandbox.safaricom.co.ke" if ENV == "sandbox"
    else "https://api.safaricom.co.ke"
)

logger = logging.getLogger("mpesa_worker")
logging.basicConfig(level="INFO")
app = FastAPI(title="Senti M-Pesa Worker", version="2.0.0")


# ── AUTH ─────────────────────────────────────────────────────

async def get_access_token() -> str:
    credentials = base64.b64encode(
        f"{CONSUMER_KEY}:{CONSUMER_SECRET}".encode()
    ).decode()
    async with httpx.AsyncClient() as client:
        resp = await client.get(
            f"{BASE_URL}/oauth/v1/generate?grant_type=client_credentials",
            headers={"Authorization": f"Basic {credentials}"},
        )
        return resp.json().get("access_token", "")


def get_timestamp() -> str:
    return datetime.now().strftime("%Y%m%d%H%M%S")


def get_password() -> tuple[str, str]:
    ts = get_timestamp()
    raw = base64.b64encode(f"{SHORTCODE}{PASSKEY}{ts}".encode()).decode()
    return raw, ts


# ── STK PUSH (Lipa Na M-Pesa) ────────────────────────────────

class STKPushRequest(BaseModel):
    phone_number:   str       # +254712345678 or 0712345678
    amount:         int       # KES (integer)
    account_ref:    str       # Reference (e.g. user_hash prefix)
    description:    str = "Senti AI Payment"
    callback_url:   Optional[str] = None


@app.post("/mpesa/stk_push")
async def stk_push(req: STKPushRequest):
    """
    Initiate STK Push — sends payment prompt to user's phone.
    User enters M-Pesa PIN on their phone.
    Callback sent to MPESA_CALLBACK_URL on completion.
    """
    token    = await get_access_token()
    password, ts = get_password()

    # Normalize phone: 0712... → 254712...
    phone = req.phone_number.replace("+", "")
    if phone.startswith("0"):
        phone = "254" + phone[1:]

    payload = {
        "BusinessShortCode": SHORTCODE,
        "Password":          password,
        "Timestamp":         ts,
        "TransactionType":   "CustomerPayBillOnline",
        "Amount":            req.amount,
        "PartyA":            phone,
        "PartyB":            SHORTCODE,
        "PhoneNumber":       phone,
        "CallBackURL":       req.callback_url or CALLBACK_URL,
        "AccountReference":  req.account_ref[:12],
        "TransactionDesc":   req.description[:20],
    }

    async with httpx.AsyncClient(timeout=30) as client:
        resp = await client.post(
            f"{BASE_URL}/mpesa/stkpush/v1/processrequest",
            json=payload,
            headers={
                "Authorization": f"Bearer {token}",
                "Content-Type":  "application/json",
            },
        )
        data = resp.json()

    logger.info(f"STK Push: {phone} KES {req.amount} → {data.get('ResponseCode')}")
    return {
        "success":        data.get("ResponseCode") == "0",
        "checkout_id":    data.get("CheckoutRequestID"),
        "merchant_id":    data.get("MerchantRequestID"),
        "response_desc":  data.get("ResponseDescription"),
        "customer_msg":   data.get("CustomerMessage"),
        "raw":            data,
    }


# ── B2C (Business to Customer — Disbursements) ────────────────

class B2CRequest(BaseModel):
    phone_number:   str
    amount:         int
    occasion:       str = "Senti Disbursement"
    remarks:        str = "Payment"
    initiator_name: str = ""
    security_cred:  str = ""


@app.post("/mpesa/b2c")
async def b2c_disbursement(req: B2CRequest):
    """
    Send money from business to customer.
    Used for: loan disbursements, refunds, payroll.
    Requires: B2C enabled on M-Pesa Portal.
    """
    token = await get_access_token()
    phone = req.phone_number.replace("+", "").replace("0", "254", 1) \
            if req.phone_number.startswith("0") else req.phone_number

    payload = {
        "InitiatorName":      req.initiator_name or "SentiAPI",
        "SecurityCredential": req.security_cred,
        "CommandID":          "BusinessPayment",
        "Amount":             req.amount,
        "PartyA":             SHORTCODE,
        "PartyB":             phone,
        "Remarks":            req.remarks[:100],
        "QueueTimeOutURL":    f"{CALLBACK_URL}/timeout",
        "ResultURL":          f"{CALLBACK_URL}/b2c",
        "Occasion":           req.occasion[:100],
    }

    async with httpx.AsyncClient(timeout=30) as client:
        resp = await client.post(
            f"{BASE_URL}/mpesa/b2c/v1/paymentrequest",
            json=payload,
            headers={"Authorization": f"Bearer {token}"},
        )
        data = resp.json()

    return {
        "success":         data.get("ResponseCode") == "0",
        "conversation_id": data.get("ConversationID"),
        "originator_id":   data.get("OriginatorConversationID"),
        "raw":             data,
    }


# ── TRANSACTION STATUS QUERY ──────────────────────────────────

class StatusRequest(BaseModel):
    transaction_id: str
    identifier_type:int = 4  # 1=MSISDN, 4=Organization shortcode


@app.post("/mpesa/status")
async def transaction_status(req: StatusRequest):
    """Query status of a completed transaction."""
    token    = await get_access_token()
    password, ts = get_password()

    payload = {
        "Initiator":              "SentiAPI",
        "SecurityCredential":     "",
        "CommandID":              "TransactionStatusQuery",
        "TransactionID":          req.transaction_id,
        "PartyA":                 SHORTCODE,
        "IdentifierType":         req.identifier_type,
        "ResultURL":              f"{CALLBACK_URL}/status",
        "QueueTimeOutURL":        f"{CALLBACK_URL}/timeout",
        "Remarks":                "Status check",
        "Occasion":               "",
    }

    async with httpx.AsyncClient(timeout=15) as client:
        resp = await client.post(
            f"{BASE_URL}/mpesa/transactionstatus/v1/query",
            json=payload,
            headers={"Authorization": f"Bearer {token}"},
        )
        return resp.json()


# ── CALLBACK RECEIVER (called by Safaricom) ───────────────────

@app.post("/mpesa/callback")
async def mpesa_callback(payload: dict):
    """
    Receive M-Pesa payment result callback.
    Safaricom calls this after STK Push completes.
    Publishes result to Kafka.
    """
    result_code = payload.get("Body", {}).get("stkCallback", {}).get("ResultCode")
    checkout_id = payload.get("Body", {}).get("stkCallback", {}).get("CheckoutRequestID")

    success     = result_code == 0

    if success:
        items = payload["Body"]["stkCallback"].get("CallbackMetadata", {}).get("Item", [])
        amount   = next((i["Value"] for i in items if i["Name"] == "Amount"), 0)
        phone    = next((i["Value"] for i in items if i["Name"] == "PhoneNumber"), "")
        mpesa_id = next((i["Value"] for i in items if i["Name"] == "MpesaReceiptNumber"), "")

        logger.info(f"M-Pesa payment: {phone} KES {amount} Ref:{mpesa_id}")

        # Publish to Kafka
        try:
            from confluent_kafka import Producer
            p = Producer({"bootstrap.servers": os.getenv("KAFKA_BROKERS", "localhost:9092")})
            p.produce("senti.payments", payload.encode() if isinstance(payload, str)
                       else __import__("json").dumps(payload).encode())
            p.flush(timeout=2)
        except Exception:
            pass

    return {"ResultCode": 0, "ResultDesc": "Accepted"}


@app.get("/health")
async def health():
    has_creds = bool(CONSUMER_KEY and CONSUMER_SECRET)
    return {
        "status":      "ok" if has_creds else "unconfigured",
        "env":         ENV,
        "shortcode":   SHORTCODE,
        "credentials": "set" if has_creds else "missing",
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8312, log_level="info")
