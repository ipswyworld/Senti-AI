# markets/data_engine/providers/global/finnhub/connector.py
import hashlib
import math
from datetime import datetime, timedelta
from typing import Dict, List, Any, Optional, Union

class FinnhubConnector:
    """
    Finnhub API simulator connector.
    Provides real-time quote streaming simulation, company profile data, forex, and commodities quotes.
    """
    
    BASE_PRICES = {
        "AAPL": 180.0,
        "MSFT": 400.0,
        "EURUSD=X": 1.0825,  # Forex pair
        "USO": 75.00,        # Oil ETF
    }
    
    CURRENCY = "USD"
    SPREAD_PCT = 0.0003  # 0.03%
    VOLUME_SCALE = 500.0
    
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
            raise ValueError(f"Unsupported symbol: {symbol}")
        
        base_price = self.BASE_PRICES[symbol]
        epoch = datetime(2026, 1, 1)
        dt_naive = dt.replace(tzinfo=None)
        hours = (dt_naive - epoch).total_seconds() / 3600.0
        
        h = hashlib.sha256(symbol.encode("utf-8")).digest()
        drift = (h[0] % 100) / 1000.0
        f1 = (h[1] % 100) / 50.0
        f2 = (h[2] % 100) / 100.0
        f3 = (h[3] % 100) / 200.0
        
        wave1 = math.sin(hours * 0.015 * f1) * 0.06
        wave2 = math.cos(hours * 0.07 * f2) * 0.03
        wave3 = math.sin(hours * 0.25 * f3) * 0.01
        trend = hours * 0.00003 * drift
        
        seed_str = f"{symbol}-{dt_naive.strftime('%Y-%m-%d-%H-%M')}"
        if self.seed is not None:
            seed_str += f"-{self.seed}"
        h_seed = hashlib.sha256(seed_str.encode("utf-8")).digest()
        noise = ((h_seed[0] % 200) - 100) / 1000.0
        
        multiplier = 1.0 + trend + wave1 + wave2 + wave3 + noise
        price = max(base_price * multiplier, 0.0001)
        
        return round(price, 4 if base_price < 2.0 else 2)

    def get_ticker(self, symbol: str) -> Dict[str, Any]:
        """
        Retrieves the simulated current ticker price, high, low, open, and volume.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by Finnhub.")
        
        now = datetime.utcnow()
        price = self._get_price_at_time(symbol, now)
        
        start_of_day = datetime(now.year, now.month, now.day)
        open_price = self._get_price_at_time(symbol, start_of_day)
        
        prices_today = [open_price, price]
        for hour in [9, 11, 13, 15]:
            sample_time = start_of_day + timedelta(hours=hour)
            if sample_time <= now:
                prices_today.append(self._get_price_at_time(symbol, sample_time))
                
        high_price = max(prices_today)
        low_price = min(prices_today)
        
        day_seed = f"{symbol}-{now.strftime('%Y-%m-%d')}"
        if self.seed is not None:
            day_seed += f"-{self.seed}"
        h_vol = hashlib.sha256(day_seed.encode("utf-8")).digest()
        base_vol = float((h_vol[0] % 100) + 1) * self.VOLUME_SCALE * 10
        
        spread = max(price * self.SPREAD_PCT, 0.0001)
        bid = round(price - (spread * 0.5), 4 if price < 2.0 else 2)
        ask = round(price + (spread * 0.5), 4 if price < 2.0 else 2)
        
        return {
            "symbol": symbol,
            "price": price,
            "bid": bid,
            "ask": ask,
            "volume_24h": base_vol,
            "high": high_price,
            "low": low_price,
            "open": open_price,
            "currency": self.CURRENCY,
            "timestamp": now.isoformat()
        }

    def get_company_profile(self, symbol: str) -> Dict[str, Any]:
        """
        Simulates Finnhub's stock profile endpoint.
        """
        profiles = {
            "AAPL": {
                "country": "US",
                "currency": "USD",
                "exchange": "NASDAQ/NMS (GLOBAL MARKET)",
                "ipo": "1980-12-12",
                "marketCapitalization": 2950000.0,
                "name": "Apple Inc",
                "shareOutstanding": 15400.0,
                "weburl": "https://www.apple.com/"
            },
            "MSFT": {
                "country": "US",
                "currency": "USD",
                "exchange": "NASDAQ/NMS (GLOBAL MARKET)",
                "ipo": "1986-03-13",
                "marketCapitalization": 3100000.0,
                "name": "Microsoft Corp",
                "shareOutstanding": 7430.0,
                "weburl": "https://www.microsoft.com/"
            },
            "USO": {
                "country": "US",
                "currency": "USD",
                "exchange": "NYSE Arca",
                "ipo": "2006-04-10",
                "marketCapitalization": 1500.0,
                "name": "United States Oil Fund LP",
                "shareOutstanding": 20.0,
                "weburl": "https://www.uscafunds.com/"
            }
        }
        if symbol not in profiles:
            raise ValueError(f"No profile available for {symbol}")
        return profiles[symbol]

    def get_historical_bars(
        self, 
        symbol: str, 
        start_date: Union[str, datetime], 
        end_date: Union[str, datetime], 
        interval: str = "1d"
    ) -> List[Dict[str, Any]]:
        """
        Generates historical OHLCV bars over the specified time range.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by Finnhub.")
        
        start_dt = self._parse_datetime(start_date)
        end_dt = self._parse_datetime(end_date)
        
        if start_dt > end_dt:
            return []
            
        if interval == "1d":
            delta = timedelta(days=1)
        elif interval == "1h":
            delta = timedelta(hours=1)
        elif interval == "15m":
            delta = timedelta(minutes=15)
        elif interval == "5m":
            delta = timedelta(minutes=5)
        elif interval == "1m":
            delta = timedelta(minutes=1)
        else:
            raise ValueError(f"Unsupported interval: {interval}")
            
        bars = []
        current_dt = start_dt
        while current_dt <= end_dt:
            next_dt = current_dt + delta
            
            open_p = self._get_price_at_time(symbol, current_dt)
            close_p = self._get_price_at_time(symbol, next_dt if next_dt <= end_dt else end_dt)
            
            samples = [open_p, close_p]
            mid_dt = current_dt + (delta / 2)
            samples.append(self._get_price_at_time(symbol, mid_dt))
            
            high_p = max(samples)
            low_p = min(samples)
            
            h_bar = hashlib.sha256(f"{symbol}-{current_dt.isoformat()}".encode("utf-8")).digest()
            factor_high = 1.0 + ((h_bar[0] % 10) / 1000.0)
            factor_low = 1.0 - ((h_bar[1] % 10) / 1000.0)
            
            high_p = round(max(high_p * factor_high, open_p, close_p), 4 if open_p < 2.0 else 2)
            low_p = round(min(low_p * factor_low, open_p, close_p), 4 if open_p < 2.0 else 2)
            vol = float((h_bar[2] % 50) + 1) * self.VOLUME_SCALE
            
            bars.append({
                "timestamp": current_dt.isoformat(),
                "open": open_p,
                "high": high_p,
                "low": low_p,
                "close": close_p,
                "volume": vol
            })
            
            current_dt = next_dt
            
        return bars

    def get_order_book(self, symbol: str, depth: int = 5) -> Dict[str, Any]:
        """
        Retrieves the simulated order book with the specified depth levels.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by Finnhub.")
            
        ticker = self.get_ticker(symbol)
        price = ticker["price"]
        spread = max(price * self.SPREAD_PCT, 0.0001)
        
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
            
            bid_size = float((r_bid[0] % 100) + 1) * self.VOLUME_SCALE
            ask_size = float((r_ask[0] % 100) + 1) * self.VOLUME_SCALE
            
            bid_price = round(price - (i * spread * 0.5), 4 if price < 2.0 else 2)
            ask_price = round(price + (i * spread * 0.5), 4 if price < 2.0 else 2)
            
            bids.append([bid_price, bid_size])
            asks.append([ask_price, ask_size])
            
        return {
            "symbol": symbol,
            "currency": self.CURRENCY,
            "timestamp": now.isoformat(),
            "bids": bids,
            "asks": asks
        }
