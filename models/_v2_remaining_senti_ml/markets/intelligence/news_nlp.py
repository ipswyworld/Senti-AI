# senti_ml/markets/intelligence/news_nlp.py

import re, logging
from dataclasses import dataclass
from typing import Optional
import asyncio

logger = logging.getLogger("markets.news_nlp")


@dataclass
class NewsAnalysis:
    headline:        str
    sentiment_score: float    # -1.0 to 1.0
    sentiment_label: str      # very_bearish|bearish|neutral|bullish|very_bullish
    impact_score:    float    # 0-100
    topics:          list
    related_symbols: list
    key_entities:    list
    market_relevance:str      # high|medium|low|none
    event_type:      Optional[str]  # earnings|rates|macro|geopolitical|corporate|regulatory
    summary:         str


# Sentiment word lists — Kenya-aware, global financial context
BULLISH_WORDS = {
    "surge","rally","soar","jump","climb","gain","rise","beat","exceed","outperform",
    "record","high","upgrade","growth","profit","strong","robust","positive","bullish",
    "breakout","momentum","expansion","boom","recovery","optimism","buy","overweight",
    "above expectations","better than expected","raised guidance","revenue beat","earnings beat",
}

BEARISH_WORDS = {
    "fall","drop","plunge","crash","decline","loss","miss","disappoint","underperform",
    "low","downgrade","weak","negative","bearish","recession","slowdown","concern","risk",
    "below expectations","worse than expected","lowered guidance","revenue miss","earnings miss",
    "default","bankruptcy","collapse","panic","sell","underweight","cut","layoffs",
}

HIGH_IMPACT_KEYWORDS = {
    "fed","federal reserve","rate hike","rate cut","interest rate","inflation","cpi","nfp",
    "payrolls","gdp","recession","crisis","cbk","central bank","ecb","boe","boj","pboc",
    "earnings","quarterly results","guidance","acquisition","merger","ipo","delisting",
    "sanctions","war","election","covid","bankruptcy","default","crash","circuit breaker",
}

MACRO_TOPICS    = {"rates","inflation","gdp","employment","trade","policy","central_bank"}
EARNINGS_TOPICS = {"earnings","guidance","revenue","eps","quarterly","annual"}


class NewsNLPEngine:
    """
    News NLP engine — sentiment, impact, entity extraction, topic classification.
    Rule-based with VADER-inspired scoring.
    Designed for financial market context.
    """

    def analyze(self, headline: str, summary: str = "") -> NewsAnalysis:
        text       = (headline + " " + (summary or "")).lower()
        full_text  = headline + " " + (summary or "")

        # ── SENTIMENT SCORING ──────────────────────────────────────
        bull_count = sum(1 for w in BULLISH_WORDS if w in text)
        bear_count = sum(1 for w in BEARISH_WORDS if w in text)
        total      = bull_count + bear_count

        if total == 0:
            sentiment_score = 0.0
        else:
            sentiment_score = (bull_count - bear_count) / total

        # Normalize to -1 to 1
        sentiment_score = max(-1.0, min(1.0, sentiment_score))

        # ── NEGATION HANDLING ──────────────────────────────────────
        negations = ["not","no","never","without","fails","missed","below","under","unexpected"]
        for neg in negations:
            if neg in text:
                sentiment_score *= -0.5  # Flip partially

        # ── SENTIMENT LABEL ───────────────────────────────────────
        if   sentiment_score >  0.5: label = "very_bullish"
        elif sentiment_score >  0.1: label = "bullish"
        elif sentiment_score < -0.5: label = "very_bearish"
        elif sentiment_score < -0.1: label = "bearish"
        else:                        label = "neutral"

        # ── IMPACT SCORE ──────────────────────────────────────────
        high_impact_count = sum(1 for kw in HIGH_IMPACT_KEYWORDS if kw in text)
        impact_score = min(100, 20 + high_impact_count * 15)

        # Boost for very negative/positive headlines
        if abs(sentiment_score) > 0.6:
            impact_score = min(100, impact_score + 20)

        # ── TOPIC CLASSIFICATION ──────────────────────────────────
        topics = []
        if any(w in text for w in ["fed","rate","interest","inflation","cpi","pce","hike","cut"]):
            topics.append("rates_monetary")
        if any(w in text for w in ["earnings","revenue","profit","eps","quarterly","guidance"]):
            topics.append("earnings")
        if any(w in text for w in ["gdp","growth","recession","economy","employment","payroll","jobs"]):
            topics.append("macro")
        if any(w in text for w in ["war","sanction","election","geopolitical","conflict","ukraine","taiwan"]):
            topics.append("geopolitical")
        if any(w in text for w in ["merger","acquisition","ipo","buyout","takeover","spin-off"]):
            topics.append("corporate_action")
        if any(w in text for w in ["crypto","bitcoin","ethereum","blockchain","defi","nft"]):
            topics.append("crypto")
        if any(w in text for w in ["oil","gold","commodity","wheat","corn","copper","energy"]):
            topics.append("commodities")
        if any(w in text for w in ["nse","safaricom","equity bank","kcb","nairobi","kenya","kra","cbk"]):
            topics.append("africa_market")
        if not topics:
            topics.append("general")

        # ── EVENT TYPE ────────────────────────────────────────────
        event_type = None
        if "earnings" in topics: event_type = "earnings"
        elif "rates_monetary" in topics: event_type = "central_bank"
        elif "macro" in topics: event_type = "macro_release"
        elif "geopolitical" in topics: event_type = "geopolitical"
        elif "corporate_action" in topics: event_type = "corporate_action"

        # ── ENTITY EXTRACTION ─────────────────────────────────────
        entities     = self._extract_entities(full_text)
        symbols      = self._extract_tickers(full_text)

        # ── MARKET RELEVANCE ──────────────────────────────────────
        relevance = "high" if impact_score > 70 else "medium" if impact_score > 40 else "low"

        # ── SUMMARY ───────────────────────────────────────────────
        summ = f"{label.replace('_',' ').title()} sentiment. Impact: {impact_score:.0f}/100. Topics: {', '.join(topics)}."

        return NewsAnalysis(
            headline         = headline,
            sentiment_score  = round(sentiment_score, 4),
            sentiment_label  = label,
            impact_score     = round(impact_score, 1),
            topics           = topics,
            related_symbols  = symbols,
            key_entities     = entities,
            market_relevance = relevance,
            event_type       = event_type,
            summary          = summ,
        )

    def _extract_entities(self, text: str) -> list:
        entities = []
        # Companies (naive: capitalized multi-word sequences)
        companies = re.findall(r'\b[A-Z][a-z]+ (?:[A-Z][a-z]+ )*(?:Inc\.|Corp\.|Ltd\.|Group|Bank|Fund)\b', text)
        for c in companies[:5]:
            entities.append({"type": "company", "value": c})

        # Countries
        country_patterns = ["United States","China","Japan","Germany","United Kingdom",
                             "Kenya","Nigeria","South Africa","India","Europe","Asia"]
        for c in country_patterns:
            if c.lower() in text.lower():
                entities.append({"type": "country", "value": c})

        # Currency mentions
        currencies = re.findall(r'\b(USD|EUR|GBP|JPY|KES|NGN|ZAR|CHF|AUD|CAD)\b', text)
        for curr in set(currencies):
            entities.append({"type": "currency", "value": curr})

        return entities[:10]

    def _extract_tickers(self, text: str) -> list:
        # Dollar-sign tickers: $AAPL
        dollar_tickers = re.findall(r'\$([A-Z]{1,5})\b', text)
        # Parenthetical: (AAPL) or (SAFCOM)
        paren_tickers  = re.findall(r'\(([A-Z]{2,6})\)', text)
        # Standalone known tickers
        known_common = {"AAPL","MSFT","GOOGL","AMZN","TSLA","META","NVDA","JPM","GS",
                        "BTC","ETH","EURUSD","GBPUSD","USDJPY","XAUUSD","SAFCOM","EQTY","KCB"}
        standalone   = [w for w in text.split() if w in known_common]

        seen = set()
        result = []
        for t in dollar_tickers + paren_tickers + standalone:
            if t not in seen:
                seen.add(t)
                result.append(t)
        return result[:10]
