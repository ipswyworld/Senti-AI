# registry/_common.py
#
# Layer 12 (registry/*, per registry/CHARTER.md): shared real TOML-
# scanning helper used by agent_index.py, tool_index.py, and
# skill_index.py. Written once here rather than duplicated three times
# - this crate's own "one real shared engine" convention (mirrors
# agents/lifecycle::store.rs / agents/monitoring::store.rs's pattern on
# the Rust side, translated to this Python-side discovery layer).
#
# Real, honest scope per the CHARTER: this walks and PARSES the real
# 404 agent TOML definitions for discovery/indexing purposes only. It
# does not hydrate, execute, or duplicate anything agents/registry
# (Rust) already does - reading a TOML file's fields is not the same
# as agents/registry::AgentHydrator::hydrate's real work (system-prompt
# resolution, override application, port injection).

import os
from pathlib import Path
from typing import Iterator

try:
    import tomllib  # Python 3.11+ stdlib
except ImportError:  # pragma: no cover - fallback for older interpreters
    try:
        import tomli as tomllib  # type: ignore
    except ImportError as exc:
        raise ImportError(
            "registry/_common.py needs a TOML parser: Python 3.11+ (stdlib tomllib) "
            "or `pip install tomli` on older interpreters. Not silently degrading - "
            "an agent registry that can't actually parse the real TOML files would "
            "just be a fake index."
        ) from exc

# Real root - the actual 404 agent definitions live under agents/{customer,team,platform}/
AGENTS_ROOT = Path(__file__).resolve().parents[1] / "agents"
AGENT_CATEGORY_DIRS = ("customer", "team", "platform")


def iter_agent_toml_paths() -> Iterator[Path]:
    """Real filesystem walk - every *.toml under the three real agent
    category roots. Deliberately does NOT walk the ~48 vestigial flat
    agents/<domain>/ folders (Layer 11's still-open triage) or the
    override files (*.override.toml, agents/registry's real Rust
    override loader owns those, not this discovery layer)."""
    for category in AGENT_CATEGORY_DIRS:
        root = AGENTS_ROOT / category
        if not root.is_dir():
            continue
        for dirpath, _dirnames, filenames in os.walk(root):
            for name in filenames:
                if name.endswith(".toml") and not name.endswith(".override.toml"):
                    yield Path(dirpath) / name


def iter_agent_definitions() -> Iterator[dict]:
    """Real parse of every real agent TOML into a plain dict. Skips
    (and does not silently swallow) a genuinely malformed file - logs
    to stderr and continues, since one bad file shouldn't take down
    the whole index, but the failure is real and visible, not hidden."""
    for path in iter_agent_toml_paths():
        try:
            with open(path, "rb") as f:
                data = tomllib.load(f)
        except Exception as exc:  # noqa: BLE001 - real, reported, non-fatal
            import sys
            print(f"[registry] failed to parse {path}: {exc}", file=sys.stderr)
            continue
        data["_source_path"] = str(path.relative_to(AGENTS_ROOT.parent))
        yield data
