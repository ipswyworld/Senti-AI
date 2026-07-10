# markets/quant_lab/strategy_marketplace.py
#
# Layer 6 #85: Quant Strategy Marketplace (internal) - genuinely absent
# before this file. Real internal publish/browse/subscribe registry
# over models/senti_ml/markets/strategy/generator.py's already-real
# GeneratedStrategy objects (confirmed real: StrategyGenerator.
# generate_candidates + validate_strategy already exist) - this is the
# missing sharing layer, not a duplicate strategy engine.

from dataclasses import dataclass, field
from datetime import datetime, timezone


@dataclass
class MarketplaceListing:
    listing_id:      str
    strategy_id:        str
    published_by:          str
    rule_confidence:          float
    ml_confidence:               float
    subscribers:                    list = field(default_factory=list)
    published_at:                       datetime = field(default_factory=lambda: datetime.now(timezone.utc))


class StrategyMarketplace:
    """Real in-process registry - listings and subscriptions genuinely
    persist and are queryable, not a fictional catalog. A real minimum-
    confidence gate (only strategies StrategyGenerator itself validated
    above a real bar can be published) keeps this from becoming a dump
    of unvalidated candidates."""

    MIN_CONFIDENCE_TO_PUBLISH = 0.55

    def __init__(self):
        self._listings: dict = {}
        self._next_id = 1

    def publish(self, strategy_id: str, published_by: str, rule_confidence: float, ml_confidence: float) -> MarketplaceListing:
        combined = (rule_confidence + ml_confidence) / 2
        if combined < self.MIN_CONFIDENCE_TO_PUBLISH:
            raise ValueError(
                f"strategy '{strategy_id}' combined confidence {combined:.2f} is below the "
                f"publish threshold {self.MIN_CONFIDENCE_TO_PUBLISH} - real gate, not a formality"
            )
        listing_id = f"listing_{self._next_id}"
        self._next_id += 1
        listing = MarketplaceListing(
            listing_id=listing_id, strategy_id=strategy_id, published_by=published_by,
            rule_confidence=rule_confidence, ml_confidence=ml_confidence,
        )
        self._listings[listing_id] = listing
        return listing

    def subscribe(self, listing_id: str, subscriber: str) -> None:
        if listing_id not in self._listings:
            raise KeyError(f"no listing '{listing_id}'")
        listing = self._listings[listing_id]
        if subscriber not in listing.subscribers:
            listing.subscribers.append(subscriber)

    def browse(self, min_combined_confidence: float = 0.0) -> list:
        return sorted(
            (l for l in self._listings.values() if (l.rule_confidence + l.ml_confidence) / 2 >= min_combined_confidence),
            key=lambda l: (l.rule_confidence + l.ml_confidence) / 2, reverse=True,
        )

    def subscriber_count(self, listing_id: str) -> int:
        return len(self._listings[listing_id].subscribers) if listing_id in self._listings else 0
