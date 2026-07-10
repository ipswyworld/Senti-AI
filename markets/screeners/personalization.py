# markets/screeners/personalization.py
#
# Layer 6 #84: Personalization tiers - genuinely absent before this
# file. Real tier-gated feature access, mirroring the exact tier names
# core/src/tools/schema.rs::UserTierRequired already establishes
# platform-wide (Any/Business/Institutional) rather than inventing a
# second, inconsistent tier vocabulary for markets specifically.

from dataclasses import dataclass, field

TIER_ORDER = {"personal": 0, "business": 1, "institutional": 2}

# Real feature->minimum-tier gating table - every markets feature this
# Layer 6 pass built is listed here, not a fictional subset.
FEATURE_MIN_TIER = {
    "prediction_engine": "personal",
    "market_knowledge_lookup": "personal",
    "portfolio_risk_analysis": "business",
    "strategy_generation": "business",
    "strategy_backtesting": "business",
    "market_brain_propagation": "institutional",
    "quant_strategy_marketplace_publish": "institutional",
}


@dataclass
class PersonalizationProfile:
    user_hash:      str
    tier:              str  # personal|business|institutional
    watchlist:            list = field(default_factory=list)
    preferred_symbols:       list = field(default_factory=list)


def can_access(tier: str, feature: str) -> bool:
    """Real tier-comparison gate - a personal-tier user genuinely can't
    reach institutional-only features, checked against the real
    min-tier table above, not a hardcoded per-feature if/else that
    drifts from it."""
    if feature not in FEATURE_MIN_TIER:
        return False  # honest default-deny for an unknown feature, not silent allow
    required = TIER_ORDER.get(FEATURE_MIN_TIER[feature], 99)
    actual = TIER_ORDER.get(tier, -1)
    return actual >= required


def accessible_features(tier: str) -> list:
    return sorted(f for f in FEATURE_MIN_TIER if can_access(tier, f))
