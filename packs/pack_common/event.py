from dataclasses import dataclass, field
from datetime import datetime, timezone
from typing import Optional, Dict, Any
from uuid import uuid4

class PackEventKind:
    INSTALLED = "installed"
    ACTIVATED = "activated"
    DEACTIVATED = "deactivated"
    UNINSTALLED = "uninstalled"
    UPGRADE_STARTED = "upgrade_started"
    UPGRADE_COMPLETED = "upgrade_completed"
    FAILED = "failed"
    CONFIG_UPDATED = "config_updated"
    PUBLISHED = "published"


@dataclass
class PackEvent:
    pack_id: str
    kind: str
    event_id: str = field(default_factory=lambda: str(uuid4()))
    detail: Optional[Dict[str, Any]] = None
    actor: Optional[str] = None
    occurred_at: datetime = field(default_factory=lambda: datetime.now(timezone.utc))

    @classmethod
    def from_dict(cls, data: dict) -> "PackEvent":
        occurred_at = data.get("occurred_at")
        if isinstance(occurred_at, str):
            dt = datetime.fromisoformat(occurred_at)
        else:
            dt = occurred_at or datetime.now(timezone.utc)
        return cls(
            pack_id=data["pack_id"],
            kind=data["kind"],
            event_id=data.get("event_id", str(uuid4())),
            detail=data.get("detail"),
            actor=data.get("actor"),
            occurred_at=dt
        )

    def to_dict(self) -> dict:
        return {
            "event_id": self.event_id,
            "pack_id": self.pack_id,
            "kind": self.kind,
            "detail": self.detail,
            "actor": self.actor,
            "occurred_at": self.occurred_at.isoformat()
        }
