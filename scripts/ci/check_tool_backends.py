#!/usr/bin/env python3
"""Every tool worker port in the registry must have a real service behind it (MASTER_WORK_QUEUE.md A-47).

core/src/tools/registry.rs routes tool packs to `worker_port`s on localhost. Ports 8303-8307 (document,
banking, insurance, sacco, audit; about 37 tools) have NO service in docker-compose.yml. They only ever
"worked" because a mock worker answered with fabricated data (see A-46), and now fail with connection errors.

This is a RATCHET, not a fix: those five ports are listed below as known debt. The check fails when
  * a NEW tool port appears in the registry with no compose service (a new phantom tool), or
  * a listed port gains a real service (delete it from KNOWN_UNBACKED so the debt shrinks and stays shrunk).

Usage: python scripts/ci/check_tool_backends.py    (exit 1 on a new phantom port or a stale baseline entry)
"""
import re
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]

# Known debt, tracked as A-47. Shrink this set as real workers are built; never add to it.
KNOWN_UNBACKED = {
    8303: "document tools (doc.*)",
    8304: "banking tools (bank.*)",
    8305: "insurance tools",
    8306: "sacco tools (sacco.*)",
    8307: "audit tools (audit.*)",
}


def compose_ports() -> dict:
    compose = yaml.safe_load((ROOT / "docker-compose.yml").read_text(encoding="utf-8"))
    listeners = {}
    for name, svc in (compose.get("services") or {}).items():
        for p in svc.get("ports", []) or []:
            if isinstance(p, dict):
                target = p.get("target")
            else:
                target = str(p).split("/")[0].split(":")[-1]        # "8302:8302", "${X:-8300}:8300", "8300"
            try:
                listeners.setdefault(int(target), []).append(name)
            except (TypeError, ValueError):
                continue
    return listeners


def main() -> int:
    registry = (ROOT / "core" / "src" / "tools" / "registry.rs").read_text(encoding="utf-8")
    used = sorted({int(x) for x in re.findall(r"worker_port:\s*(\d+)", registry)})
    listeners = compose_ports()
    unbacked = {p for p in used if p not in listeners}

    new_phantoms = sorted(unbacked - set(KNOWN_UNBACKED))
    stale = sorted(p for p in KNOWN_UNBACKED if p not in unbacked)
    problems = []
    for p in new_phantoms:
        problems.append(f"NEW phantom tool port {p}: registry.rs routes tools to it but docker-compose.yml has no service on it")
    for p in stale:
        problems.append(f"port {p} ({KNOWN_UNBACKED[p]}) is now backed by a real service or no longer used; remove it from KNOWN_UNBACKED")

    if problems:
        print("Tool-backend check FAILED:")
        for line in problems:
            print("  " + line)
        return 1
    backed = [p for p in used if p in listeners]
    print(f"Tool-backend check passed: {len(backed)} tool ports have a real service "
          f"({', '.join(f'{p}={listeners[p][0]}' for p in backed)}); "
          f"{len(unbacked)} known-unbacked (A-47): {', '.join(map(str, sorted(unbacked)))}. No new phantom ports.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
