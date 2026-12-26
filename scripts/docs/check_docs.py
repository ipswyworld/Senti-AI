#!/usr/bin/env python3
"""Documentation freshness: relative links that lead nowhere, and docs not touched for a long time.

    python scripts/docs/check_docs.py [--stale-days 180] [--strict]

Looks at tracked .md files under docs/ and at the repository root. --strict exits 1 on a broken link (stale docs are
only listed: old is not wrong).
"""
import argparse
import re
import subprocess
import sys
import time
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]
LINK = re.compile(r"!?\[[^\]\n]*\]\(<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\)")
FENCE = re.compile(r"^(```|~~~).*?^\1", re.S | re.M)


def broken_links(doc: Path, text: str) -> list[str]:
    bad = []
    for target in LINK.findall(re.sub(r"`[^`\n]*`", "", FENCE.sub("", text))):
        if re.match(r"[a-z][a-z0-9+.-]*:", target, re.I) or target.startswith("#"):
            continue
        path = re.sub(r":\d+$", "", unquote(target.split("#", 1)[0]))
        base = ROOT if path.startswith("/") else doc.parent
        if path and not (base / path.lstrip("/")).exists():
            bad.append(target)
    return bad


def last_changes() -> dict[str, int]:
    """Newest commit time per file, from one walk of the history."""
    log = subprocess.run(["git", "log", "--format=@%ct", "--name-only", "--", "docs", "*.md"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout
    out: dict[str, int] = {}
    when = 0
    for line in log.splitlines():
        if line.startswith("@"):
            when = int(line[1:])
        elif line:
            out.setdefault(line, when)
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stale-days", type=int, default=180)
    ap.add_argument("--strict", action="store_true")
    args = ap.parse_args()
    files = subprocess.run(["git", "ls-files", "-z", "docs/*.md", ":(glob)*.md"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout.split("\0")
    changed, broken, stale = last_changes(), 0, []
    for name in filter(None, files):
        path = ROOT / name
        if not path.exists():
            continue
        for target in broken_links(path, path.read_text(encoding="utf-8", errors="replace")):
            print(f"broken link  {name} -> {target}")
            broken += 1
        age = (time.time() - changed.get(name, time.time())) / 86400
        if age > args.stale_days:
            stale.append((int(age), name))
    for age, name in sorted(stale, reverse=True):
        print(f"stale        {name} ({age} days)")
    print(f"{broken} broken link(s), {len(stale)} doc(s) older than {args.stale_days} days")
    return 1 if args.strict and broken else 0


if __name__ == "__main__":
    sys.exit(main())
