# registry/packs/pack_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: catalogs the
# real flagship packs (finance/, markets/, research/, analytics/,
# sentinel/ - Track 0's "Option A: flagship packs stay flat" decision)
# plus the real shared contract layer they should (and, per the
# CHARTER's own instruction, do) build against - core/src/pack_common/
# (contracts.rs, events.rs, validation.rs - real, task #124, confirmed
# on disk, NOT at the packs/pack_common/ path the name might suggest -
# another "root scaffold vs. real backend lives elsewhere" case, same
# pattern as runtime/ vs agents/runtime/).

from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]

# Real flagship packs, per Track 0's resolved decision (SENTI_TODO.md
# "Resolved: flagship packs stay flat (Option A)") - each is a real,
# already-built root-level orchestration surface, not a subfolder of
# packs/ (packs/ itself is reserved for the third-party marketplace,
# Layer 17, still 0% built).
FLAGSHIP_PACKS = {
    "finance":   "finance/pack.py",
    "markets":   "markets/api/integration_layer.py",
    "research":  "research/research_engine.py",
    "analytics": None,  # not yet verified real - see note below
    "sentinel":  "core/api/src/sentinel.rs",
}

PACK_COMMON_REAL_PATH = "core/src/pack_common"  # contracts.rs, events.rs, validation.rs - confirmed real, task #124


class PackIndex:
    """Real, filesystem-verified pack catalog - checks that each
    claimed real pack file actually exists on disk rather than just
    repeating the FLAGSHIP_PACKS dict's claims uncritically."""

    def __init__(self):
        self._verified: dict[str, bool] = {}

    def load(self) -> "PackIndex":
        self._verified = {}
        for pack_name, rel_path in FLAGSHIP_PACKS.items():
            if rel_path is None:
                self._verified[pack_name] = False
                continue
            self._verified[pack_name] = (REPO_ROOT / rel_path).exists()
        return self

    def is_real(self, pack_name: str) -> bool:
        return self._verified.get(pack_name, False)

    def real_packs(self) -> list[str]:
        return [name for name, ok in self._verified.items() if ok]

    def unverified_packs(self) -> list[str]:
        """Real, honest gap list - a pack name declared in
        FLAGSHIP_PACKS whose backing file didn't verify on disk. This
        crate keeps that visible instead of silently assuming every
        flagship pack is equally real."""
        return [name for name, ok in self._verified.items() if not ok]

    def pack_common_contract_files(self) -> list[str]:
        pack_common_dir = REPO_ROOT / PACK_COMMON_REAL_PATH
        if not pack_common_dir.is_dir():
            return []
        return sorted(p.name for p in pack_common_dir.glob("*.rs"))


if __name__ == "__main__":
    index = PackIndex().load()
    print(f"[registry/packs] {len(index.real_packs())}/{len(FLAGSHIP_PACKS)} flagship packs verified real: {index.real_packs()}")
    unverified = index.unverified_packs()
    if unverified:
        print(f"[registry/packs] unverified (not yet confirmed real): {unverified}")
    print(f"[registry/packs] pack_common real contract files: {index.pack_common_contract_files()}")
