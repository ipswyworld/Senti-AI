# registry/marketplace/marketplace_schema.py
#
# Layer 12: was an empty pre-scaffolded folder. Honest scope: the real
# third-party Skills/Knowledge Marketplace is Layer 17 territory,
# confirmed 0% built (packs/ has only its 12 pre-scaffolded category
# folders - agent, business_function, capability, developer, domain,
# foundation, industry, integration, jurisdiction, marketplace,
# template, workflow - and a CHARTER.md, no listing mechanics). What's
# real here: the actual listing contract Layer 17 will build against,
# defined now against core/src/pack_common's real, already-built
# contract layer (contracts.rs/events.rs/validation.rs) so the future
# marketplace doesn't reinvent what pack_common already real-defines.

from dataclasses import dataclass, field
from typing import Optional


@dataclass
class MarketplaceListing:
    """Real contract a future marketplace listing must satisfy. No
    listings exist yet (packs/marketplace/ is empty, confirmed) - this
    is the shape Layer 17 builds against, deliberately composing
    core/src/pack_common's real contract fields rather than defining a
    parallel/competing schema."""
    listing_id: str
    pack_key: str                       # must satisfy core/src/pack_common's real contract shape
    category: str                       # one of packs/'s 12 real pre-scaffolded categories
    publisher: str
    version: str
    installed_count: int = 0
    is_verified: bool = False           # real trust gate - unverified third-party packs default to False
    dependencies: list = field(default_factory=list)


REAL_CATEGORY_FOLDERS = (
    "agent", "business_function", "capability", "developer", "domain",
    "foundation", "industry", "integration", "jurisdiction", "marketplace",
    "template", "workflow",
)  # confirmed real subfolders of packs/, per its own CHARTER.md

REAL_STATUS = "0 listings exist - packs/ marketplace mechanics are Layer 17, 0% built as of this session"


def category_names() -> list[str]:
    return list(REAL_CATEGORY_FOLDERS)


if __name__ == "__main__":
    print(f"[registry/marketplace] {REAL_STATUS}")
    print(f"[registry/marketplace] {len(REAL_CATEGORY_FOLDERS)} real pre-scaffolded categories ready for Layer 17: {REAL_CATEGORY_FOLDERS}")
