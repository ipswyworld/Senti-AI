"""
knowledge/cag/tax_rules/manager.py

Jurisdictional Tax Rules Cache Manager for Senti CAG.
Caches tax rates, progressive tax brackets, and rules metadata for jurisdictions.
Implements progressive tax bracket calculators directly from cached schema rules
and memory-saving projection lookups.
"""

import logging
from dataclasses import dataclass, field, fields, asdict
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional

try:
    from knowledge.cag.ttl_manager import TTLManager
except ImportError:
    from ..ttl_manager import TTLManager

logger = logging.getLogger("senti.knowledge.cag.tax_rules")

# Default TTL: 24 hours (tax rules don't change daily, but syncing regularly ensures accuracy)
DEFAULT_TAX_TTL = 24 * 3600


@dataclass
class TaxRule:
    """Represents a jurisdictional tax rate/rule definition."""
    jurisdiction: str  # e.g., "KE", "UG", "TZ"
    category: str      # e.g., "VAT", "PAYE", "WHT", "CORP_TAX"
    rates: Dict[str, float]  # e.g., {"standard": 0.16, "reduced": 0.08}
    brackets: List[Dict[str, Any]] = field(default_factory=list)  # e.g., [{"min": 0, "max": 24000, "rate": 0.1}]
    effective_from: str = field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    effective_to: Optional[str] = None
    notes: Optional[str] = None
    last_updated: str = field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    metadata: Dict[str, Any] = field(default_factory=dict)

    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "TaxRule":
        valid_keys = {f.name for f in fields(cls)}
        filtered = {k: v for k, v in data.items() if k in valid_keys}
        return cls(**filtered)


class TaxRulesManager:
    """Manages jurisdictional tax rules in the CAG layer with bracket calculators."""

    def __init__(self, ttl_manager: Optional[TTLManager] = None):
        # Use namespace senti:cag:tax_rules
        self.ttl_manager = ttl_manager or TTLManager(namespace="senti:cag:tax_rules")

    async def get_rule(self, jurisdiction: str, category: str) -> Optional[TaxRule]:
        """Fetch the full tax rule for a jurisdiction and category."""
        juris = jurisdiction.upper()
        cat = category.upper()
        data = await self.ttl_manager.get(f"rule:{juris}:{cat}")
        if not data:
            return None
        try:
            return TaxRule.from_dict(data)
        except Exception as e:
            logger.error(f"Failed to deserialize tax rule for {juris} - {cat}: {e}")
            return None

    async def set_rule(self, rule: TaxRule, ttl: Optional[int] = DEFAULT_TAX_TTL) -> None:
        """Cache a tax rule."""
        juris = rule.jurisdiction.upper()
        cat = rule.category.upper()
        await self.ttl_manager.set(f"rule:{juris}:{cat}", rule.to_dict(), ttl)

    async def delete_rule(self, jurisdiction: str, category: str) -> bool:
        """Remove a tax rule from cache."""
        juris = jurisdiction.upper()
        cat = category.upper()
        return await self.ttl_manager.delete(f"rule:{juris}:{cat}")

    async def get_tax_rate(self, jurisdiction: str, category: str, rate_type: str = "standard") -> Optional[float]:
        """
        Memory-saving lookup. Fetches just the specific tax rate from the rule
        without returning the full rule object.
        """
        juris = jurisdiction.upper()
        cat = category.upper()
        data = await self.ttl_manager.get(f"rule:{juris}:{cat}")
        if not data:
            return None
        try:
            rates = data.get("rates", {})
            return rates.get(rate_type)
        except Exception:
            return None

    async def calculate_tax_from_brackets(self, jurisdiction: str, category: str, taxable_amount: float) -> Optional[float]:
        """
        Algorithmic calculator. Resolves tax brackets from the cache and computes
        progressive tax liability for the given taxable amount.
        Returns total progressive tax computed.
        """
        if taxable_amount <= 0:
            return 0.0

        rule = await self.get_rule(jurisdiction, category)
        if not rule or not rule.brackets:
            logger.warning(f"No brackets found for progressive tax calculation on {jurisdiction}:{category}")
            return None

        # Sort brackets by 'min' to ensure progressive sequence
        sorted_brackets = sorted(rule.brackets, key=lambda x: x.get("min", 0))
        total_tax = 0.0
        remaining_amount = taxable_amount

        for bracket in sorted_brackets:
            b_min = float(bracket.get("min", 0.0))
            b_max = bracket.get("max")
            b_rate = float(bracket.get("rate", 0.0))

            if b_max is None or b_max == "":
                # Top bracket with no upper bound
                taxable_in_band = max(0.0, remaining_amount - b_min) if remaining_amount > b_min else 0.0
                if taxable_in_band > 0:
                    total_tax += taxable_in_band * b_rate
                    remaining_amount -= taxable_in_band
                break
            else:
                b_max = float(b_max)
                # Progressive calculations assess taxable income falling within the band
                band_width = b_max - b_min
                # Amount of income that falls into this bracket
                taxable_in_band = min(max(0.0, taxable_amount - b_min), band_width)
                if taxable_in_band > 0:
                    total_tax += taxable_in_band * b_rate

        return round(total_tax, 2)
