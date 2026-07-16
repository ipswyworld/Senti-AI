# markets/data_engine/providers/global/cbk/connector.py
import hashlib
import math
from datetime import datetime, timedelta
from typing import Dict, List, Any, Optional, Union

class CBKConnector:
    """
    Central Bank of Kenya (CBK) simulator connector.
    Provides official exchange rate tracking, Treasury yield curve tracking, and monetary policy rate indicators.
    """
    
    BASE_PRICES = {
        # FX Rates
        "USD/KES": 130.00,
        "GBP/KES": 165.00,
        "EUR/KES": 140.00,
        # Policy & Debt Yields (represented as percentages)
        "CBR": 13.00,          # Central Bank Rate
        "Inflation": 5.00,     # Inflation Rate
        "91DayTBill": 15.50,   # Treasury Bill Yields
        "182DayTBill": 16.00,
        "364DayTBill": 16.50,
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
            raise ValueError(f"Unsupported symbol/indicator: {symbol}")
        
        base_val = self.BASE_PRICES[symbol]
        epoch = datetime(2026, 1, 1)
        dt_naive = dt.replace(tzinfo=None)
        hours = (dt_naive - epoch).total_seconds() / 3600.0
        
        h = hashlib.sha256(symbol.encode("utf-8")).digest()
        
        if "/" in symbol:  # FX Rate
            drift = (h[0] % 100) / 2000.0
            f1 = (h[1] % 100) / 100.0
            wave1 = math.sin(hours * 0.004 * f1) * 0.05
            trend = hours * 0.00001 * drift
            seed_str = f"{symbol}-{dt_naive.strftime('%Y-%m-%d')}"  # Daily publication
            if self.seed is not None:
                seed_str += f"-{self.seed}"
            h_seed = hashlib.sha256(seed_str.encode("utf-8")).digest()
            noise = ((h_seed[0] % 100) - 50) / 1000.0
            multiplier = 1.0 + trend + wave1 + noise
            val = max(base_val * multiplier, 1.0)
            return round(val, 4)
        else:  # Macro rates/yields (Slow moving)
            drift = (h[0] % 100) / 5000.0
            f1 = (h[1] % 100) / 200.0
            # Macro rates change monthly or weekly
            days = hours / 24.0
            wave1 = math.sin(days * 0.05 * f1) * 0.08
            trend = days * 0.0001 * drift
            
            # Seed based on date to preserve weekly/monthly rate updates
            # CBR and Inflation updated monthly, TBills weekly
            date_fmt = "%Y-%U" if "TBill" in symbol else "%Y-%m"
            seed_str = f"{symbol}-{dt_naive.strftime(date_fmt)}"
            if self.seed is not None:
                seed_str += f"-{self.seed}"
            h_seed = hashlib.sha256(seed_str.encode("utf-8")).digest()
            noise = ((h_seed[0] % 100) - 50) / 1000.0
            
            multiplier = 1.0 + trend + wave1 + noise
            val = max(base_val * multiplier, 0.01)
            return round(val, 2)

    def get_ticker(self, symbol: str) -> Dict[str, Any]:
        """
        Retrieves the simulated current CBK indicator rate, high, low, and open.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by CBK.")
        
        now = datetime.utcnow()
        price = self._get_price_at_time(symbol, now)
        
        start_of_day = datetime(now.year, now.month, now.day)
        open_price = self._get_price_at_time(symbol, start_of_day)
        
        prices_today = [open_price, price]
        high_price = max(prices_today)
        low_price = min(prices_today)
        
        # Define spreads
        if "/" in symbol:
            spread = 0.50 # e.g. 0.5 KES spread for interbank FX
            currency = "KES"
            volume = 5000000.0  # Simulated USD equivalent
        else:
            spread = 0.05 # e.g. 0.05 percentage points spread for secondary market yields
            currency = "%"
            volume = 150000000.0  # KES T-bill auction volume
            
        bid = round(price - (spread * 0.5), 4 if "/" in symbol else 2)
        ask = round(price + (spread * 0.5), 4 if "/" in symbol else 2)
        
        return {
            "symbol": symbol,
            "price": price,
            "bid": bid,
            "ask": ask,
            "volume_24h": volume,
            "high": high_price,
            "low": low_price,
            "open": open_price,
            "currency": currency,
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
        Generates historical macro indicator series over the specified time range.
        For CBK, intervals below '1d' are discouraged but supported.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by CBK.")
        
        start_dt = self._parse_datetime(start_date)
        end_dt = self._parse_datetime(end_date)
        
        if start_dt > end_dt:
            return []
            
        if interval == "1d":
            delta = timedelta(days=1)
        elif interval == "1h":
            delta = timedelta(hours=1)
        elif interval in ("15m", "5m", "1m"):
            delta = timedelta(minutes=15) # Default macro data to slow ticks
        else:
            raise ValueError(f"Unsupported interval: {interval}")
            
        bars = []
        current_dt = start_dt
        while current_dt <= end_dt:
            next_dt = current_dt + delta
            
            open_p = self._get_price_at_time(symbol, current_dt)
            close_p = self._get_price_at_time(symbol, next_dt if next_dt <= end_dt else end_dt)
            
            samples = [open_p, close_p]
            high_p = max(samples)
            low_p = min(samples)
            
            h_bar = hashlib.sha256(f"{symbol}-{current_dt.isoformat()}".encode("utf-8")).digest()
            vol = float((h_bar[2] % 50) + 1) * 100000.0
            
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
        Retrieves simulated order books reflecting interbank FX depth or Treasury auctions.
        """
        if symbol not in self.BASE_PRICES:
            raise ValueError(f"Symbol {symbol} is not supported by CBK.")
            
        ticker = self.get_ticker(symbol)
        price = ticker["price"]
        
        is_fx = "/" in symbol
        spread = 0.5 if is_fx else 0.05
        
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
            
            # KES bonds or dollars
            scale = 100000.0 if is_fx else 5000000.0
            bid_size = float((r_bid[0] % 100) + 1) * scale
            ask_size = float((r_ask[0] % 100) + 1) * scale
            
            bid_price = round(price - (i * spread * 0.5), 4 if is_fx else 2)
            ask_price = round(price + (i * spread * 0.5), 4 if is_fx else 2)
            
            bids.append([bid_price, bid_size])
            asks.append([ask_price, ask_size])
            
        return {
            "symbol": symbol,
            "currency": "KES" if is_fx else "%",
            "timestamp": now.isoformat(),
            "bids": bids,
            "asks": asks
        }
