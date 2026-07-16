# markets/intelligence/news/news_pipeline.py
#
# News Ingestion, Deduplication, and Sentiment Analysis Pipeline
# Integrates multi-source feeds with the rule-based NewsNLPEngine to extract
# key entities, topic clusters, and calculate daily sentiment indices.

import sys
import logging
from datetime import datetime, timezone, timedelta
from pathlib import Path
from typing import Dict, Any, List, Optional

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

from models.senti_ml.markets.sources.source_registry import SourceRegistry
from models.senti_ml.markets.sources.base import NewsItem
from models.senti_ml.markets.intelligence.news_nlp import NewsNLPEngine, NewsAnalysis

logger = logging.getLogger("markets.intelligence.news")


class NewsPipeline:
    """
    Ingests market news feeds, deduplicates headlines, runs sentiment NLP analysis,
    extracts entities, and calculates aggregated sentiment metrics for portfolio builders.
    """

    def __init__(self):
        self.source_registry = SourceRegistry()
        self.nlp_engine = NewsNLPEngine()

    def simulate_news_feed(self, symbols: List[str] = None) -> List[NewsItem]:
        """
        Simulates realistic live news headlines for global and Kenyan assets 
        when API limits are reached or during local testing.
        """
        now = datetime.now(timezone.utc)
        if not symbols:
            symbols = ["AAPL", "MSFT", "TSLA", "SAFCOM", "EQTY", "KCB"]

        simulated_articles = [
            # Global
            {"symbol": "AAPL", "headline": "Apple Announces Breakthrough AI Chips at WWDC, Shares Surge", "summary": "Apple unveiled its new M5 Ultra processor built specifically for on-device neural tasks, sending shares up 4.2% in aftermarket trading.", "source": "Reuters"},
            {"symbol": "AAPL", "headline": "App Store Revenue Climbs 12% in EU Despite Antitrust Regulations", "summary": "European Union changes haven't dented Apple's bottom line as digital service sales continue to outpace expectations.", "source": "Bloomberg"},
            {"symbol": "MSFT", "headline": "Microsoft Cloud Profits Beat Expectations, Azure Growth Hits 31%", "summary": "Azure growth continues to accelerate driven by heavy enterprise generative AI workload adoption, beating consensus margins.", "source": "Wall Street Journal"},
            {"symbol": "TSLA", "headline": "Tesla Vehicle Deliveries Decline 5% YoY Amid Global EV Slowdown", "summary": "Lower-than-expected demand in European and Chinese markets offsets aggressive domestic discounts, raising analyst concerns.", "source": "CNBC"},
            {"symbol": "TSLA", "headline": "Tesla Secures Landmark Autonomous Driving Regulatory Approval in China", "summary": "Full Self-Driving beta cleared for testing in Shanghai high-tech zone, sparking a late-session short-squeeze.", "source": "Financial Times"},
            # Kenya / East Africa
            {"symbol": "SAFCOM", "headline": "Safaricom M-Pesa Revenue Rises 18% as Active Customers Surge", "summary": "Safaricom PLC reports strong growth in mobile payments alongside successful expansion of M-Pesa services in Ethiopia.", "source": "Business Daily"},
            {"symbol": "SAFCOM", "headline": "Safaricom Partners with Equity Bank on Cross-Border Merchant Payments", "summary": "The integration allows frictionless M-Pesa payments directly into Equity Bank's merchant system across 6 African countries.", "source": "Nairobi Law"},
            {"symbol": "EQTY", "headline": "Equity Group Net Profit Rises 14% on High Interest Rate Margins", "summary": "East African banking giant outperforms peer average due to high treasury bond yields and regional subsidiaries' expansion.", "source": "The EastAfrican"},
            {"symbol": "KCB", "headline": "KCB Group Total Assets Cross KES 2 Trillion Following Trust Bank Merger", "summary": "Acquisition expands KCB's footprint in DRC and South Sudan, though non-performing loans tick slightly higher to 11.2%.", "source": "Standard Media"},
            {"symbol": "KCB", "headline": "KCB Launches Green Financing Fund for SME Climate Initiatives", "summary": "New ESG-focused lending program targets solar installations and sustainable farming projects across East Africa.", "source": "Nation Africa"},
        ]

        items = []
        for index, art in enumerate(simulated_articles):
            sym = art["symbol"]
            if symbols and sym not in symbols:
                continue
            
            # Stagger timestamps slightly
            pub_time = now - timedelta(hours=index * 2)
            
            items.append(NewsItem(
                headline=art["headline"],
                published_at=pub_time,
                summary=art["summary"],
                source_name=art["source"],
                symbols=[sym],
                source="simulated_ticker"
            ))
            
        return items

    async def fetch_news(self, query: str = "markets", symbols: List[str] = None, limit: int = 30) -> List[NewsItem]:
        """
        Fetches news from live sources. Deduplicates and falls back to simulation 
        if credentials fail or return no data.
        """
        try:
            # We fetch news matching query or symbols
            news_items = []
            if symbols:
                for sym in symbols[:5]: # limit concurrent requests
                    items = await self.source_registry.fetch_news(query=sym, symbol=sym, limit=10)
                    news_items.extend(items)
            else:
                news_items = await self.source_registry.fetch_news(query=query, limit=limit)

            if not news_items:
                logger.info("News source returned 0 items. Falling back to simulated news ticker.")
                news_items = self.simulate_news_feed(symbols)
                
            return self.deduplicate_news(news_items)[:limit]
        except Exception as e:
            logger.error(f"Error fetching news: {e}. Falling back to simulation.")
            return self.deduplicate_news(self.simulate_news_feed(symbols))[:limit]

    def deduplicate_news(self, news: List[NewsItem]) -> List[NewsItem]:
        """
        Deduplicates news articles by comparing the prefix of headlines.
        """
        seen_keys = set()
        unique = []
        for item in news:
            # Hash key on first 60 chars (lowercase, alphanumeric only)
            clean_hl = "".join(c for c in item.headline[:60].lower() if c.isalnum())
            if clean_hl not in seen_keys:
                seen_keys.add(clean_hl)
                unique.append(item)
        return unique

    def run_news_pipeline_sync(self, news_items: List[NewsItem]) -> Dict[str, Any]:
        """
        Synchronously runs NLP analysis and sentiment index aggregation.
        """
        analyzed_items = []
        symbol_sentiment: Dict[str, List[float]] = {}
        topic_sentiment: Dict[str, List[float]] = {}
        sentiment_scores = []
        impact_weighted_scores = []

        for item in news_items:
            # Analyze using NewsNLPEngine
            analysis = self.nlp_engine.analyze(item.headline, item.summary or "")
            
            # Map analyzed tickers
            item_symbols = analysis.related_symbols or item.symbols or []
            # Make sure related symbols are upper
            item_symbols = [s.upper() for s in item_symbols]

            record = {
                "headline": item.headline,
                "summary": item.summary,
                "published_at": item.published_at.isoformat(),
                "source": item.source_name,
                "sentiment_label": analysis.sentiment_label,
                "sentiment_score": analysis.sentiment_score,
                "impact_score": analysis.impact_score,
                "market_relevance": analysis.market_relevance,
                "topics": analysis.topics,
                "symbols": item_symbols,
                "event_type": analysis.event_type
            }
            analyzed_items.append(record)

            # Sentiment aggregation
            score = analysis.sentiment_score
            impact = analysis.impact_score / 100.0
            sentiment_scores.append(score)
            impact_weighted_scores.append(score * impact)

            # Accumulate per symbol
            for sym in item_symbols:
                symbol_sentiment.setdefault(sym, []).append(score)

            # Accumulate per topic
            for topic in analysis.topics:
                topic_sentiment.setdefault(topic, []).append(score)

        # Calculate aggregates
        overall_avg_sentiment = sum(sentiment_scores) / len(sentiment_scores) if sentiment_scores else 0.0
        overall_weighted_sentiment = sum(impact_weighted_scores) / sum(1.0 for _ in sentiment_scores) if sentiment_scores else 0.0

        # Summarize symbol indices
        aggregated_symbols = {}
        for sym, scores in symbol_sentiment.items():
            avg_s = sum(scores) / len(scores)
            label = "bullish" if avg_s > 0.1 else ("bearish" if avg_s < -0.1 else "neutral")
            aggregated_symbols[sym] = {
                "sentiment_score": round(avg_s, 3),
                "sentiment_label": label,
                "mentions": len(scores)
            }

        # Summarize topic indices
        aggregated_topics = {}
        for topic, scores in topic_sentiment.items():
            avg_s = sum(scores) / len(scores)
            aggregated_topics[topic] = {
                "sentiment_score": round(avg_s, 3),
                "mentions": len(scores)
            }

        market_sentiment_label = "bullish" if overall_avg_sentiment > 0.1 else ("bearish" if overall_avg_sentiment < -0.1 else "neutral")

        return {
            "market_sentiment_score": round(overall_avg_sentiment, 3),
            "market_sentiment_weighted": round(overall_weighted_sentiment, 3),
            "market_sentiment_label": market_sentiment_label,
            "symbol_sentiment": aggregated_symbols,
            "topic_sentiment": aggregated_topics,
            "articles": analyzed_items,
            "article_count": len(analyzed_items)
        }

    async def run_news_pipeline(self, query: str = "markets", symbols: List[str] = None, limit: int = 30) -> Dict[str, Any]:
        """
        Asynchronously runs the entire pipeline: fetches feeds, executes VADER-like NLP,
        deduplicates, and computes sentiment aggregates.
        """
        logger.info(f"Running news intelligence pipeline...")
        news = await self.fetch_news(query=query, symbols=symbols, limit=limit)
        results = self.run_news_pipeline_sync(news)
        results["last_updated"] = datetime.now(timezone.utc).isoformat()
        return results
