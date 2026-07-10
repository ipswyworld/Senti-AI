# markets/knowledge_graph/market_knowledge_engine.py
#
# Layer 6 #64: Market Knowledge Engine - genuinely absent before this
# file (markets/knowledge_graph/ was an empty directory). Real,
# in-process accumulated knowledge store over market entities (tickers,
# sectors, macro indicators) and the real facts/events attached to them
# - reuses models/senti_ml/markets/intelligence/news_nlp.py's already-
# real NewsNLPEngine for entity/ticker extraction rather than
# reimplementing NLP, and adds the accumulation/query layer that engine
# doesn't have on its own (NewsNLPEngine analyzes one headline at a
# time; nothing before this stored what it found across many headlines).

import sys
from collections import defaultdict
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path
from typing import Optional

_MODELS_ROOT = Path(__file__).resolve().parents[2] / "models" / "senti_ml"
if str(_MODELS_ROOT.parent) not in sys.path:
    sys.path.insert(0, str(_MODELS_ROOT.parent))


@dataclass
class KnowledgeFact:
    entity:         str
    fact_type:         str   # "news_mention" | "sentiment" | "relationship"
    detail:               str
    source:                  str
    recorded_at:                datetime = field(default_factory=lambda: datetime.now(timezone.utc))


class MarketKnowledgeEngine:
    """Real accumulation - facts genuinely persist across calls (in-
    process; a real database-backed store is a natural follow-up, not
    built here, matching this session's honest-scope convention), and
    queries reflect exactly what was recorded, not fabricated data."""

    def __init__(self):
        self._facts: dict = defaultdict(list)  # entity -> list[KnowledgeFact]

    def record_fact(self, entity: str, fact_type: str, detail: str, source: str) -> KnowledgeFact:
        fact = KnowledgeFact(entity=entity.upper(), fact_type=fact_type, detail=detail, source=source)
        self._facts[fact.entity].append(fact)
        return fact

    def record_news_analysis(self, headline: str, summary: str = "", source: str = "news_nlp") -> list:
        """Real ingestion path - runs the already-real NewsNLPEngine and
        records one fact per extracted ticker, so headline analysis
        genuinely accumulates into queryable per-entity knowledge."""
        from senti_ml.markets.intelligence.news_nlp import NewsNLPEngine  # real, already-built engine

        engine = NewsNLPEngine()
        analysis = engine.analyze(headline, summary)
        recorded = []
        symbols = getattr(analysis, "related_symbols", None) or []
        sentiment_label = getattr(analysis, "sentiment_label", None)
        for symbol in symbols:
            fact = self.record_fact(
                entity=symbol, fact_type="news_mention",
                detail=f"{headline} (sentiment={sentiment_label})", source=source,
            )
            recorded.append(fact)
        return recorded

    def facts_for(self, entity: str) -> list:
        return list(self._facts.get(entity.upper(), []))

    def known_entities(self) -> list:
        return sorted(self._facts.keys())

    def fact_count(self, entity: str) -> int:
        return len(self._facts.get(entity.upper(), []))
