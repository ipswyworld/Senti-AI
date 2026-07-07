# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# senti_ml/markets/sources/yfinance_source.py

import asyncio, logging
from datetime import datetime, timezone
from typing import Optional
import yfinance as yf
import pandas as pd
from .base import MarketDataSource, OHLCV, FundamentalData

logger = logging.getLogger("markets.yfinance")

TIMEFRAME_MAP = {
    "1m":"1m","5m":"5m","15m":"15m","30m":"30m",
    "1h":"1h","4h":"4h","1d":"1d","1w":"1wk","1mo":"1mo",
}


class YFinanceSource(MarketDataSource):
    """
    Yahoo Finance adapter — primary source for global price data.
    Covers: equities, ETFs, indices, forex, crypto, commodities, bonds.
    60+ exchanges, 20,000+ symbols.
    """

    @property
    def name(self) -> str:       return "yfinance"
    @property
    def source_type(self) -> str: return "price"

    async def test_connection(self) -> bool:
        try:
            ticker = await asyncio.get_event_loop().run_in_executor(
                None, lambda: yf.Ticker("AAPL")
            )
            return ticker.fast_info.last_price is not None
        except Exception:
            return False

    async def fetch_ohlcv(
        self,
        symbol:    str,
        timeframe: str,
        start:     datetime,
        end:       datetime,
    ) -> list[OHLCV]:
        yf_interval = TIMEFRAME_MAP.get(timeframe, "1d")
        try:
            df = await asyncio.get_event_loop().run_in_executor(
                None,
                lambda: yf.download(
                    symbol, start=start, end=end,
                    interval=yf_interval, progress=False,
                    auto_adjust=True,
                )
            )
            if df.empty:
                return []

            result = []
            for ts, row in df.iterrows():
                # Handle MultiIndex columns from yfinance
                def get_col(col):
                    if isinstance(df.columns, pd.MultiIndex):
                        try: return float(row[(col, symbol)])
                        except: return float(row[col]) if col in row else 0.0
                    return float(row[col]) if col in row else 0.0

                result.append(OHLCV(
                    symbol    = symbol,
                    ts        = ts.to_pydatetime().replace(tzinfo=timezone.utc),
                    open      = get_col("Open"),
                    high      = get_col("High"),
                    low       = get_col("Low"),
                    close     = get_col("Close"),
                    volume    = get_col("Volume"),
                    adj_close = get_col("Close"),
                    source    = "yfinance",
                ))
            return result
        except Exception as e:
            logger.error(f"yfinance OHLCV failed [{symbol}]: {e}")
            return []

    async def fetch_latest_price(self, symbol: str) -> Optional[float]:
        try:
            info = await asyncio.get_event_loop().run_in_executor(
                None, lambda: yf.Ticker(symbol).fast_info
            )
            return float(info.last_price) if info.last_price else None
        except Exception as e:
            logger.error(f"yfinance latest price failed [{symbol}]: {e}")
            return None

    async def fetch_multi_latest(self, symbols: list[str]) -> dict[str, float]:
        """Fetch latest prices for multiple symbols efficiently."""
        try:
            tickers = " ".join(symbols)
            data = await asyncio.get_event_loop().run_in_executor(
                None,
                lambda: yf.download(tickers, period="1d", interval="1m",
                                     progress=False, auto_adjust=True)
            )
            if data.empty:
                return {}

            result = {}
            if isinstance(data.columns, pd.MultiIndex):
                for sym in symbols:
                    try:
                        result[sym] = float(data["Close"][sym].iloc[-1])
                    except Exception:
                        pass
            else:
                result[symbols[0]] = float(data["Close"].iloc[-1])
            return result
        except Exception as e:
            logger.error(f"yfinance multi-latest failed: {e}")
            return {}

    async def fetch_fundamentals(self, symbol: str) -> Optional[FundamentalData]:
        try:
            ticker = await asyncio.get_event_loop().run_in_executor(
                None, lambda: yf.Ticker(symbol)
            )
            info = ticker.info or {}
            fs = ticker.financials

            revenue    = None
            net_income = None
            if fs is not None and not fs.empty:
                try:
                    revenue    = float(fs.loc["Total Revenue"].iloc[0])  if "Total Revenue" in fs.index else None
                    net_income = float(fs.loc["Net Income"].iloc[0])    if "Net Income" in fs.index    else None
                except Exception:
                    pass

            return FundamentalData(
                symbol       = symbol,
                period       = "annual",
                period_date  = datetime.now(timezone.utc),
                revenue      = revenue,
                net_income   = net_income,
                eps          = info.get("trailingEps"),
                pe_ratio     = info.get("trailingPE"),
                pb_ratio     = info.get("priceToBook"),
                gross_margin = info.get("grossMargins"),
                net_margin   = info.get("profitMargins"),
                roe          = info.get("returnOnEquity"),
                total_debt   = info.get("totalDebt"),
                cash         = info.get("totalCash"),
                source       = "yfinance",
            )
        except Exception as e:
            logger.error(f"yfinance fundamentals failed [{symbol}]: {e}")
            return None

    async def fetch_corporate_actions(self, symbol: str) -> dict:
        try:
            ticker = await asyncio.get_event_loop().run_in_executor(
                None, lambda: yf.Ticker(symbol)
            )
            dividends = ticker.dividends
            splits    = ticker.splits
            return {
                "dividends": dividends.to_dict() if dividends is not None and not dividends.empty else {},
                "splits":    splits.to_dict()    if splits    is not None and not splits.empty    else {},
            }
        except Exception as e:
            logger.error(f"Corporate actions failed [{symbol}]: {e}")
            return {"dividends": {}, "splits": {}}
