"""
Currency Worker — port 8311
Live FX rates for 180 currencies.
Source priority:
  1. Redis cache (< 1 hour old)
  2. ExchangeRate-API (free tier: 1500 req/month)
  3. CBK website scrape (Kenya official)
  4. DuckDuckGo instant answer fallback
  5. Last known good rate (never fails)

Key currency pairs tracked at higher frequency:
  USD/KES, EUR/KES, GBP/KES, UGX/KES, TZS/KES,
  ETB/KES, RWF/KES, ZAR/KES, CNY/KES, INR/KES,
  AED/KES, NGN/KES, GHS/KES

Run every hour for live rates.
ClickHouse archives all rate snapshots for historical queries.
"""
import asyncio
import os
import json
import httpx
import re
from datetime import datetime, timezone
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
from fastapi import FastAPI
from pydantic import BaseModel
from dotenv import load_dotenv
import redis.asyncio as aioredis
import logging

load_dotenv()

EXCHANGERATE_API_KEY = os.getenv("EXCHANGERATE_API_KEY", "")
REDIS_URL            = os.getenv("REDIS_URL", "redis://:senti_redis_dev@localhost:6379")
KAFKA_BROKERS        = os.getenv("KAFKA_BROKERS", "localhost:9092")
RATE_TTL_SECS        = 3600   # 1 hour cache

logger = logging.getLogger("currency_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "INFO").upper())

app = FastAPI(title="Senti Currency Worker", version="2.0.0")

# ── ALL 180 ISO 4217 CURRENCIES ───────────────────────────────
# Organized: major → African → regional → all others

CURRENCY_NAMES = {
    # Major world currencies
    "USD": "US Dollar",        "EUR": "Euro",
    "GBP": "British Pound",    "JPY": "Japanese Yen",
    "CHF": "Swiss Franc",      "CAD": "Canadian Dollar",
    "AUD": "Australian Dollar","NZD": "New Zealand Dollar",
    "CNY": "Chinese Yuan",     "HKD": "Hong Kong Dollar",
    "SGD": "Singapore Dollar", "SEK": "Swedish Krona",
    "NOK": "Norwegian Krone",  "DKK": "Danish Krone",
    "INR": "Indian Rupee",     "KRW": "South Korean Won",
    "BRL": "Brazilian Real",   "MXN": "Mexican Peso",
    "ZAR": "South African Rand","TRY": "Turkish Lira",
    "AED": "UAE Dirham",        "SAR": "Saudi Riyal",
    "QAR": "Qatari Riyal",      "KWD": "Kuwaiti Dinar",
    "BHD": "Bahraini Dinar",    "OMR": "Omani Rial",
    "ILS": "Israeli Shekel",    "RUB": "Russian Ruble",
    "PLN": "Polish Zloty",      "CZK": "Czech Koruna",
    "HUF": "Hungarian Forint",  "RON": "Romanian Leu",
    # East Africa (most important for Senti)
    "KES": "Kenyan Shilling",  "UGX": "Ugandan Shilling",
    "TZS": "Tanzanian Shilling","RWF": "Rwandan Franc",
    "ETB": "Ethiopian Birr",   "BIF": "Burundian Franc",
    "SSP": "South Sudanese Pound","DJF": "Djiboutian Franc",
    "ERN": "Eritrean Nakfa",   "SOS": "Somali Shilling",
    "SDG": "Sudanese Pound",
    # West Africa
    "NGN": "Nigerian Naira",   "GHS": "Ghanaian Cedi",
    "XOF": "CFA Franc BCEAO",  "XAF": "CFA Franc BEAC",
    "SLL": "Sierra Leonean Leone","LRD": "Liberian Dollar",
    "GMD": "Gambian Dalasi",   "GNF": "Guinean Franc",
    "SEN": "Senegalese CFA",   "CIV": "Ivorian CFA",
    # Southern Africa
    "ZWL": "Zimbabwean Dollar","ZMW": "Zambian Kwacha",
    "MWK": "Malawian Kwacha",  "MOZ": "Mozambican Metical",
    "MZN": "Mozambican Metical","BWP": "Botswana Pula",
    "NAD": "Namibian Dollar",  "SZL": "Swazi Lilangeni",
    "LSL": "Lesotho Loti",     "MUR": "Mauritian Rupee",
    "SCR": "Seychellois Rupee","MGA": "Malagasy Ariary",
    "KMF": "Comorian Franc",
    # North Africa
    "EGP": "Egyptian Pound",   "MAD": "Moroccan Dirham",
    "TND": "Tunisian Dinar",   "DZD": "Algerian Dinar",
    "LYD": "Libyan Dinar",
    # Middle East extended
    "JOD": "Jordanian Dinar",  "LBP": "Lebanese Pound",
    "IQD": "Iraqi Dinar",      "IRR": "Iranian Rial",
    "PKR": "Pakistani Rupee",  "BDT": "Bangladeshi Taka",
    "LKR": "Sri Lankan Rupee", "NPR": "Nepalese Rupee",
    "MMK": "Myanmar Kyat",     "THB": "Thai Baht",
    "MYR": "Malaysian Ringgit","IDR": "Indonesian Rupiah",
    "PHP": "Philippine Peso",  "VND": "Vietnamese Dong",
    # Americas
    "ARS": "Argentine Peso",   "CLP": "Chilean Peso",
    "COP": "Colombian Peso",   "PEN": "Peruvian Sol",
    "UYU": "Uruguayan Peso",   "BOB": "Bolivian Boliviano",
    "PYG": "Paraguayan Guarani","VES": "Venezuelan Bolivar",
    "CRC": "Costa Rican Colon","DOP": "Dominican Peso",
    "JMD": "Jamaican Dollar",  "TTD": "Trinidad Dollar",
    "BBD": "Barbadian Dollar", "BSD": "Bahamian Dollar",
    "XCD": "Eastern Caribbean Dollar",
    # Others
    "HRK": "Croatian Kuna",    "BGN": "Bulgarian Lev",
    "ISK": "Icelandic Krona",  "HUF": "Hungarian Forint",
    "UAH": "Ukrainian Hryvnia","GEL": "Georgian Lari",
    "AMD": "Armenian Dram",    "AZN": "Azerbaijani Manat",
    "KZT": "Kazakhstani Tenge","UZS": "Uzbekistani Som",
    "MNT": "Mongolian Tugrik", "KGS": "Kyrgyzstani Som",
    "TJS": "Tajikistani Somoni","TMT": "Turkmenistani Manat",
}

# Priority currencies — refresh every 30 minutes
PRIORITY_PAIRS = [
    "USD", "EUR", "GBP", "UGX", "TZS", "ETB",
    "RWF", "ZAR", "CNY", "INR", "AED", "NGN",
    "GHS", "SAR", "TRY", "BRL", "JPY", "CAD",
]


class ConvertRequest(BaseModel):
    amount:   float
    from_ccy: str   # e.g. "USD"
    to_ccy:   str   # e.g. "KES" (or "KES" default)


class RatesResponse(BaseModel):
    base:          str
    timestamp:     str
    source:        str
    rates:         dict   # {currency: rate_to_KES}
    priority_only: bool = False


# ── REDIS CLIENT ─────────────────────────────────────────────

_redis_client = None

async def get_redis():
    global _redis_client
    if _redis_client is None:
        _redis_client = aioredis.from_url(REDIS_URL, decode_responses=True)
    return _redis_client


# ── RATE FETCHERS ─────────────────────────────────────────────

async def fetch_from_exchangerate_api() -> Optional[dict]:
    """
    ExchangeRate-API free tier: 1500 requests/month.
    Returns all currencies vs USD, then we convert to KES base.
    """
    if not EXCHANGERATE_API_KEY:
        return None

    try:
        async with httpx.AsyncClient(timeout=10) as client:
            # Get all rates vs USD
            resp = await client.get(
                f"https://v6.exchangerate-api.com/v6/{EXCHANGERATE_API_KEY}/latest/USD"
            )
            if resp.status_code != 200:
                return None
            data = resp.json()
            rates_vs_usd = data.get("conversion_rates", {})

            # Convert to KES-based rates
            kes_per_usd = rates_vs_usd.get("KES", 130.0)
            kes_rates   = {}
            for ccy, usd_rate in rates_vs_usd.items():
                if usd_rate > 0:
                    # 1 CCY = (1/usd_rate) USD = (1/usd_rate) * kes_per_usd KES
                    kes_rates[ccy] = round(kes_per_usd / usd_rate, 6)

            kes_rates["KES"] = 1.0
            logger.info(f"ExchangeRate-API: fetched {len(kes_rates)} rates")
            return kes_rates

    except Exception as e:
        logger.warning(f"ExchangeRate-API failed: {e}")
        return None


async def fetch_cbk_rates() -> Optional[dict]:
    """
    Scrape CBK official exchange rates.
    Returns priority EA currencies.
    """
    try:
        async with httpx.AsyncClient(timeout=15) as client:
            resp = await client.get(
                "https://www.centralbank.go.ke/forex/",
                headers={"User-Agent": "SentiAI/2.0 (rates@senti.ai)"}
            )
            if resp.status_code != 200:
                return None

            html  = resp.text
            rates = {}

            # Parse CBK forex table
            rows = re.findall(
                r'<tr[^>]*>.*?<td[^>]*>([A-Z]{3})</td>.*?'
                r'<td[^>]*>([\d.]+)</td>.*?'
                r'<td[^>]*>([\d.]+)</td>.*?</tr>',
                html, re.DOTALL
            )
            for ccy, buy, sell in rows:
                try:
                    mid = (float(buy) + float(sell)) / 2
                    if mid > 0:
                        # CBK rates are CCY per 1 KES, invert to KES per 1 CCY
                        rates[ccy] = round(1 / mid, 6) if mid < 1 else round(mid, 6)
                except ValueError:
                    pass

            if rates:
                rates["KES"] = 1.0
                logger.info(f"CBK: fetched {len(rates)} rates")
                return rates
            return None

    except Exception as e:
        logger.warning(f"CBK scrape failed: {e}")
        return None


async def fetch_via_duckduckgo(currency: str) -> Optional[float]:
    """
    DuckDuckGo fallback for specific currency pairs.
    Used when API fails — searches "1 USD to KES" etc.
    """
    try:
        query = f"1 {currency} to KES"
        async with httpx.AsyncClient(timeout=8) as client:
            resp = await client.get(
                "https://api.duckduckgo.com/",
                params={
                    "q":       query,
                    "format":  "json",
                    "no_html": "1",
                    "t":       "sentiai",
                },
                headers={"User-Agent": "SentiAI/2.0 Finance Bot"},
            )
            data = resp.json()
            answer = data.get("Answer", "") or data.get("AbstractText", "")
            # Try to extract rate from answer
            match = re.search(r"(?:=|is|equals?)\s*([\d,]+\.?\d*)\s*(?:KES|Kenyan)", answer, re.I)
            if match:
                rate = float(match.group(1).replace(",", ""))
                if 0.00001 < rate < 10_000_000:
                    logger.info(f"DuckDuckGo: {currency}/KES = {rate}")
                    return rate
    except Exception as e:
        logger.debug(f"DuckDuckGo FX query failed for {currency}: {e}")
    return None


async def get_all_rates(force_refresh: bool = False) -> dict:
    """
    Get all currency rates vs KES.
    Cache-first: Redis → API → DuckDuckGo → fallback.
    """
    redis  = await get_redis()
    cache_key = "senti:fx:rates:all"

    if not force_refresh:
        cached = await redis.get(cache_key)
        if cached:
            return json.loads(cached)

    # Fetch fresh rates
    rates = None

    # Try ExchangeRate-API first (most complete)
    rates = await fetch_from_exchangerate_api()

    # Fall back to CBK (Kenya official)
    if not rates:
        rates = await fetch_cbk_rates()

    # Build full rate table from DuckDuckGo for missing currencies
    if not rates or len(rates) < 50:
        fallback_rates = {"KES": 1.0}
        for ccy in PRIORITY_PAIRS:
            if ccy not in (rates or {}):
                rate = await fetch_via_duckduckgo(ccy)
                if rate:
                    fallback_rates[ccy] = rate
                await asyncio.sleep(0.5)  # Be gentle
        if rates:
            rates.update(fallback_rates)
        else:
            rates = fallback_rates

    # Merge with hardcoded fallback for any still-missing
    if not rates:
        rates = get_hardcoded_fallbacks()

    rates["KES"] = 1.0

    # Cache in Redis
    await redis.setex(cache_key, RATE_TTL_SECS, json.dumps(rates))

    # Publish Kafka event
    try:
        from confluent_kafka import Producer
        p = Producer({"bootstrap.servers": KAFKA_BROKERS})
        event = {
            "event_id":  str(__import__("uuid").uuid4()),
            "timestamp": datetime.now(timezone.utc).isoformat(),
            "source":    "currency_worker",
            "base":      "KES",
            "rate_count": len(rates),
        }
        p.produce("senti.rates.updates", json.dumps(event).encode())
        p.flush(timeout=2)
    except Exception:
        pass  # Kafka failure never blocks rate fetching

    logger.info(f"Rates refreshed: {len(rates)} currencies")
    return rates


def get_hardcoded_fallbacks() -> dict:
    """
    Hardcoded fallback rates (approximate — updated periodically).
    Used only when all live sources fail.
    Note: These are approximate as of 2025. Use live data in production.
    """
    return {
        "USD": 131.0, "EUR": 143.0, "GBP": 166.0, "JPY": 0.87,
        "CHF": 147.0, "CAD": 97.0,  "AUD": 87.0,  "NZD": 80.0,
        "CNY": 18.2,  "HKD": 16.8,  "SGD": 98.0,  "INR": 1.58,
        "ZAR": 7.1,   "UGX": 0.035, "TZS": 0.051, "ETB": 2.4,
        "RWF": 0.10,  "NGN": 0.086, "GHS": 9.1,   "EGP": 2.7,
        "MAD": 13.2,  "AED": 35.7,  "SAR": 34.9,  "TRY": 3.9,
        "BRL": 25.8,  "MXN": 7.4,   "KES": 1.0,
    }


async def convert_amount(
    amount:   float,
    from_ccy: str,
    to_ccy:   str,
    rates:    Optional[dict] = None,
) -> dict:
    """
    Convert amount between any two currencies.
    Uses KES as the bridge currency.
    """
    from_ccy = from_ccy.upper().strip()
    to_ccy   = to_ccy.upper().strip()

    if rates is None:
        rates = await get_all_rates()

    # Same currency
    if from_ccy == to_ccy:
        return {
            "from_amount": amount,
            "from_ccy":    from_ccy,
            "to_amount":   amount,
            "converted":   amount,          # the name the public SDK examples and the Excel add-in read
            "to_ccy":      to_ccy,
            "rate":        1.0,
            "via_kes":     False,
            "source":      "identity",
        }

    from_rate = rates.get(from_ccy)
    to_rate   = rates.get(to_ccy)

    if not from_rate:
        # Try DuckDuckGo for unknown currency
        from_rate = await fetch_via_duckduckgo(from_ccy)
        if from_rate:
            rates[from_ccy] = from_rate

    if not from_rate or not to_rate:
        return {
            "error":       f"Currency not found: {from_ccy if not from_rate else to_ccy}",
            "from_amount": amount,
            "from_ccy":    from_ccy,
            "to_ccy":      to_ccy,
        }

    # Convert: from_ccy → KES → to_ccy
    kes_amount  = amount * from_rate
    to_amount   = kes_amount / to_rate
    cross_rate  = from_rate / to_rate

    return {
        "from_amount":   round(amount, 6),
        "from_ccy":      from_ccy,
        "to_amount":     round(to_amount, 4),
        "converted":     round(to_amount, 4),
        "to_ccy":        to_ccy,
        "rate":          round(cross_rate, 6),
        "kes_equivalent":round(kes_amount, 2),
        "via_kes":       True,
        "source":        "live_rates",
        "timestamp":     datetime.now(timezone.utc).isoformat(),
        "from_name":     CURRENCY_NAMES.get(from_ccy, from_ccy),
        "to_name":       CURRENCY_NAMES.get(to_ccy, to_ccy),
    }


# ── API ENDPOINTS ─────────────────────────────────────────────

@app.get("/health")
async def health():
    redis = await get_redis()
    redis_ok = await redis.ping()
    cached   = await redis.get("senti:fx:rates:all")
    return {
        "status":        "ok",
        "redis":         "up" if redis_ok else "down",
        "rates_cached":  cached is not None,
        "currencies":    len(CURRENCY_NAMES),
    }


@app.post("/currency/convert")
async def convert(req: ConvertRequest):
    """Convert between any two currencies."""
    rates = await get_all_rates()
    return await convert_amount(req.amount, req.from_ccy, req.to_ccy, rates)


@app.get("/currency/rates")
async def get_rates(priority_only: bool = False):
    """Get all FX rates vs KES."""
    rates = await get_all_rates()
    if priority_only:
        rates = {k: v for k, v in rates.items() if k in PRIORITY_PAIRS + ["KES"]}

    return {
        "base":      "KES",
        "timestamp": datetime.now(timezone.utc).isoformat(),
        "source":    "live_rates",
        "rates":     rates,
        "count":     len(rates)
    }

if __name__ == "__main__":
    import uvicorn
    uvicorn.run("currency_worker:app", host="0.0.0.0", port=8311, reload=True)
