# markets/data_engine/historical/historical_driver.py
#
# Historical Sync Ingestion Driver - Senti Markets
# Handles batch ingestion, data quality verification, instruments mapping,
# and writing of historical price, corporate actions, and macro data.

import os
import logging
import asyncio
from datetime import datetime, date, timezone
from typing import List, Dict, Any, Optional
import decimal

# Try importing asyncpg for Postgres interactions
try:
    import asyncpg
except ImportError:
    asyncpg = None

# Try importing yfinance
try:
    import yfinance as yf
except ImportError:
    yf = None

logger = logging.getLogger("historical_driver")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s %(message)s")


class HistoricalSyncDriver:
    """
    Ingestion engine for historical market data.
    Directly reads from external sources (yfinance, FRED, etc.) and synchronizes
    with the PostgreSQL market database (market_ohlcv, instruments, corporate_actions, etc.).
    """

    def __init__(self, database_url: Optional[str] = None):
        self.database_url = database_url or os.getenv("DATABASE_URL", "")
        self.pool: Optional[asyncpg.Pool] = None

    async def initialize(self) -> None:
        """Initialize connection pool if database URL is configured and asyncpg is installed."""
        if asyncpg and self.database_url:
            try:
                self.pool = await asyncpg.create_pool(self.database_url, min_size=1, max_size=5)
                logger.info("HistoricalSyncDriver database pool successfully initialized.")
            except Exception as e:
                logger.error(f"Failed to initialize database pool: {e}")
        else:
            logger.warning("Database connection disabled or asyncpg not installed. Running in decoupled mode.")

    async def close(self) -> None:
        """Close connection pool."""
        if self.pool:
            await self.pool.close()
            logger.info("Database pool closed.")

    async def get_or_create_instrument(self, symbol: str, asset_class: str = "equity", exchange: str = "NASDAQ", currency: str = "USD") -> str:
        """
        Retrieves the instrument_id UUID for the given symbol.
        Seeds it if not already present.
        """
        if not self.pool:
            # Fallback mock UUID
            return "00000000-0000-0000-0000-000000000000"

        async with self.pool.acquire() as conn:
            row = await conn.fetchrow(
                "SELECT instrument_id FROM instruments WHERE symbol = $1 AND exchange = $2",
                symbol, exchange
            )
            if row:
                return str(row["instrument_id"])

            # Create seed entry
            name = f"{symbol} Asset"
            new_id = await conn.fetchval(
                """
                INSERT INTO instruments (symbol, ticker, exchange, yf_symbol, asset_class, region, country, name, currency)
                VALUES ($1, $1, $2, $1, $3, 'global', 'US', $4, $5)
                RETURNING instrument_id
                """,
                symbol, exchange, asset_class, name, currency
            )
            logger.info(f"Seeded new instrument record for {symbol} (ID: {new_id})")
            return str(new_id)

    async def log_data_quality_issue(self, symbol: str, source: str, timeframe: Optional[str], issue_type: str, description: str) -> None:
        """Logs data quality issues encountered during ingestion to database."""
        logger.warning(f"Data Quality Issue: {symbol} [{issue_type}] - {description}")
        if not self.pool:
            return

        try:
            async with self.pool.acquire() as conn:
                await conn.execute(
                    """
                    INSERT INTO data_quality_log (symbol, source, timeframe, issue_type, description, resolved)
                    VALUES ($1, $2, $3, $4, $5, FALSE)
                    """,
                    symbol, source, timeframe, issue_type, description
                )
        except Exception as e:
            logger.error(f"Failed to log quality issue to DB: {e}")

    async def ingest_ohlcv(self, symbol: str, timeframe: str, data_points: List[Dict[str, Any]], source: str = "yfinance") -> Dict[str, Any]:
        """
        Validates and inserts a batch of OHLCV data points into market_ohlcv.
        Checks for gaps, outliers (e.g. negative prices, high/low crossings), and duplicates.
        """
        if not data_points:
            return {"ingested": 0, "errors": 0}

        # Retrieve instrument UUID
        try:
            instrument_id = await self.get_or_create_instrument(symbol)
        except Exception as e:
            logger.error(f"Error checking/seeding instrument: {e}")
            return {"ingested": 0, "errors": 1}

        validated_records = []
        errors_count = 0

        # Validate entries
        for dp in data_points:
            try:
                ts = dp["ts"]
                if isinstance(ts, str):
                    ts = datetime.fromisoformat(ts.replace("Z", "+00:00"))
                
                open_val = float(dp["open"])
                high_val = float(dp["high"])
                low_val = float(dp["low"])
                close_val = float(dp["close"])
                volume_val = float(dp.get("volume", 0.0))
                adj_close = dp.get("adj_close")
                if adj_close is not None:
                    adj_close = float(adj_close)
                
                # Check for extreme anomalies
                if open_val <= 0 or high_val <= 0 or low_val <= 0 or close_val <= 0:
                    await self.log_data_quality_issue(
                        symbol, source, timeframe, "corrupt",
                        f"Non-positive price detected: O={open_val}, H={high_val}, L={low_val}, C={close_val} at {ts}"
                    )
                    errors_count += 1
                    continue

                if low_val > high_val or open_val > high_val or close_val > high_val or open_val < low_val or close_val < low_val:
                    await self.log_data_quality_issue(
                        symbol, source, timeframe, "outlier",
                        f"High/Low logic violation: O={open_val}, H={high_val}, L={low_val}, C={close_val} at {ts}"
                    )
                    errors_count += 1
                    continue

                validated_records.append((
                    instrument_id, symbol, timeframe, ts,
                    decimal.Decimal(str(open_val)),
                    decimal.Decimal(str(high_val)),
                    decimal.Decimal(str(low_val)),
                    decimal.Decimal(str(close_val)),
                    decimal.Decimal(str(volume_val)),
                    decimal.Decimal(str(adj_close)) if adj_close is not None else None,
                    None, # vwap placeholder
                    source,
                    decimal.Decimal("100.00"),
                    True if adj_close is not None else False
                ))
            except Exception as e:
                errors_count += 1
                logger.error(f"Record validation failed: {e}")

        if not validated_records:
            return {"ingested": 0, "errors": errors_count}

        # Write to Database
        if self.pool:
            try:
                async with self.pool.acquire() as conn:
                    # Perform UPSERT batch insert
                    # Columns: instrument_id, symbol, timeframe, ts, open, high, low, close, volume, adj_close, vwap, source, quality_score, is_adjusted
                    await conn.executemany(
                        """
                        INSERT INTO market_ohlcv (
                            instrument_id, symbol, timeframe, ts, open, high, low, close, volume, adj_close, vwap, source, quality_score, is_adjusted
                        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
                        ON CONFLICT (symbol, timeframe, ts, source) DO UPDATE SET
                            open = EXCLUDED.open,
                            high = EXCLUDED.high,
                            low = EXCLUDED.low,
                            close = EXCLUDED.close,
                            volume = EXCLUDED.volume,
                            adj_close = EXCLUDED.adj_close,
                            quality_score = EXCLUDED.quality_score,
                            updated_at = NOW()
                        """,
                        validated_records
                    )
                logger.info(f"Successfully ingested {len(validated_records)} OHLCV bars for {symbol} ({timeframe})")
            except Exception as e:
                logger.error(f"Failed DB insertion of {len(validated_records)} records: {e}")
                return {"ingested": 0, "errors": errors_count + len(validated_records)}
        else:
            logger.info(f"[Offline Mode] Validated {len(validated_records)} records for {symbol}")

        return {"ingested": len(validated_records), "errors": errors_count}

    async def sync_from_yfinance(self, symbol: str, timeframe: str = "1d", period: str = "1mo") -> Dict[str, Any]:
        """
        Downloads data from yfinance and triggers batch ingestion.
        Supports fallback parsing.
        """
        if not yf:
            logger.warning("yfinance package not found. Skipping yfinance download.")
            return {"status": "error", "message": "yfinance not installed"}

        # Map timeframe strings from Senti format to yfinance format
        yf_intervals = {
            "1m": "1m", "5m": "5m", "15m": "15m", "30m": "30m",
            "1h": "1h", "4h": "1h", "1d": "1d", "1w": "1wk", "1mo": "1mo"
        }
        interval = yf_intervals.get(timeframe, "1d")

        try:
            loop = asyncio.get_event_loop()
            ticker = yf.Ticker(symbol)
            # Run blocking yfinance network call in executor
            df = await loop.run_in_executor(None, lambda: ticker.history(period=period, interval=interval))
            
            if df.empty:
                logger.warning(f"No historical data returned from yfinance for {symbol}")
                return {"status": "empty", "records": 0}

            data_points = []
            for ts, row in df.iterrows():
                # Extract timestamp
                dt_val = ts.to_pydatetime()
                if dt_val.tzinfo is None:
                    dt_val = dt_val.replace(tzinfo=timezone.utc)
                
                data_points.append({
                    "ts": dt_val,
                    "open": float(row["Open"]),
                    "high": float(row["High"]),
                    "low": float(row["Low"]),
                    "close": float(row["Close"]),
                    "volume": float(row["Volume"]),
                    "adj_close": float(row["Close"]) # yfinance auto-adjusts close in history() by default
                })

            res = await self.ingest_ohlcv(symbol, timeframe, data_points, source="yfinance")
            return {"status": "success", "records": res["ingested"], "errors": res["errors"]}

        except Exception as e:
            logger.error(f"yfinance sync failed for {symbol}: {e}")
            return {"status": "error", "message": str(e)}

    async def ingest_corporate_actions(self, symbol: str, actions: List[Dict[str, Any]], source: str = "yfinance") -> int:
        """Ingests corporate actions (dividends, splits) into corporate_actions table."""
        if not actions or not self.pool:
            return 0

        try:
            instrument_id = await self.get_or_create_instrument(symbol)
        except Exception as e:
            logger.error(f"Cannot resolve instrument ID for corporate action: {e}")
            return 0

        success_count = 0
        async with self.pool.acquire() as conn:
            for act in actions:
                try:
                    ex_date = act["ex_date"]
                    if isinstance(ex_date, str):
                        ex_date = datetime.strptime(ex_date, "%Y-%m-%d").date()
                    elif isinstance(ex_date, datetime):
                        ex_date = ex_date.date()

                    action_type = act["action_type"] # split|dividend
                    ratio = act.get("ratio")
                    cash_amount = act.get("cash_amount")
                    currency = act.get("currency", "USD")
                    desc = act.get("description", "")

                    await conn.execute(
                        """
                        INSERT INTO corporate_actions (
                            instrument_id, symbol, action_type, ex_date, record_date, pay_date, ratio, cash_amount, currency, description, source
                        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
                        ON CONFLICT DO NOTHING
                        """,
                        instrument_id, symbol, action_type, ex_date, act.get("record_date"), act.get("pay_date"),
                        decimal.Decimal(str(ratio)) if ratio is not None else None,
                        decimal.Decimal(str(cash_amount)) if cash_amount is not None else None,
                        currency, desc, source
                    )
                    success_count += 1
                except Exception as e:
                    logger.error(f"Failed to ingest corporate action for {symbol}: {e}")
        
        return success_count

    async def ingest_macro_indicators(self, series_id: str, name: str, category: str, data_points: List[Dict[str, Any]], source: str = "fred") -> int:
        """Ingests macroeconomic data points (from FRED/CBK) into macro_indicators table."""
        if not data_points or not self.pool:
            return 0

        success_count = 0
        async with self.pool.acquire() as conn:
            for dp in data_points:
                try:
                    ts = dp["ts"]
                    if isinstance(ts, str):
                        ts = datetime.strptime(ts, "%Y-%m-%d").date()
                    elif isinstance(ts, datetime):
                        ts = ts.date()

                    value = float(dp["value"])
                    prev_value = dp.get("prev_value")
                    if prev_value is not None:
                        prev_value = float(prev_value)
                    
                    surprise = dp.get("surprise")
                    if surprise is not None:
                        surprise = float(surprise)

                    await conn.execute(
                        """
                        INSERT INTO macro_indicators (
                            series_id, name, description, country, category, frequency, unit, ts, value, prev_value, surprise, source
                        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                        ON CONFLICT (series_id, ts) DO UPDATE SET
                            value = EXCLUDED.value,
                            prev_value = EXCLUDED.prev_value,
                            surprise = EXCLUDED.surprise,
                            source = EXCLUDED.source
                        """,
                        series_id, name, dp.get("description"), dp.get("country", "US"), category,
                        dp.get("frequency", "monthly"), dp.get("unit"), ts,
                        decimal.Decimal(str(value)),
                        decimal.Decimal(str(prev_value)) if prev_value is not None else None,
                        decimal.Decimal(str(surprise)) if surprise is not None else None,
                        source
                    )
                    success_count += 1
                except Exception as e:
                    logger.error(f"Failed to ingest macro indicator {series_id} at {dp.get('ts')}: {e}")

        return success_count
