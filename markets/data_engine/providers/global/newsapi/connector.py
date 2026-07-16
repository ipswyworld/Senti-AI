# markets/data_engine/providers/global/newsapi/connector.py
import hashlib
from datetime import datetime, timedelta
from typing import Dict, List, Any, Optional, Union

class NewsAPIConnector:
    """
    NewsAPI simulator connector.
    Provides simulated financial news feed search, headline aggregation, and article sentiment scores.
    """
    
    NEWS_TEMPLATES = {
        "crypto": [
            ("Bitcoin Surges to New Highs Amid Institutional Inflows", "BTC price breaks resistance as institutional interest intensifies across global markets.", 0.85),
            ("Regulatory Crackdown Fears Spark Crypto Selloff", "Major digital assets experience downward pressure following warnings from regulatory bodies.", -0.70),
            ("Ethereum Gas Fees Hit Record Lows in Layer-2 Shift", "Network usage transitions to L2 rollups, resulting in lower mainnet transaction costs.", 0.40),
            ("DeFi Protocol Exploit Results in Multimillion Loss", "Smart contract vulnerability exploited in a popular yield optimization vault.", -0.80),
        ],
        "inflation": [
            ("Central Bank Raises Policy Rate to Combat Inflation", "Monetary policy committee votes to raise rates by 50 basis points to cool down prices.", -0.30),
            ("Consumer Price Index Rises More Than Expected", "Latest CPI report indicates persistent inflation across energy, food, and housing sectors.", -0.50),
            ("Supply Chain Bottlenecks Easing, Suggesting Lower Inflation Ahead", "Global logistics indicators show significant freight cost reductions, easing wholesale price pressures.", 0.60),
            ("Wage Growth Slows down, Reducing Wage-Price Spiral Risk", "Labor market data indicates cooling wage demands, potentially easing monetary tightening.", 0.50),
        ],
        "stocks": [
            ("Tech Sector Rally Drives Major Indices Higher", "Strong corporate earnings from AI chipmakers propel Nasdaq and S&P 500 to new records.", 0.75),
            ("Yield Curve Inversion Deepens, Warning of Recession", "Bond markets indicate long-term economic concerns as short-term yields remain elevated.", -0.60),
            ("Retail Sales Show Surprising Strength in Latest Report", "Consumer spending remains robust despite elevated interest rates and credit conditions.", 0.45),
            ("Energy Stocks Slide as Crude Oil Prices Retrace", "Oil exploration and service firms see profit-taking following inventory increases.", -0.20),
        ],
        "ai": [
            ("Generative AI Breakthroughs Boost Productivity Across Industries", "New enterprise language models show dramatic improvement in reasoning and automation tasks.", 0.80),
            ("AI Chip Supply Constraints Threaten Tech Capital Expenditure Plans", "Leading hardware manufacturers report backlogs extending into next fiscal year.", -0.25),
            ("Autonomous Agents Enter Production in Financial Planning Services", "Robo-advisors utilizing advanced LLM reasoning begin rolling out to retail clients.", 0.65),
            ("Safety Researchers Call for Regulation of Advanced Neural Network Models", "Joint statement warns of emerging cognitive capabilities without adequate control frameworks.", -0.15),
        ],
        "m-pesa": [
            ("Safaricom Launches New Payment Links Engine for M-Pesa Merchant Settlement", "New platform facilitates direct developer integration and instant GL posting.", 0.90),
            ("M-Pesa Regional Expansion Accelerates with New Central Bank Approvals", "Mobile money operator secures licenses to begin operations in neighboring East African states.", 0.75),
            ("Safaricom Core Earnings Jump on Strong Mobile Money Growth", "Half-year financial report shows transactional volume increases offset voice revenue decline.", 0.80),
            ("System Maintenance Notice: M-Pesa Services Fully Restored After Scheduled Upgrade", "Scheduled database migration completes successfully, resolving transient payment latency.", 0.20),
        ]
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

    def _match_category(self, query: str) -> str:
        q = query.lower()
        if "crypto" in q or "bitcoin" in q or "eth" in q or "coin" in q:
            return "crypto"
        if "inflation" in q or "cpi" in q or "price" in q:
            return "inflation"
        if "stock" in q or "market" in q or "index" in q or "aapl" in q:
            return "stocks"
        if "ai" in q or "model" in q or "gpt" in q:
            return "ai"
        if "pesa" in q or "safaricom" in q or "mpesa" in q:
            return "m-pesa"
        return "stocks"  # Default fallback

    def get_top_headlines(self, query: str = "general") -> List[Dict[str, Any]]:
        """
        Simulates retrieving top headlines based on a query.
        """
        category = self._match_category(query)
        templates = self.NEWS_TEMPLATES[category]
        
        now = datetime.utcnow()
        articles = []
        for i, (title, desc, sentiment) in enumerate(templates):
            # Seed based on date and index to create unique daily article published times
            pub_seed = f"{query}-{category}-{now.strftime('%Y-%m-%d')}-{i}"
            if self.seed is not None:
                pub_seed += f"-{self.seed}"
            h = hashlib.sha256(pub_seed.encode()).digest()
            
            hours_ago = (h[0] % 24)
            pub_date = now - timedelta(hours=hours_ago, minutes=h[1]%60)
            
            articles.append({
                "source": {"id": "senti-news", "name": "Senti News Aggregator"},
                "author": f"Staff Writer {h[2] % 5}",
                "title": title,
                "description": desc,
                "url": f"https://sentinews.co/article/{abs(hash(title))}",
                "publishedAt": pub_date.isoformat(),
                "content": desc + " Full report available on Senti Business terminal.",
                "sentiment": sentiment
            })
        return articles

    def get_everything(self, query: str) -> List[Dict[str, Any]]:
        """
        Simulates the comprehensive everything endpoint from NewsAPI.
        """
        return self.get_top_headlines(query)

    # The following mock interface methods provide compatibility with MarketConnector structures:
    
    def get_ticker(self, symbol: str) -> Dict[str, Any]:
        """
        Simulates a Sentiment Index Price (0-100 index) based on news sentiment.
        """
        headlines = self.get_top_headlines(symbol)
        avg_sentiment = sum(a["sentiment"] for a in headlines) / max(len(headlines), 1)
        
        # Translate sentiment (-1 to 1) into an index price (0 to 100)
        index_price = round(50.0 + (avg_sentiment * 40.0), 2)
        
        now = datetime.utcnow()
        return {
            "symbol": symbol.upper(),
            "price": index_price,
            "bid": round(index_price - 0.05, 2),
            "ask": round(index_price + 0.05, 2),
            "volume_24h": len(headlines) * 1000.0,
            "high": index_price,
            "low": index_price,
            "open": 50.0,
            "currency": "INDEX",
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
        Generates historical Sentiment Index bars based on daily news sentiment.
        """
        start_dt = self._parse_datetime(start_date)
        end_dt = self._parse_datetime(end_date)
        
        if start_dt > end_dt:
            return []
            
        delta = timedelta(days=1)
        bars = []
        current_dt = start_dt
        while current_dt <= end_dt:
            next_dt = current_dt + delta
            
            # Deterministic index price for this day
            day_str = current_dt.strftime("%Y-%m-%d")
            h = hashlib.sha256(f"{symbol}-{day_str}".encode()).digest()
            sent_factor = ((h[0] % 200) - 100) / 100.0 # -1.0 to 1.0
            price = round(50.0 + (sent_factor * 35.0), 2)
            
            bars.append({
                "timestamp": current_dt.isoformat(),
                "open": price,
                "high": price,
                "low": price,
                "close": price,
                "volume": 5.0
            })
            current_dt = next_dt
        return bars

    def get_order_book(self, symbol: str, depth: int = 5) -> Dict[str, Any]:
        """
        Retrieves a mock order book representing retail sentiment order depth.
        """
        ticker = self.get_ticker(symbol)
        price = ticker["price"]
        
        bids = []
        asks = []
        now = datetime.utcnow()
        
        for i in range(1, depth + 1):
            bid_price = round(price - (i * 0.1), 2)
            ask_price = round(price + (i * 0.1), 2)
            bids.append([bid_price, 500.0 / i])
            asks.append([ask_price, 500.0 / i])
            
        return {
            "symbol": symbol.upper(),
            "currency": "INDEX",
            "timestamp": now.isoformat(),
            "bids": bids,
            "asks": asks
        }
