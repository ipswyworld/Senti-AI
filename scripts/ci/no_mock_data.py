#!/usr/bin/env python3
"""Fail if fabricated-data modules creep back into the frontends (audit A-17, MASTER_WORK_QUEUE.md).

The changelog records the same failure three times: a screen turned out to be 100% mock data
(mobile personal never committed, mobile business reports fabricated, approvals never surfaced), and
nothing mechanical stopped it recurring. Orphaned `mockData.js` files were the seed each time.

Rules, deliberately narrow so they do not cry wolf:
  1. No file under an app's src/ may be NAMED mock* / *mock* / fixture-of-fake-data style
     (mockData.js, mocks.ts, useMockStore.tsx, ...). Test folders are exempt.
  2. No source file may IMPORT a module whose path contains "mock" (outside test folders).

Comments that merely mention the word are fine (several honestly document past removals).

Usage: python scripts/ci/no_mock_data.py            (exit 1 with a list on violation)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APP_ROOTS = [ROOT / "apps" / "web", ROOT / "apps" / "mobile", ROOT / "senti_control_centre", ROOT / "ui"]
SOURCE_EXT = {".js", ".jsx", ".ts", ".tsx"}
SKIP_PARTS = {"node_modules", "dist", "build", ".expo", "android", "ios", "__tests__", "__mocks__", "tests", "test", "jest", "e2e", "coverage"}
IMPORT = re.compile(r"""(?:from\s+|import\s*\(\s*|require\s*\(\s*)['"]([^'"]*mock[^'"]*)['"]""", re.I)


def skipped(path: Path) -> bool:
    return any(part in SKIP_PARTS for part in path.parts) or ".test." in path.name or ".spec." in path.name


def main() -> int:
    problems = []
    for base in APP_ROOTS:
        if not base.exists():
            continue
        for p in base.rglob("*"):
            if not p.is_file() or p.suffix not in SOURCE_EXT or skipped(p.relative_to(ROOT)):
                continue
            rel = p.relative_to(ROOT).as_posix()
            if "mock" in p.stem.lower():
                problems.append(f"FILE    {rel}: mock-named source file; move real data behind the API, or rename it if it holds only types/static copy")
                continue
            for m in IMPORT.finditer(p.read_text(encoding="utf-8", errors="ignore")):
                problems.append(f"IMPORT  {rel}: imports '{m.group(1)}'")
    if problems:
        print("Mock-data guard FAILED:")
        for line in problems:
            print("  " + line)
        return 1
    print("Mock-data guard passed: no mock-named source files or mock imports in the frontends.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
