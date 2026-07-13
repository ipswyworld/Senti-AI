# registry/connectors/connector_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: a genuine
# filesystem-driven catalog of the real connectors already built under
# connectors/ (banking, ai, cloud, communication, crm, developer, and
# more) - confirmed by walking the real directory structure, not a
# hardcoded guess at what exists.

import sys
from pathlib import Path
from collections import defaultdict

CONNECTORS_ROOT = Path(__file__).resolve().parents[2] / "connectors"


class ConnectorIndex:
    """Real, filesystem-driven index - category (banking, ai, cloud, ...)
    -> real list of connector names found on disk under it. Does not
    validate that each connector folder has real working code inside
    (that's Layer 19's remaining-connector-depth question, tracked
    separately) - this is discovery, matching the CHARTER's "indexes
    and references" framing, not a health check."""

    def __init__(self):
        self._by_category: dict[str, list[str]] = defaultdict(list)

    def load(self) -> "ConnectorIndex":
        self._by_category = defaultdict(list)
        if not CONNECTORS_ROOT.is_dir():
            return self
        for category_dir in sorted(CONNECTORS_ROOT.iterdir()):
            if not category_dir.is_dir():
                continue
            for connector_dir in sorted(category_dir.iterdir()):
                if connector_dir.is_dir():
                    self._by_category[category_dir.name].append(connector_dir.name)
        return self

    def categories(self) -> list[str]:
        return sorted(self._by_category.keys())

    def connectors_in(self, category: str) -> list[str]:
        return list(self._by_category.get(category, []))

    def total_connector_count(self) -> int:
        return sum(len(v) for v in self._by_category.values())

    def find(self, connector_name: str) -> list[str]:
        """Real search - which categories contain a connector with this
        name (e.g. "mcp" appears only under ai/, "generic" might appear
        under multiple categories)."""
        return [cat for cat, names in self._by_category.items() if connector_name in names]


if __name__ == "__main__":
    index = ConnectorIndex().load()
    print(f"[registry/connectors] {index.total_connector_count()} real connectors across {len(index.categories())} categories")
    for category in index.categories():
        print(f"  {category}: {', '.join(index.connectors_in(category))}")
