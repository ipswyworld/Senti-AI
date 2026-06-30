# senti_ml/markets/sources/fred_source.py
# Federal Reserve Economic Data — free macro data for all major economies

import asyncio, logging
from datetime import datetime, timezone
from typing import Optional
import httpx
import os
from .base import MarketDataSource, MacroPoint

logger = logging.getLogger("markets.fred")

FRED_BASE_URL = "https://api.stlouisfed.org/fred"

# Key FRED series for Senti Markets
CORE_FRED_SERIES = {
    # US Rates
    "FEDFUNDS":   {"name":"Federal Funds Rate",             "category":"rates",      "country":"US"},
    "DGS10":      {"name":"US 10-Year Treasury Rate",        "category":"rates",      "country":"US"},
    "DGS2":       {"name":"US 2-Year Treasury Rate",         "category":"rates",      "country":"US"},
    "T10Y2Y":     {"name":"10-2 Year Yield Spread",          "category":"rates",      "country":"US"},
    # US Inflation
    "CPIAUCSL":   {"name":"CPI All Urban (YoY)",             "category":"inflation",  "country":"US"},
    "PCEPI":      {"name":"PCE Price Index",                 "category":"inflation",  "country":"US"},
    "CPILFESL":   {"name":"Core CPI (ex Food & Energy)",     "category":"inflation",  "country":"US"},
    # US Growth
    "GDP":        {"name":"US Real GDP",                     "category":"growth",     "country":"US"},
    "GDPC1":      {"name":"US Real GDP (Chained 2017$)",     "category":"growth",     "country":"US"},
    "INDPRO":     {"name":"US Industrial Production Index",  "category":"growth",     "country":"US"},
    # US Employment
    "UNRATE":     {"name":"US Unemployment Rate",            "category":"employment", "country":"US"},
    "PAYEMS":     {"name":"Nonfarm Payrolls",                "category":"employment", "country":"US"},
    "ICSA":       {"name":"Initial Jobless Claims",          "category":"employment", "country":"US"},
    # US Housing
    "HOUST":      {"name":"US Housing Starts",               "category":"housing",    "country":"US"},
    # US Manufacturing
    "ISM_MAN_PMI":{"name":"ISM Manufacturing PMI",           "category":"sentiment",  "country":"US"},
    # Money Supply
    "M2SL":       {"name":"US M2 Money Supply",              "category":"money_supply","country":"US"},
    "WALCL":      {"name":"Fed Balance Sheet (Total Assets)", "category":"money_supply","country":"US"},
    # Credit
    "BAMLH0A0HYM2":{"name":"US High Yield Spread",          "category":"credit",     "country":"US"},
    "BAA10Y":     {"name":"Moody's BAA Spread",              "category":"credit",     "country":"US"},
    # Global
    "DCOILWTICO": {"name":"WTI Crude Oil Price",             "category":"commodity",  "country":"GLOBAL"},
    "GOLDAMGBD228NLBM":{"name":"Gold Fix Price",             "category":"commodity",  "country":"GLOBAL"},
    "DEXUSEU":    {"name":"USD/EUR Exchange Rate",           "category":"forex",      "country":"GLOBAL"},
    "DEXJPUS":    {"name":"JPY/USD Exchange Rate",           "category":"forex",      "country":"GLOBAL"},
    "DEXCHUS":    {"name":"CNY/USD Exchange Rate",           "category":"forex",      "country":"GLOBAL"},
    # Volatility & Risk
    "VIXCLS":     {"name":"VIX Volatility Index",            "category":"volatility", "country":"US"},
    # Kenya
    "RBKENNA188A": {"name":"Kenya Lending Rate",             "category":"rates",      "country":"KE"},
}


class FREDSource(MarketDataSource):
    """
    FRED (Federal Reserve Economic Data) adapter.
    Free, authoritative macro data. ~800,000 series.
    No API key required for basic access (key recommended for higher limits).
    """

    @property
    def name(self) -> str:        return "fred"
    @property
    def source_type(self) -> str: return "macro"

    def __init__(self):
        super().__init__()
        self.api_key = os.getenv("FRED_API_KEY", "")
        self.client  = httpx.AsyncClient(timeout=30, base_url=FRED_BASE_URL)

    async def test_connection(self) -> bool:
        try:
            resp = await self.client.get(
                "/series/observations",
                params={"series_id":"FEDFUNDS","limit":1,"api_key":self.api_key,"file_type":"json"},
            )
            return resp.status_code == 200
        except Exception:
            return False

    async def fetch_macro(
        self,
        series_ids: list[str] = None,
        start_date: str = "2020-01-01",
    ) -> list[MacroPoint]:
        if series_ids is None:
            series_ids = list(CORE_FRED_SERIES.keys())

        results = []
        for series_id in series_ids:
            try:
                params = {
                    "series_id":         series_id,
                    "file_type":         "json",
                    "sort_order":        "desc",
                    "limit":             120,
                    "observation_start": start_date,
                }
                if self.api_key:
                    params["api_key"] = self.api_key

                resp = await self.client.get("/series/observations", params=params)
                if resp.status_code != 200:
                    continue

                data = resp.json()
                meta = CORE_FRED_SERIES.get(series_id, {})

                for obs in data.get("observations", []):
                    if obs.get("value") == ".":
                        continue
                    try:
                        results.append(MacroPoint(
                            series_id = series_id,
                            name      = meta.get("name", series_id),
                            ts        = datetime.strptime(obs["date"], "%Y-%m-%d").replace(tzinfo=timezone.utc),
                            value     = float(obs["value"]),
                            country   = meta.get("country", "US"),
                            category  = meta.get("category", "macro"),
                            source    = "fred",
                        ))
                    except (ValueError, KeyError):
                        continue

                await asyncio.sleep(0.1)  # Rate limit respect

            except Exception as e:
                logger.error(f"FRED series {series_id} failed: {e}")

        return results

    async def get_latest_macro(self, series_id: str) -> Optional[MacroPoint]:
        """Get most recent reading for a single series."""
        results = await self.fetch_macro([series_id])
        return results[0] if results else None
