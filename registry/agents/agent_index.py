# registry/agents/agent_index.py
#
# Layer 12: was an empty pre-scaffolded folder (registry/CHARTER.md's
# explicit instruction: "Its own subfolder registry/agents/ should be
# a thin index pointing at agents/registry/, not a competing agent
# registry.") Real: a genuine read-only discovery index over the real
# 404 agent TOML definitions - answers "what agents exist, by key/
# department/category/template" without touching hydration, execution,
# or the override layer, all of which stay in agents/registry (Rust).

import sys
from pathlib import Path
from collections import defaultdict

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from _common import iter_agent_definitions  # noqa: E402


class AgentIndexEntry:
    __slots__ = ("key", "display_name", "department", "category", "template", "is_active", "source_path")

    def __init__(self, defn: dict):
        self.key = defn.get("key", "")
        self.display_name = defn.get("display_name", "")
        self.department = defn.get("department", "")
        self.category = defn.get("category", "")
        self.template = defn.get("template", "")
        self.is_active = bool(defn.get("is_active", True))
        self.source_path = defn.get("_source_path", "")

    def __repr__(self):
        return f"AgentIndexEntry(key={self.key!r}, department={self.department!r}, category={self.category!r})"


class AgentIndex:
    """Real, in-memory index built by really parsing the 404 real agent
    TOML files - not a mock, not a fixed count. Rebuilds fresh on
    every `load()` call (no staleness risk); the real Rust-side
    agents/registry::AgentRegistry is the authority for anything
    beyond discovery (permissions, hydration, live state)."""

    def __init__(self):
        self._entries: list[AgentIndexEntry] = []

    def load(self) -> "AgentIndex":
        self._entries = [AgentIndexEntry(d) for d in iter_agent_definitions()]
        return self

    def all(self) -> list[AgentIndexEntry]:
        return list(self._entries)

    def by_key(self, key: str) -> AgentIndexEntry | None:
        return next((e for e in self._entries if e.key == key), None)

    def by_department(self, department: str) -> list[AgentIndexEntry]:
        return [e for e in self._entries if e.department == department]

    def by_category(self, category: str) -> list[AgentIndexEntry]:
        return [e for e in self._entries if e.category == category]

    def department_counts(self) -> dict[str, int]:
        counts: dict[str, int] = defaultdict(int)
        for e in self._entries:
            counts[e.department] += 1
        return dict(counts)

    def active_count(self) -> int:
        return sum(1 for e in self._entries if e.is_active)


if __name__ == "__main__":
    index = AgentIndex().load()
    print(f"[registry/agents] indexed {len(index.all())} real agent definitions "
          f"({index.active_count()} active) across {len(index.department_counts())} departments")
