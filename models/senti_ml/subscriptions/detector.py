# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
"""
Subscription Intelligence Module
Port: 8313

Four functions:
  1. DETECT  — identify recurring charges from transactions
  2. TRACK   — maintain subscription state machine
  3. PREDICT — forecast next billing, monthly burn, renewal risk
  4. ALERT   — notify before renewal, flag anomalies

Input sources:
  - Bank statement CSV/PDF (uploaded by user)
  - M-Pesa transaction history
  - Manual entry
  - Kafka payment events

State machine:
  active → paused → cancelled → expired
  active → failed_payment → suspended
  trial → active | cancelled
"""
import re, json, os, logging
from datetime import datetime, timedelta, timezone
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
from fastapi import FastAPI, UploadFile, File
from pydantic import BaseModel
import httpx
from collections import defaultdict
from dotenv import load_dotenv

load_dotenv()

SENTI_API_URL = os.getenv("SENTI_API_URL", "http://localhost:8000")
KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")

logger = logging.getLogger("subscription_detector")
logging.basicConfig(level="INFO")
app = FastAPI(title="Senti Subscription Intelligence", version="2.0.0")


# ── MERCHANT KNOWLEDGE BASE ──────────────────────────────────

KNOWN_SUBSCRIPTIONS = {
    # SaaS
    "Netflix":      {"category": "streaming",     "typical_amount_range": (600, 1500),   "cadence": "monthly"},
    "Spotify":      {"category": "streaming",     "typical_amount_range": (350, 800),    "cadence": "monthly"},
    "YouTube":      {"category": "streaming",     "typical_amount_range": (250, 500),    "cadence": "monthly"},
    "Showmax":      {"category": "streaming",     "typical_amount_range": (300, 800),    "cadence": "monthly"},
    "Zoom":         {"category": "saas",          "typical_amount_range": (1000, 5000),  "cadence": "monthly"},
    "Microsoft 365":{"category": "saas",          "typical_amount_range": (700, 2000),   "cadence": "monthly"},
    "Google Workspace":{"category": "saas",       "typical_amount_range": (800, 3000),   "cadence": "monthly"},
    "Canva":        {"category": "saas",          "typical_amount_range": (500, 1200),   "cadence": "monthly"},
    "Adobe":        {"category": "saas",          "typical_amount_range": (1500, 4000),  "cadence": "monthly"},
    "QuickBooks":   {"category": "accounting",    "typical_amount_range": (1000, 3000),  "cadence": "monthly"},
    "Dropbox":      {"category": "storage",       "typical_amount_range": (400, 1200),   "cadence": "monthly"},
    # Kenyan services
    "Safaricom":    {"category": "utility",       "typical_amount_range": (200, 5000),   "cadence": "monthly"},
    "KPLC":         {"category": "utility",       "typical_amount_range": (500, 10000),  "cadence": "monthly"},
    "Nairobi Water":{"category": "utility",       "typical_amount_range": (200, 2000),   "cadence": "monthly"},
    "DStv":         {"category": "streaming",     "typical_amount_range": (400, 3500),   "cadence": "monthly"},
    "Startimes":    {"category": "streaming",     "typical_amount_range": (250, 800),    "cadence": "monthly"},
    "Liquid":       {"category": "internet",      "typical_amount_range": (1500, 8000),  "cadence": "monthly"},
    "Zuku":         {"category": "internet",      "typical_amount_range": (2000, 6000),  "cadence": "monthly"},
    # Insurance
    "AAR":          {"category": "insurance",     "typical_amount_range": (2000, 20000), "cadence": "monthly"},
    "Jubilee":      {"category": "insurance",     "typical_amount_range": (3000, 30000), "cadence": "monthly"},
    "UAP":          {"category": "insurance",     "typical_amount_range": (2000, 25000), "cadence": "monthly"},
    "ICEA":         {"category": "insurance",     "typical_amount_range": (1000, 15000), "cadence": "monthly"},
}

def identify_merchant(description: str) -> Optional[dict]:
    """Find known merchant from transaction description."""
    desc_upper = description.upper()
    for merchant, info in KNOWN_SUBSCRIPTIONS.items():
        if merchant.upper() in desc_upper:
            return {"merchant": merchant, **info}
    return None


# ── TRANSACTION PARSER ────────────────────────────────────────

def parse_mpesa_statement(text: str) -> list[dict]:
    """Parse M-Pesa statement text into transactions."""
    transactions = []
    pattern = re.compile(
        r'(\w{10,12})\s+'              # Transaction ID
        r'(\d{2}/\d{2}/\d{4})\s+'      # Date DD/MM/YYYY
        r'(\d{2}:\d{2}:\d{2})\s+'      # Time
        r'([A-Z].{5,50}?)\s+'          # Description
        r'([\d,]+\.?\d*)\s+'           # Amount
        r'([\d,]+\.?\d*)',              # Balance
    )
    for m in pattern.finditer(text):
        try:
            amount = float(m.group(5).replace(",", ""))
            date   = datetime.strptime(m.group(2), "%d/%m/%Y")
            transactions.append({
                "txn_id":      m.group(1),
                "date":        date.isoformat(),
                "description": m.group(4).strip(),
                "amount":      amount,
                "balance":     float(m.group(6).replace(",", "")),
            })
        except Exception:
            continue
    return transactions


def detect_recurring(transactions: list[dict], min_occurrences: int = 2) -> list[dict]:
    """
    Find recurring transactions by merchant and similar amounts.
    Groups by normalized description + amount band.
    """
    merchant_groups = defaultdict(list)
    for txn in transactions:
        merchant = identify_merchant(txn["description"])
        if not merchant:
            continue
        key = merchant["merchant"]
        merchant_groups[key].append(txn)

    subscriptions = []
    for merchant, txns in merchant_groups.items():
        if len(txns) < min_occurrences:
            continue

        amounts    = [t["amount"] for t in txns]
        avg_amount = sum(amounts) / len(amounts)
        # Check amounts are similar (within 20%)
        is_consistent = all(abs(a - avg_amount) / avg_amount < 0.20 for a in amounts)
        if not is_consistent:
            continue

        # Determine cadence from date gaps
        dates = sorted(datetime.fromisoformat(t["date"]) for t in txns)
        gaps  = [(dates[i+1] - dates[i]).days for i in range(len(dates)-1)]
        avg_gap = sum(gaps) / len(gaps) if gaps else 30

        cadence = (
            "weekly"    if avg_gap <= 9 else
            "biweekly"  if avg_gap <= 18 else
            "monthly"   if avg_gap <= 40 else
            "quarterly" if avg_gap <= 100 else
            "annual"
        )

        last_date = dates[-1]
        next_renewal = last_date + timedelta(days=avg_gap)

        info = KNOWN_SUBSCRIPTIONS.get(merchant, {})
        subscriptions.append({
            "merchant":       merchant,
            "category":       info.get("category", "other"),
            "amount":         round(avg_amount, 2),
            "currency":       "KES",
            "cadence":        cadence,
            "occurrences":    len(txns),
            "last_charged":   last_date.isoformat(),
            "next_renewal":   next_renewal.isoformat(),
            "annual_cost":    round(avg_amount * (365 / avg_gap), 2),
            "status":         "active",
            "confidence":     0.85 if len(txns) >= 3 else 0.70,
        })

    return subscriptions


# ── ENDPOINTS ─────────────────────────────────────────────────

class AnalyzeRequest(BaseModel):
    transactions: list[dict]   # Pre-parsed transactions
    user_hash:    str


class StatementText(BaseModel):
    text:      str     # Raw statement text
    user_hash: str
    source:    str = "mpesa"  # mpesa | bank | manual


@app.get("/health")
async def health():
    return {"status": "ok", "merchants_known": len(KNOWN_SUBSCRIPTIONS)}


@app.post("/subscriptions/detect")
async def detect_from_transactions(req: AnalyzeRequest):
    """Detect subscriptions from a list of transactions."""
    detected = detect_recurring(req.transactions)
    return {
        "user_hash":     req.user_hash,
        "detected":      len(detected),
        "subscriptions": detected,
        "monthly_burn": round(sum(
            s["amount"]        if s["cadence"] == "monthly"   else
            s["amount"] * 4    if s["cadence"] == "weekly"    else
            s["amount"] * 2    if s["cadence"] == "biweekly"  else
            s["amount"] / 3    if s["cadence"] == "quarterly" else
            s["amount"] / 12   # annual
            for s in detected
        ), 2),
        "annual_burn": round(sum(s["annual_cost"] for s in detected), 2),
    }


@app.post("/subscriptions/parse_statement")
async def parse_statement(req: StatementText):
    """Parse raw M-Pesa/bank statement text and detect subscriptions."""
    if req.source == "mpesa":
        transactions = parse_mpesa_statement(req.text)
    else:
        transactions = []  # Bank CSV parser plugs in here (Phase F)

    detected = detect_recurring(transactions)
    return {
        "user_hash":      req.user_hash,
        "transactions":   len(transactions),
        "detected":       len(detected),
        "subscriptions":  detected,
        "monthly_burn":   round(sum(
            s["amount"]        if s["cadence"] == "monthly"   else
            s["amount"] * 4    if s["cadence"] == "weekly"    else
            s["amount"] * 2    if s["cadence"] == "biweekly"  else
            s["amount"] / 3    if s["cadence"] == "quarterly" else
            s["amount"] / 12
            for s in detected
        ), 2),
    }


@app.post("/subscriptions/upcoming")
async def upcoming_renewals(user_hash: str, days_ahead: int = 7):
    """
    Get subscriptions renewing within N days.
    Called by notification scheduler to trigger pre-renewal alerts.
    """
    now      = Chronos.utc_now()
    cutoff   = now + timedelta(days=days_ahead)

    # In production: query subscriptions table in PG
    # Here: return structure for the scheduler to act on
    return {
        "user_hash":  user_hash,
        "days_ahead": days_ahead,
        "cutoff":     cutoff.isoformat(),
        "renewals":   [],  # Populated from PG subscriptions table
    }


@app.post("/subscriptions/cancel_intent")
async def cancel_subscription(sub_id: str, user_hash: str):
    """
    Mark subscription as cancellation-intended.
    Returns cancellation path if known.
    """
    info = {}  # Fetch from PG by sub_id
    return {
        "sub_id":            sub_id,
        "status":            "cancellation_pending",
        "cancellation_path": info.get("cancellation_path", "Visit provider website"),
        "savings_monthly":   info.get("amount", 0),
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8313, log_level="info")
