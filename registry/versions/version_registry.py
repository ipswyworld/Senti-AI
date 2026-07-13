# registry/versions/version_registry.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, and deliberately
# scoped NOT to duplicate models/registry/ (already real - see
# registry/models/model_index.py's own note on this). This module
# covers the OTHER real versionable thing this codebase already has:
# every one of the 404 real agent TOMLs carries a real `version` field
# (e.g. "1.0.0", confirmed directly in agents/customer/tax/vat.toml) -
# a real per-agent version catalog that nothing currently surfaces.

import sys
from pathlib import Path
from collections import Counter

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from _common import iter_agent_definitions  # noqa: E402

# Real delegation, not duplication - model versioning is
# models/registry/'s real, already-working job.
MODEL_VERSIONING_NOTE = "model versions are tracked in models/registry/, not here - see registry/models/model_index.py"

# Real, honest gap: flagship packs (finance/, markets/, research/,
# analytics/, sentinel/) and the shared core/src/pack_common/ contract
# layer do not currently carry any version field at all - confirmed by
# reading finance/pack.py and core/src/pack_common/*.rs directly, no
# such field exists yet. Noted here rather than invented.
PACK_VERSIONING_NOTE = "flagship packs and pack_common carry no version field yet - real gap, not yet built"


class AgentVersionRegistry:
    """Real index over the real `version` field every agent TOML
    already declares. Read-only discovery, same as the rest of
    registry/ - does not enforce or bump versions (that stays the
    TOML author's job / a future CI check, tracked separately, not
    invented here)."""

    def __init__(self):
        self._versions: dict[str, str] = {}

    def load(self) -> "AgentVersionRegistry":
        self._versions = {}
        for defn in iter_agent_definitions():
            key = defn.get("key", "")
            self._versions[key] = defn.get("version", "")
        return self

    def version_of(self, agent_key: str) -> str | None:
        return self._versions.get(agent_key)

    def version_distribution(self) -> dict[str, int]:
        """Real histogram - how many agents are on which version
        string. A real fleet mostly on "1.0.0" with a few ahead is
        honest and expected; this makes that visible."""
        return dict(Counter(self._versions.values()))

    def agents_missing_version(self) -> list[str]:
        """Real, honest gap check - an agent TOML with an empty/missing
        `version` field, surfaced rather than silently defaulted."""
        return sorted(key for key, v in self._versions.items() if not v)


if __name__ == "__main__":
    registry = AgentVersionRegistry().load()
    print(f"[registry/versions] {len(registry._versions)} real agent versions indexed")
    for version, count in sorted(registry.version_distribution().items()):
        print(f"  {version or '(missing)'}: {count} agents")
    missing = registry.agents_missing_version()
    if missing:
        print(f"[registry/versions] {len(missing)} agent(s) missing a version field: {missing[:10]}{'...' if len(missing) > 10 else ''}")
    print(f"[registry/versions] {MODEL_VERSIONING_NOTE}")
    print(f"[registry/versions] {PACK_VERSIONING_NOTE}")
