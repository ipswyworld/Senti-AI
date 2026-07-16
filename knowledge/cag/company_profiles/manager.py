"""
knowledge/cag/company_profiles/manager.py

Cached company profile metadata manager for Senti CAG.
Implements memory-saving projections, zlib compression for large profiles,
and single-instance storage resolved by multiple identifiers (symbol, name, reg_no).
"""

import zlib
import json
import logging
from dataclasses import dataclass, field, fields, asdict
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional, Set

try:
    from knowledge.cag.ttl_manager import TTLManager
except ImportError:
    from ..ttl_manager import TTLManager

logger = logging.getLogger("senti.knowledge.cag.company_profiles")

# Default TTL: 30 days (profiles change infrequently)
DEFAULT_PROFILE_TTL = 30 * 24 * 3600


@dataclass
class CompanyProfile:
    """Normalized Company Profile model."""
    company_id: str
    symbol: str
    official_name: str
    registration_no: Optional[str] = None
    sector: Optional[str] = None
    industry: Optional[str] = None
    description: Optional[str] = None
    website: Optional[str] = None
    ceo: Optional[str] = None
    founded_year: Optional[int] = None
    headquarters: Optional[str] = None
    employee_count: Optional[int] = None
    market_cap: Optional[float] = None
    is_active: bool = True
    compliance_flags: List[str] = field(default_factory=list)
    tags: List[str] = field(default_factory=list)
    updated_at: str = field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    metadata: Dict[str, Any] = field(default_factory=dict)

    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "CompanyProfile":
        # Handle field filtering for safety/schema upgrades
        valid_keys = {f.name for f in fields(cls)}
        filtered = {k: v for k, v in data.items() if k in valid_keys}
        return cls(**filtered)


class CompanyProfileManager:
    """Manages company profiles in the CAG layer with memory-saving lookups."""

    def __init__(self, ttl_manager: Optional[TTLManager] = None):
        # Use namespace senti:cag:company_profiles
        self.ttl_manager = ttl_manager or TTLManager(namespace="senti:cag:company_profiles")
        self.compress_threshold = 2048  # compress payload if over 2KB

    def _slugify(self, text: str) -> str:
        """Helper to create standardized search key from company name."""
        return "".join(c.lower() for c in text if c.isalnum())

    def _serialize(self, data: Dict[str, Any]) -> Dict[str, Any]:
        """Serializes dictionary, compressing if size exceeds threshold."""
        raw_json = json.dumps(data)
        if len(raw_json) > self.compress_threshold:
            compressed = zlib.compress(raw_json.encode("utf-8"))
            return {"_c": True, "data": compressed.hex()}
        return {"_c": False, "data": data}

    def _deserialize(self, wrapper: Dict[str, Any]) -> Dict[str, Any]:
        """Deserializes wrapper dictionary, checking for compression."""
        if not wrapper:
            return {}
        if wrapper.get("_c", False):
            compressed_data = bytes.fromhex(wrapper["data"])
            decompressed = zlib.decompress(compressed_data).decode("utf-8")
            return json.loads(decompressed)
        return wrapper["data"]

    async def get_profile(self, symbol: str) -> Optional[CompanyProfile]:
        """Fetch the full CompanyProfile by ticker symbol."""
        wrapped = await self.ttl_manager.get(f"profile:{symbol.upper()}")
        if not wrapped:
            return None
        try:
            data = self._deserialize(wrapped)
            return CompanyProfile.from_dict(data)
        except Exception as e:
            logger.error(f"Failed to deserialize profile for symbol {symbol}: {e}")
            return None

    async def get_profile_projection(self, symbol: str, fields: List[str]) -> Optional[Dict[str, Any]]:
        """
        Memory-saving lookup. Deserializes profile and returns only requested fields.
        Avoids loading full object into memory for large profile sets.
        """
        wrapped = await self.ttl_manager.get(f"profile:{symbol.upper()}")
        if not wrapped:
            return None
        try:
            data = self._deserialize(wrapped)
            return {f: data[f] for f in fields if f in data}
        except Exception as e:
            logger.error(f"Failed to project profile for symbol {symbol}: {e}")
            return None

    async def set_profile(self, profile: CompanyProfile, ttl: Optional[int] = DEFAULT_PROFILE_TTL) -> None:
        """
        Cache a company profile. Also registers fast symbol resolution lookups
        by official name and registration number, pointing to the symbol to avoid duplicate data.
        """
        symbol = profile.symbol.upper()
        profile_dict = profile.to_dict()
        wrapped = self._serialize(profile_dict)
        
        # Store main profile
        await self.ttl_manager.set(f"profile:{symbol}", wrapped, ttl)

        # Store aliases / resolving pointers (value is the symbol string, simple small lookup)
        if profile.registration_no:
            await self.ttl_manager.set(f"lookup:reg:{profile.registration_no}", symbol, ttl)
        
        name_slug = self._slugify(profile.official_name)
        if name_slug:
            await self.ttl_manager.set(f"lookup:name:{name_slug}", symbol, ttl)

    async def delete_profile(self, symbol: str) -> bool:
        """Remove a profile and its lookup aliases from the cache."""
        symbol = symbol.upper()
        profile = await self.get_profile(symbol)
        
        deleted = await self.ttl_manager.delete(f"profile:{symbol}")
        if profile:
            if profile.registration_no:
                await self.ttl_manager.delete(f"lookup:reg:{profile.registration_no}")
            name_slug = self._slugify(profile.official_name)
            if name_slug:
                await self.ttl_manager.delete(f"lookup:name:{name_slug}")
        return deleted

    async def resolve_symbol_by_reg_no(self, reg_no: str) -> Optional[str]:
        """Resolves registration number to ticker symbol."""
        return await self.ttl_manager.get(f"lookup:reg:{reg_no}")

    async def resolve_symbol_by_name(self, name: str) -> Optional[str]:
        """Resolves company name to ticker symbol."""
        name_slug = self._slugify(name)
        return await self.ttl_manager.get(f"lookup:name:{name_slug}")

    async def get_profile_by_reg_no(self, reg_no: str) -> Optional[CompanyProfile]:
        """Helper to fetch profile directly by registration number."""
        symbol = await self.resolve_symbol_by_reg_no(reg_no)
        if not symbol:
            return None
        return await self.get_profile(symbol)

    async def get_profile_by_name(self, name: str) -> Optional[CompanyProfile]:
        """Helper to fetch profile directly by company name."""
        symbol = await self.resolve_symbol_by_name(name)
        if not symbol:
            return None
        return await self.get_profile(symbol)
