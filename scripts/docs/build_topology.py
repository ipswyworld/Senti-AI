#!/usr/bin/env python3
"""Writes the Control Centre's service map from docker-compose.yml.

    python scripts/docs/build_topology.py           write senti_control_centre/src/data/topology.json
    python scripts/docs/build_topology.py --check   exit 1 if the file is out of date

A service "needs" what it lists in depends_on, plus any other service whose name appears as a host in its environment
(redis://redis:6379). Needs PyYAML. Environment values are never written out: only service names are.
"""
import json
import re
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "docker-compose.yml"
OUT = ROOT / "senti_control_centre" / "src" / "data" / "topology.json"


def host_port(port) -> str:
    """The container port of a compose port entry ("127.0.0.1:5432:5432/tcp", {"target": 80})."""
    if isinstance(port, dict):
        return str(port.get("target", ""))
    return re.sub(r"/\w+$", "", str(port)).rsplit(":", 1)[-1]


def build(compose: dict) -> dict:
    services = compose.get("services") or {}
    out = []
    for name, spec in services.items():
        needs = set(spec.get("depends_on") or [])
        env = spec.get("environment") or {}
        values = env.values() if isinstance(env, dict) else [str(e).split("=", 1)[-1] for e in env]
        text = " ".join(str(v) for v in values if v is not None)
        for other in services:
            if other != name and re.search(rf"(?:^|[/@,\s-]){re.escape(other)}:\d", text):
                needs.add(other)
        out.append({"name": name, "ports": [host_port(p) for p in spec.get("ports") or []], "needs": sorted(needs)})
    return {"source": SOURCE.name, "services": sorted(out, key=lambda s: s["name"])}


def main() -> int:
    text = json.dumps(build(yaml.safe_load(SOURCE.read_text(encoding="utf-8"))), indent=2) + "\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print("topology.json is out of date: run python scripts/docs/build_topology.py")
            return 1
        return 0
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
