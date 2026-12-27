# senti_ml/currency/main.py
# Port: 8311 — Currency Worker (FX conversion, KES base)
#
# AUDIT REMEDIATION (Part K1): docker-compose pointed currency_worker at
# `senti_ml.currency.main:app`, but this directory did not exist — the service
# crash-looped and every gateway FX call (proxy.rs CURRENCY_URL: /convert,
# /rates, /currencies) 502'd. A fuller implementation exists at
# brain/shujaa/ml_workers/currency_worker.py, but it lives in a different
# container build context (that Dockerfile copies brain/, this one copies
# models/senti_ml/), so it cannot be imported here. This is a self-contained,
# never-fail FX worker exposing exactly the three endpoints the gateway proxies.
#
# Design: try a live source when an API key + network are available; otherwise
# fall back to an embedded last-known-good rate table so the service ALWAYS
# answers (a conversion is better slightly-stale than a 502). Every response
# is explicit about which source produced it.

import logging
import os
from typing import Dict, Optional

from fastapi import FastAPI, HTTPException, Query
from pydantic import BaseModel

logger = logging.getLogger("currency_worker")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti Currency Worker", version="1.0.0")

EXCHANGERATE_API_KEY = os.getenv("EXCHANGERATE_API_KEY", "")

# Embedded last-known-good rates: units of currency per 1 KES is inconvenient,
# so we store KES per 1 unit of the currency (i.e. how many KES one FCU buys).
# Seed values are approximate mid-2026 levels; the live fetch overwrites them.
# The point of the seed is that the service never 502s, not spot accuracy.
_FALLBACK_KES_PER_UNIT: Dict[str, float] = {
    "KES": 1.0, "USD": 129.0, "EUR": 140.0, "GBP": 164.0, "UGX": 0.034,
    "TZS": 0.050, "RWF": 0.096, "ZAR": 7.0, "NGN": 0.086, "JPY": 0.86,
    "CNY": 18.0, "INR": 1.55, "AED": 35.1, "CHF": 145.0, "CAD": 94.0,
}

# Runtime cache, seeded from fallback and refreshed by _refresh_live().
_RATES_KES_PER_UNIT: Dict[str, float] = dict(_FALLBACK_KES_PER_UNIT)
_SOURCE: str = "fallback_seed"


def _refresh_live() -> bool:
    """Best-effort live refresh. Returns True on success. Never raises."""
    global _RATES_KES_PER_UNIT, _SOURCE
    if not EXCHANGERATE_API_KEY:
        return False
    try:
        import httpx  # imported lazily so the service boots without httpx too
        url = f"https://v6.exchangerate-api.com/v6/{EXCHANGERATE_API_KEY}/latest/USD"
        with httpx.Client(timeout=5.0) as client:
            data = client.get(url).json()
        rates_vs_usd = data.get("conversion_rates", {})
        kes_per_usd = rates_vs_usd.get("KES")
        if not kes_per_usd:
            return False
        refreshed = {"KES": 1.0}
        for ccy, usd_rate in rates_vs_usd.items():
            if usd_rate and usd_rate > 0:
                # 1 unit of ccy = (1/usd_rate) USD = kes_per_usd/usd_rate KES
                refreshed[ccy] = kes_per_usd / usd_rate
        _RATES_KES_PER_UNIT = refreshed
        _SOURCE = "exchangerate-api.com"
        return True
    except Exception as exc:  # network/parse/timeouts — stay on fallback
        logger.warning("currency live refresh failed, using fallback: %s", exc)
        return False


@app.on_event("startup")
async def _startup():
    _refresh_live()


class ConvertRequest(BaseModel):
    amount: float
    from_currency: str
    to_currency: str = "KES"


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "service": "Senti Currency Worker",
        "source": _SOURCE,
        "currencies": len(_RATES_KES_PER_UNIT),
    }


@app.post("/convert")
async def convert(req: ConvertRequest):
    src = req.from_currency.upper()
    dst = req.to_currency.upper()
    if src not in _RATES_KES_PER_UNIT:
        raise HTTPException(status_code=422, detail=f"Unsupported currency: {src}")
    if dst not in _RATES_KES_PER_UNIT:
        raise HTTPException(status_code=422, detail=f"Unsupported currency: {dst}")
    kes_value = req.amount * _RATES_KES_PER_UNIT[src]
    converted = kes_value / _RATES_KES_PER_UNIT[dst]
    return {
        "amount": req.amount,
        "from": src,
        "to": dst,
        "converted": round(converted, 4),
        "to_amount": round(converted, 4),   # the name currency_worker.py and the gateway use
        "rate": round(_RATES_KES_PER_UNIT[src] / _RATES_KES_PER_UNIT[dst], 6),
        "source": _SOURCE,
    }


@app.get("/rates")
async def rates(base: str = Query("KES")):
    base = base.upper()
    if base not in _RATES_KES_PER_UNIT:
        raise HTTPException(status_code=422, detail=f"Unsupported base currency: {base}")
    base_kes = _RATES_KES_PER_UNIT[base]
    return {
        "base": base,
        "source": _SOURCE,
        "rates": {c: round(base_kes / kes, 6) for c, kes in _RATES_KES_PER_UNIT.items()},
    }


@app.get("/currencies")
async def currencies():
    return {"currencies": sorted(_RATES_KES_PER_UNIT.keys()), "count": len(_RATES_KES_PER_UNIT)}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("senti_ml.currency.main:app", host="0.0.0.0", port=int(os.getenv("PORT", "8311")))
