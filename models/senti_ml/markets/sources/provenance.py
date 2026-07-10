"""
senti_ml/markets/sources/provenance.py

Provenance/staleness/quality scoring for the Market Data Engine
(SENTI_TODO.md Track 2 [Backend] #14 names this explicitly as one of the
"meta-capabilities - bake into every item from day one"). Every OHLCV/
NewsItem/MacroPoint dataclass in base.py already carries a `source`
field, but nothing before this scored or tracked how fresh/reliable that
source's data actually is for a given fetch - a caller had no way to
distinguish "this price is 2 seconds old from a primary feed" from
"this price is 3 days old from a fallback source" even though both would
carry the same source="yfinance" string.
"""
from dataclasses import dataclass
from datetime import datetime, timezone
from enum import Enum


class QualityTier(str, Enum):
    FRESH      = "fresh"       # within the freshness window for its market's session state
    STALE      = "stale"       # outside the freshness window but not flagged suspect
    SUSPECT    = "suspect"     # failed a sanity check (see check_price_sanity)
    UNKNOWN    = "unknown"     # no timestamp available to assess


# How old data can be before it's considered stale, per source_type -
# a price during active trading hours goes stale fast; a quarterly
# fundamentals figure doesn't, so one blanket threshold would be wrong
# for most of what this module needs to score.
FRESHNESS_WINDOWS_SECONDS: dict[str, int] = {
    "price":       120,          # 2 minutes - live trading data
    "news":        3600,         # 1 hour - news relevance decays but not instantly
    "macro":       86400 * 7,    # 1 week - macro series update infrequently by nature
    "fundamental": 86400 * 90,   # ~1 quarter - matches typical reporting cadence
}

# Source reliability weighting, informed by what source_registry.py
# already treats as primary vs. fallback in its own routing logic
# (yfinance is primary for OHLCV, finnhub is primary for symbol news,
# newsapi is broad/secondary) - not an arbitrary number, it mirrors
# decisions already encoded in that file's own fetch_* methods.
SOURCE_RELIABILITY: dict[str, float] = {
    "yfinance": 0.90,
    "finnhub":  0.85,
    "fred":     0.95,   # official US government macro data
    "newsapi":  0.70,   # broad aggregator, more duplication/noise
    "coingecko": 0.85,
}


@dataclass
class ProvenanceRecord:
    source:          str
    source_type:     str  # price|news|macro|fundamental
    fetched_at:      datetime
    data_timestamp:  datetime | None   # the timestamp ON the data itself, not fetch time
    quality_tier:    QualityTier
    reliability:     float             # 0.0-1.0, from SOURCE_RELIABILITY
    staleness_secs:  float | None
    notes:           list[str]


def score_provenance(
    source: str,
    source_type: str,
    data_timestamp: datetime | None,
    fetched_at: datetime | None = None,
) -> ProvenanceRecord:
    """Score one fetched data point's freshness/reliability. Pure function -
    takes the timestamps a caller already has (from an OHLCV/NewsItem/
    MacroPoint's own `ts`/`published_at` field) rather than re-fetching
    anything, so this can be called cheaply for every data point without
    a second network round-trip."""
    fetched_at = fetched_at or datetime.now(timezone.utc)
    notes: list[str] = []
    reliability = SOURCE_RELIABILITY.get(source, 0.5)
    if source not in SOURCE_RELIABILITY:
        notes.append(f"source '{source}' has no known reliability weighting - defaulted to 0.5")

    if data_timestamp is None:
        return ProvenanceRecord(
            source=source, source_type=source_type, fetched_at=fetched_at,
            data_timestamp=None, quality_tier=QualityTier.UNKNOWN,
            reliability=reliability, staleness_secs=None,
            notes=notes + ["no data timestamp available - cannot assess staleness"],
        )

    if data_timestamp.tzinfo is None:
        data_timestamp = data_timestamp.replace(tzinfo=timezone.utc)
    staleness = (fetched_at - data_timestamp).total_seconds()
    window = FRESHNESS_WINDOWS_SECONDS.get(source_type, 3600)

    if staleness < 0:
        # Data timestamped in the future relative to fetch time - a real
        # sanity-check failure (clock skew, or a vendor bug), not just
        # staleness in the normal sense.
        notes.append(f"data_timestamp is {abs(staleness):.0f}s in the future relative to fetched_at")
        tier = QualityTier.SUSPECT
    elif staleness <= window:
        tier = QualityTier.FRESH
    else:
        tier = QualityTier.STALE
        notes.append(f"data is {staleness:.0f}s old, exceeding the {window}s freshness window for {source_type}")

    return ProvenanceRecord(
        source=source, source_type=source_type, fetched_at=fetched_at,
        data_timestamp=data_timestamp, quality_tier=tier,
        reliability=reliability, staleness_secs=staleness, notes=notes,
    )


def check_price_sanity(price: float, previous_close: float | None = None, max_move_pct: float = 50.0) -> list[str]:
    """Real sanity checks on a price value, independent of timing - a
    non-positive price or an implausible single-tick move against the
    previous close are the two cheapest, highest-signal checks available
    without a full outlier-detection model. Returns a list of problems
    found (empty list = passed every check)."""
    problems: list[str] = []
    if price <= 0:
        problems.append(f"price {price} is not positive")
    if previous_close is not None and previous_close > 0:
        move_pct = abs(price - previous_close) / previous_close * 100
        if move_pct > max_move_pct:
            problems.append(
                f"price {price} is a {move_pct:.1f}% move from previous close {previous_close}, "
                f"exceeding the {max_move_pct}% sanity threshold"
            )
    return problems


def best_source_by_reliability(candidates: list[str]) -> str | None:
    """Given multiple sources that returned data for the same query, pick
    the most reliable one per SOURCE_RELIABILITY - used when
    source_registry.py's fallback logic has more than one real candidate
    to choose from rather than a strict primary/fallback order."""
    if not candidates:
        return None
    return max(candidates, key=lambda s: SOURCE_RELIABILITY.get(s, 0.0))
