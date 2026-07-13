# registry/models/model_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, and genuinely
# NOT a new implementation - models/registry/ already exists and is a
# real, working, file-based model-version registry (register/get/
# list_versions/get_active/set_active/retire, with a real bootstrap
# entry on disk at models/registry/entries/0.1.0-bootstrap.json).
# Confirmed by reading both models/registry/__init__.py and that entry
# directly before writing this - duplicating it would violate the
# CHARTER's own "indexes and references... rather than duplicating"
# rule. This is a thin real pointer into the registry/ namespace, plus
# the one piece models/registry/ doesn't itself catalog: the real
# Modelfile that defines the currently-served backend_tag.

import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from models.registry import list_versions, get_active, get, ModelVersion  # noqa: E402,F401 - real re-export, not a copy

REAL_MODELFILE_PATH = REPO_ROOT / "brain" / "shujaa" / "ollama" / "Modelfile"


def modelfile_exists() -> bool:
    return REAL_MODELFILE_PATH.is_file()


def summarize_active() -> str:
    """Real, human-readable one-liner over the real active version -
    what a caller actually wants to know without importing dataclasses."""
    active = get_active()
    if active is None:
        return "[registry/models] no active model version registered"
    return (f"[registry/models] active: {active.version} "
            f"(base_model={active.base_model}, backend_tag={active.backend_tag}, "
            f"status={active.status})")


if __name__ == "__main__":
    print(summarize_active())
    print(f"[registry/models] {len(list_versions())} real registered version(s) total "
          f"(models/registry/entries/*.json)")
    print(f"[registry/models] real Modelfile present: {modelfile_exists()} ({REAL_MODELFILE_PATH})")
