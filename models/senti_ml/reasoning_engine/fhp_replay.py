"""
FHP E7: replay records.

Each rendered (or refused) answer is logged with everything needed to reproduce it exactly: the question frame
(text, date, jurisdiction, language, channel), the full fact handles (values included), the rule versions they were
computed under, the model's template, the caveats, the renderer version and the output. ``record_id`` is the
SHA-256 of the canonical JSON of all of that, so a record that has been altered no longer matches its id, and
:func:`replay` re-renders a record and checks the output is byte-for-byte the same.

Storage here is an append-only JSON-lines file (:class:`ReplayLog`); the record format does not depend on it.
"""
from __future__ import annotations

import hashlib
import json
from dataclasses import asdict, dataclass
from datetime import date, datetime, timezone
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Sequence, Union

from .fact_handle import FactHandle, binding_matches_rules
from .fhp_render import RENDERER_VERSION, Rendered, render
from .result import Refused


@dataclass(frozen=True)
class QuestionFrame:
    text: str
    question_date: date
    jurisdiction: str
    lang: str = "en"
    channel: Optional[str] = None

    def to_dict(self) -> Dict[str, Any]:
        d = asdict(self)
        d["question_date"] = self.question_date.isoformat()
        return d


def _canonical(obj: Any) -> str:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def build_record(frame: QuestionFrame, handles: Iterable[FactHandle], template: str, output: Union[Rendered, Refused],
                 caveats: Sequence[str] = (), max_sms_parts: int = 1) -> Dict[str, Any]:
    hs = sorted(handles, key=lambda h: int(h.id[1:]))
    body = {
        "frame": frame.to_dict(),
        "handles": [h.record() for h in hs],
        "rule_versions": sorted({h.rule for h in hs}),
        # answers that relied on a figure not checked against the statute can be counted from this
        "unverified": sorted({u for h in hs for u in h.unverified}),
        "template": template,
        "caveats": list(caveats),
        "max_sms_parts": max_sms_parts,
        "renderer_version": RENDERER_VERSION,
        "output": output.to_dict(),
    }
    return {**body, "record_id": hashlib.sha256(_canonical(body).encode("utf-8")).hexdigest(),
            "logged_at": datetime.now(timezone.utc).isoformat()}


def record_is_intact(record: Dict[str, Any]) -> bool:
    body = {k: v for k, v in record.items() if k not in ("record_id", "logged_at")}
    return hashlib.sha256(_canonical(body).encode("utf-8")).hexdigest() == record.get("record_id")


def replay(record: Dict[str, Any]) -> Dict[str, Any]:
    """Re-render a record from its own contents and return the output dict."""
    f = record["frame"]
    handles = [FactHandle.from_record(r) for r in record["handles"]]
    out = render(record["template"], handles, question_date=date.fromisoformat(f["question_date"]),
                 jurisdiction=f["jurisdiction"], lang=f["lang"], channel=f["channel"], caveats=record["caveats"],
                 max_sms_parts=record["max_sms_parts"])
    return out.to_dict()


def replays_exactly(record: Dict[str, Any]) -> bool:
    """Intact, same renderer, every handle's rule version still held with the same window, and the re-render is
    byte-for-byte the recorded output."""
    handles = [FactHandle.from_record(r) for r in record["handles"]]
    return (record_is_intact(record) and record["renderer_version"] == RENDERER_VERSION
            and all(binding_matches_rules(h) for h in handles)
            and _canonical(replay(record)) == _canonical(record["output"]))


class ReplayLog:
    """Append-only JSON-lines log of replay records."""

    def __init__(self, path: Union[str, Path]):
        self.path = Path(path)

    def append(self, record: Dict[str, Any]) -> str:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with self.path.open("a", encoding="utf-8", newline="\n") as fh:
            fh.write(_canonical(record) + "\n")
        return record["record_id"]

    def read_all(self) -> List[Dict[str, Any]]:
        if not self.path.exists():
            return []
        return [json.loads(line) for line in self.path.read_text(encoding="utf-8").splitlines() if line.strip()]
