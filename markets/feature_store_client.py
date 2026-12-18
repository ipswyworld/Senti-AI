# markets/feature_store_client.py
#
# Phase 5: real client for core/api/src/data_platform.rs's new
# GET /internal/features/:feature_name/:entity_key endpoint - the serving
# half of the feature store (compute_volatility_feature computes real 30d
# annualized volatility from market_ohlcv, this reads it back). Follows
# the exact same cross-service HTTP pattern already proven in
# models/senti_ml/business/gl/engine.py (CONTROL_PLANE_URL env var +
# httpx, calling a real /internal/* route on the Rust core), rather than
# inventing a second way for Python workers to reach core-api.
#
# Before this file, `feature_definitions`/`feature_values` had zero
# Python consumers - the Markets engine (this directory) computed
# everything from its own local logic with no path to a shared feature
# store. This is that path, wired into one real caller
# (regime_predictor.py) rather than left as an unused client nobody
# calls.

import os
import logging

import httpx

logger = logging.getLogger(__name__)

CONTROL_PLANE_URL = os.getenv("CONTROL_PLANE_URL", "http://localhost:8000")
# A-60: /internal/features/* needs a service account holding the `features:read` scope.
FEATURE_STORE_SERVICE_ACCOUNT_KEY = os.getenv("FEATURE_STORE_SERVICE_ACCOUNT_KEY", "")


def _auth_headers() -> dict:
    return {"X-Service-Account-Key": FEATURE_STORE_SERVICE_ACCOUNT_KEY} if FEATURE_STORE_SERVICE_ACCOUNT_KEY else {}


async def get_feature_value(feature_name: str, entity_key: str) -> float | None:
    """Real fetch from the feature store. Returns None (not 0.0 - an
    honest "no signal", not a fabricated default) if the feature hasn't
    been computed for this entity yet, or if the request fails."""
    try:
        async with httpx.AsyncClient() as client:
            resp = await client.get(
                f"{CONTROL_PLANE_URL}/internal/features/{feature_name}/{entity_key}",
                headers=_auth_headers(),
                timeout=5.0,
            )
            if resp.status_code != 200:
                logger.warning(f"Feature store lookup failed for {feature_name}/{entity_key}: {resp.status_code}")
                return None
            data = resp.json()
            return data.get("value")
    except httpx.HTTPError as e:
        logger.warning(f"Feature store unreachable for {feature_name}/{entity_key}: {e}")
        return None


async def get_volatility_30d(symbol: str) -> float | None:
    """Real 30d annualized realized volatility for `symbol`, computed by
    core-api's compute_volatility_feature from market_ohlcv - or None if
    not yet computed for this symbol (caller should fall back to its own
    local computation, not assume a market-neutral default)."""
    return await get_feature_value("volatility_30d_annualized", symbol)
