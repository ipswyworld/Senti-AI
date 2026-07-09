"""
checkpoints/ - per the brain/shujaa/ architecture: "Persists execution
state, long-running reasoning sessions, workflow checkpoints, recovery
points, and resumable cognitive execution."

Honest scope: no Postgres table for checkpoints was found anywhere in this
session's research (unlike memory_bridge's personal_agent_memory, which
is real and already existed) - a durable, multi-instance-safe checkpoint
store would need a new migration, which wasn't created here rather than
guessed at. What's real below: a pluggable CheckpointStore interface with
two working implementations - InMemoryCheckpointStore (ephemeral, dies
with the process) and FileCheckpointStore (persists to local JSON files,
survives a process restart but is single-machine only, not safe for
multiple concurrent instances writing the same checkpoint_id). Both are
genuinely functional today; a PostgresCheckpointStore is the natural third
implementation once that migration exists.
"""
import json
import time
import uuid
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Optional


class CheckpointError(Exception):
    pass


@dataclass
class Checkpoint:
    checkpoint_id: str
    session_id:    str
    label:         str
    state:         dict
    created_at:    float = field(default_factory=time.time)


class CheckpointStore(ABC):
    @abstractmethod
    def save(self, session_id: str, state: dict, label: str = "") -> Checkpoint: ...

    @abstractmethod
    def load(self, checkpoint_id: str) -> Checkpoint: ...

    @abstractmethod
    def list_for_session(self, session_id: str) -> list[Checkpoint]: ...

    @abstractmethod
    def delete(self, checkpoint_id: str) -> None: ...


class InMemoryCheckpointStore(CheckpointStore):
    def __init__(self):
        self._store: dict[str, Checkpoint] = {}

    def save(self, session_id: str, state: dict, label: str = "") -> Checkpoint:
        cp = Checkpoint(checkpoint_id=str(uuid.uuid4()), session_id=session_id, label=label, state=state)
        self._store[cp.checkpoint_id] = cp
        return cp

    def load(self, checkpoint_id: str) -> Checkpoint:
        if checkpoint_id not in self._store:
            raise CheckpointError(f"no checkpoint with id '{checkpoint_id}'")
        return self._store[checkpoint_id]

    def list_for_session(self, session_id: str) -> list[Checkpoint]:
        return sorted(
            (cp for cp in self._store.values() if cp.session_id == session_id),
            key=lambda cp: cp.created_at,
        )

    def delete(self, checkpoint_id: str) -> None:
        self._store.pop(checkpoint_id, None)


class FileCheckpointStore(CheckpointStore):
    """One JSON file per checkpoint, named by checkpoint_id, under
    base_dir. Simple, inspectable (a checkpoint can be read/edited by
    hand for debugging), but not concurrency-safe across multiple
    processes writing at once - fine for local dev / single-instance use,
    not a substitute for a real database-backed store in production."""

    def __init__(self, base_dir: str):
        self.base_dir = Path(base_dir)
        self.base_dir.mkdir(parents=True, exist_ok=True)

    def _path(self, checkpoint_id: str) -> Path:
        return self.base_dir / f"{checkpoint_id}.json"

    def save(self, session_id: str, state: dict, label: str = "") -> Checkpoint:
        cp = Checkpoint(checkpoint_id=str(uuid.uuid4()), session_id=session_id, label=label, state=state)
        self._path(cp.checkpoint_id).write_text(
            json.dumps({
                "checkpoint_id": cp.checkpoint_id, "session_id": cp.session_id,
                "label": cp.label, "state": cp.state, "created_at": cp.created_at,
            }, ensure_ascii=False),
            encoding="utf-8",
        )
        return cp

    def load(self, checkpoint_id: str) -> Checkpoint:
        path = self._path(checkpoint_id)
        if not path.exists():
            raise CheckpointError(f"no checkpoint with id '{checkpoint_id}'")
        data = json.loads(path.read_text(encoding="utf-8"))
        return Checkpoint(**data)

    def list_for_session(self, session_id: str) -> list[Checkpoint]:
        results = []
        for path in self.base_dir.glob("*.json"):
            try:
                data = json.loads(path.read_text(encoding="utf-8"))
            except (json.JSONDecodeError, OSError):
                continue
            if data.get("session_id") == session_id:
                results.append(Checkpoint(**data))
        return sorted(results, key=lambda cp: cp.created_at)

    def delete(self, checkpoint_id: str) -> None:
        self._path(checkpoint_id).unlink(missing_ok=True)


# Default store used by the module-level convenience functions below -
# in-memory unless a caller explicitly swaps it, since a file path default
# would silently write to disk without the caller having chosen that.
_default_store: CheckpointStore = InMemoryCheckpointStore()


def set_default_store(store: CheckpointStore) -> None:
    global _default_store
    _default_store = store


def save(session_id: str, state: dict, label: str = "") -> Checkpoint:
    return _default_store.save(session_id, state, label)


def load(checkpoint_id: str) -> Checkpoint:
    return _default_store.load(checkpoint_id)


def list_for_session(session_id: str) -> list[Checkpoint]:
    return _default_store.list_for_session(session_id)


def delete(checkpoint_id: str) -> None:
    _default_store.delete(checkpoint_id)
