# markets/data_engine/providers/global/fred/connector.py
import hashlib
import math
from datetime import datetime, timedelta
from typing import Dict, List, Any, Optional, Union

class FREDConnector:
    """
    Federal Reserve Economic Data (FRED) simulator connector.
    Provides macroeconomic time-series simulation for GDP, CPI, unemployment, and fed funds rates.
    """
    
    BASE_PRICES = {
        "GDPC1": 22000.0,    # Real Gross Domestic Product (Quarterly)
        "CPIAUCSL": 310.0,   # Consumer Price Index (Monthly)
        "UNRATE": 3.8,       # Civilian Unemployment Rate (Monthly)
        "FEDFUNDS": 5.33,    # Effective Federal Funds Rate (Daily/Monthly)
    }
    
    def __init__(self, seed: Optional[int] = None):
        self.seed = seed
        
    def _parse_datetime(self, val: Any) -> datetime:
        if isinstance(val, datetime):
            return val.replace(tzinfo=None)
        if isinstance(val, str):
            for fmt in ("%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%Y-%m-%d", "%Y-%m-%dT%H:%M:%S"):
                try:
                    return datetime.strptime(val, fmt)
                except ValueError:
                    continue
            try:
                return datetime.fromisoformat(val).replace(tzinfo=None)
            except Exception:
                pass
        return datetime.utcnow()

    def _get_price_at_time(self, symbol: str, dt: datetime) -> float:
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Unsupported economic series: {symbol}")
        
        base_val = self.BASE_PRICES[symbol]
        epoch = datetime(2026, 1, 1)
        dt_naive = dt.replace(tzinfo=None)
        days = (dt_naive - epoch).total_seconds() / 86400.0
        
        h = hashlib.sha256(symbol.encode("utf-8")).digest()
        
        # Determine frequency parameter updates
        if symbol == "GDPC1":  # Quarterly
            # Group by quarter
            quarter_str = f"{dt_naive.year}-Q{(dt_naive.month - 1) // 3 + 1}"
            seed_str = f"{symbol}-{quarter_str}"
            f = 0.05
            vol = 0.02
        elif symbol in ("CPIAUCSL", "UNRATE"):  # Monthly
            month_str = f"{dt_naive.year}-{dt_naive.month}"
            seed_str = f"{symbol}-{month_str}"
            f = 0.15
            vol = 0.04
        else:  # Daily
            seed_str = f"{symbol}-{dt_naive.strftime('%Y-%m-%d')}"
            f = 0.40
            vol = 0.03
            
        if self.seed is not None:
            seed_str += f"-{self.seed}"
            
        h_seed = hashlib.sha256(seed_str.encode("utf-8")).digest()
        noise = ((h_seed[0] % 200) - 100) / 1000.0 * vol
        
        # Slow moving sine-based growth/trend
        drift = (h[0] % 100) / 500.0
        wave = math.sin(days * 0.005 * f) * vol
        trend = days * 0.00015 * drift
        
        multiplier = 1.0 + trend + wave + noise
        val = max(base_val * multiplier, 0.0)
        
        return round(val, 2 if symbol in ("GDPC1", "CPIAUCSL", "FEDFUNDS") else 1)

    def get_ticker(self, symbol: str) -> Dict[str, Any]:
        """
        Retrieves the latest available value of a macroeconomic indicator.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by FRED.")
        
        now = datetime.utcnow()
        value = self._get_price_at_time(symbol, now)
        
        start_of_day = datetime(now.year, now.month, now.day)
        open_value = self._get_price_at_time(symbol, start_of_day)
        
        # Spreads represent bid/ask point differentials for futures/OTC swap markets
        spread = 0.05 if symbol in ("FEDFUNDS", "UNRATE") else 2.0
        bid = round(value - (spread * 0.5), 2 if symbol != "UNRATE" else 1)
        ask = round(value + (spread * 0.5), 2 if symbol != "UNRATE" else 1)
        
        return {
            "symbol": symbol,
            "price": value,
            "bid": bid,
            "ask": ask,
            "volume_24h": 0.0,  # Macro statistics do not have trading volume
            "high": max(open_value, value),
            "low": min(open_value, value),
            "open": open_value,
            "currency": "INDEX" if symbol != "FEDFUNDS" and symbol != "UNRATE" else "PERCENT",
            "timestamp": now.isoformat()
        }

    def get_historical_bars(
        self, 
        symbol: str, 
        start_date: Union[str, datetime], 
        end_date: Union[str, datetime], 
        interval: str = "1d"
    ) -> List[Dict[str, Any]]:
        """
        Generates historical economic series data. Recommended interval is '1d'.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by FRED.")
        
        start_dt = self._parse_datetime(start_date)
        end_dt = self._parse_datetime(end_date)
        
        if start_dt > end_dt:
            return []
            
        # Forces daily granularity or greater
        if interval == "1d":
            delta = timedelta(days=1)
        elif interval == "1h":
            delta = timedelta(hours=1)
        else:
            delta = timedelta(days=1)
            
        bars = []
        current_dt = start_dt
        while current_dt <= end_dt:
            next_dt = current_dt + delta
            
            open_v = self._get_price_at_time(symbol, current_dt)
            close_v = self._get_price_at_time(symbol, next_dt if next_dt <= end_dt else end_dt)
            
            bars.append({
                "timestamp": current_dt.isoformat(),
                "open": open_v,
                "high": max(open_v, close_v),
                "low": min(open_v, close_v),
                "close": close_v,
                "volume": 0.0
            })
            
            current_dt = next_dt
            
        return bars

    def get_order_book(self, symbol: str, depth: int = 5) -> Dict[str, Any]:
        """
        Retrieves a conceptual order book depth (representing interest rate swap desk or derivative spreads).
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by FRED.")
            
        ticker = self.get_ticker(symbol)
        price = ticker["price"]
        spread = 0.05 if symbol in ("FEDFUNDS", "UNRATE") else 2.0
        
        bids = []
        asks = []
        now = datetime.utcnow()
        minute_str = now.strftime("%Y-%m-%d-%H-%M")
        
        for i in range(1, depth + 1):
            seed_bid = f"{symbol}-bid-{i}-{minute_str}"
            seed_ask = f"{symbol}-ask-{i}-{minute_str}"
            if self.seed is not None:
                seed_bid += f"-{self.seed}"
                seed_ask += f"-{self.seed}"
                
            r_bid = hashlib.sha256(seed_bid.encode()).digest()
            r_ask = hashlib.sha256(seed_ask.encode()).digest()
            
            size = float((r_bid[0] % 100) + 1) * 1000000.0 # OTC contract size
            
            bid_price = round(price - (i * spread * 0.5), 2 if symbol != "UNRATE" else 1)
            ask_price = round(price + (i * spread * 0.5), 2 if symbol != "UNRATE" else 1)
            
            bids.append([bid_price, size])
            asks.append([ask_price, size])
            
        return {
            "symbol": symbol,
            "currency": ticker["currency"],
            "timestamp": now.isoformat(),
            "bids": bids,
            "asks": asks
        }
