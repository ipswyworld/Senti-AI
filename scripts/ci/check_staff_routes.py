#!/usr/bin/env python3
"""Every staff-only route pattern must match a real registered route (MASTER_WORK_QUEUE.md, W21 follow-up).

core/api/src/middleware/staff_routes.rs lists operator routes by METHOD + exact path pattern. A typo, or a
route later renamed, would leave the route silently OPEN to every logged-in customer while the list still
looks complete. This check fails if any entry has no matching `.route(...)` in api/routes.rs.

Also checks the reverse for the routes this list is meant to cover: it prints, for information, how many
registered routes fall under /api/v2/admin/ (gated by prefix) versus the explicit list.

Usage: python scripts/ci/check_staff_routes.py    (exit 1 on a dangling entry)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STAFF_FILE = ROOT / "core" / "api" / "src" / "middleware" / "staff_routes.rs"
ROUTES_FILE = ROOT / "core" / "api" / "src" / "api" / "routes.rs"

ENTRY = re.compile(r'\(\s*"(GET|POST|PUT|DELETE|PATCH)"\s*,\s*"(/[^"]+)"\s*\)')
ROUTE = re.compile(r'\.route\(\s*"([^"]+)"\s*,\s*((?:(?:get|post|put|delete|patch)\([^)]*\)\s*\.?\s*)+)')
METHOD = re.compile(r'(get|post|put|delete|patch)\(')


def main() -> int:
    entries = ENTRY.findall(STAFF_FILE.read_text(encoding="utf-8"))
    # ignore the two example tuples inside the doc comments / tests: only the STAFF_ONLY_ROUTES table counts
    table = STAFF_FILE.read_text(encoding="utf-8")
    start = table.index("const STAFF_ONLY_ROUTES")
    entries = ENTRY.findall(table[start: table.index("];", start)])

    registered = set()
    for path, chain in ROUTE.findall(ROUTES_FILE.read_text(encoding="utf-8")):
        for m in METHOD.finditer(chain):
            registered.add((m.group(1).upper(), path))

    dangling = [(m, p) for m, p in entries if (m, p) not in registered]
    if dangling:
        print("Staff-route check FAILED: these entries match no registered route, so they protect nothing:")
        for m, p in dangling:
            print(f"  {m:6} {p}")
        return 1
    admin = sum(1 for _, p in registered if p.startswith("/api/v2/admin/"))
    print(f"Staff-route check passed: all {len(entries)} explicit operator routes match a registered route "
          f"({admin} more are gated by the /api/v2/admin/ prefix).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
