"""
models/registry/ - the versioned artifact registry, per ai_lab/CHARTER.md's
own canonical decision: "models/ = versioned artifact registry
(checkpoints, tokenizer, eval reports) - the output of what runs [in
ai_lab/]." This was the piece that didn't exist: ai_lab/ (once populated,
see ai_lab/datasets, ai_lab/synthetic_data, ai_lab/evaluations) produces
training runs and Ollama tags, but nothing recorded which run produced
which tag, what data it was trained from, or what its eval numbers were -
"the current model" was just whatever tag someone remembered to point
ml_workers/ at. This module gives that a real, inspectable record instead.

File-based (one JSON file per version under models/registry/entries/),
deliberately mirroring the pattern brain/shujaa/checkpoints/ already
established for a similar problem (durable state with no dedicated
Postgres table yet) - human-inspectable, no new migration required to
start using it today. A Postgres-backed registry (a real
model_versions table) is the natural next step once training runs are
frequent enough that grepping JSON files gets unwieldy - same caveat
checkpoints/'s FileCheckpointStore carries.

Status is deliberately a 3-state field, not a boolean "is this live":
  candidate - registered, not yet promoted to what ml_workers/ points at
  active    - what MODEL_BACKEND/OLLAMA_MODEL should currently resolve to
  retired   - superseded, kept for the record and for eval comparisons
Only one version should be "active" at a time; set_active() enforces that
by demoting whatever was previously active.
"""
import json
import time
from dataclasses import dataclass, asdict, field
from pathlib import Path
from typing import Optional, Literal

REGISTRY_DIR = Path(__file__).parent / "entries"
REGISTRY_DIR.mkdir(parents=True, exist_ok=True)

Status = Literal["candidate", "active", "retired"]


class RegistryError(Exception):
    pass


@dataclass
class ModelVersion:
    version:      str                     # semver-ish, e.g. "0.1.0-bootstrap"
    base_model:   str                     # e.g. "qwen2.5:7b", or a GGUF checkpoint path
    backend_tag:  str                     # the Ollama tag / serving identifier ml_workers/ would use
    created_at:   float = field(default_factory=time.time)
    dataset_snapshot: Optional[dict] = None   # e.g. a copy of dataset_stats.json at train time
    eval_results:     Optional[dict] = None   # e.g. aggregate_results() output from ai_lab/evaluations
    notes:        str = ""
    status:       Status = "candidate"

    def to_dict(self) -> dict:
        return asdict(self)

    @classmethod
    def from_dict(cls, d: dict) -> "ModelVersion":
        return cls(**d)


def _path(version: str) -> Path:
    # version strings can contain characters that aren't filename-safe (e.g. "/")
    safe = version.replace("/", "_")
    return REGISTRY_DIR / f"{safe}.json"


def register(
    version: str,
    base_model: str,
    backend_tag: str,
    dataset_snapshot: Optional[dict] = None,
    eval_results: Optional[dict] = None,
    notes: str = "",
    status: Status = "candidate",
) -> ModelVersion:
    if _path(version).exists():
        raise RegistryError(f"version '{version}' is already registered - use a new version string")
    mv = ModelVersion(
        version=version, base_model=base_model, backend_tag=backend_tag,
        dataset_snapshot=dataset_snapshot, eval_results=eval_results,
        notes=notes, status=status,
    )
    _path(version).write_text(json.dumps(mv.to_dict(), indent=2, ensure_ascii=False), encoding="utf-8")
    return mv


def get(version: str) -> ModelVersion:
    p = _path(version)
    if not p.exists():
        raise RegistryError(f"no registered version '{version}'")
    return ModelVersion.from_dict(json.loads(p.read_text(encoding="utf-8")))


def list_versions() -> list[ModelVersion]:
    versions = [
        ModelVersion.from_dict(json.loads(p.read_text(encoding="utf-8")))
        for p in REGISTRY_DIR.glob("*.json")
    ]
    return sorted(versions, key=lambda v: v.created_at)


def get_active() -> Optional[ModelVersion]:
    for v in list_versions():
        if v.status == "active":
            return v
    return None


def set_active(version: str) -> ModelVersion:
    """Promotes `version` to active, demoting whatever was previously active
    to retired. Raises if `version` isn't registered - promote by version
    string, not by trusting a caller to have the right object in hand."""
    target = get(version)  # raises RegistryError if missing
    current = get_active()
    if current is not None and current.version != version:
        current.status = "retired"
        _path(current.version).write_text(
            json.dumps(current.to_dict(), indent=2, ensure_ascii=False), encoding="utf-8"
        )
    target.status = "active"
    _path(target.version).write_text(
        json.dumps(target.to_dict(), indent=2, ensure_ascii=False), encoding="utf-8"
    )
    return target


def retire(version: str) -> ModelVersion:
    v = get(version)
    v.status = "retired"
    _path(version).write_text(json.dumps(v.to_dict(), indent=2, ensure_ascii=False), encoding="utf-8")
    return v


def update_eval_results(version: str, eval_results: dict) -> ModelVersion:
    """Attaches/overwrites eval results on an already-registered version -
    the common flow is register() right after an Ollama build, then run
    ai_lab/evaluations against it, then call this with the results."""
    v = get(version)
    v.eval_results = eval_results
    _path(version).write_text(json.dumps(v.to_dict(), indent=2, ensure_ascii=False), encoding="utf-8")
    return v
