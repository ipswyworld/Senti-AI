#!/usr/bin/env python3
"""Fail unless a release tag matches the repo's declared version (audit item C-4).

Usage: python scripts/release/verify_version.py v2.0.0 [--root .]

Checked sources:
  * root package.json "version"                     (required; the tag must equal it)
  * root Cargo.toml [workspace.package] version     (checked only if declared)

Honest limitation: today the root Cargo.toml is a virtual workspace with NO version key (each crate
carries its own, all 0.1.0), so only package.json is enforced. If a [workspace.package] version is ever
added it is enforced automatically. The script says which sources it actually checked.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path
from typing import List, Optional, Tuple

TAG = re.compile(r"^v(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)(?:\+[0-9A-Za-z.-]+)?$")


def tag_version(tag: str) -> Optional[str]:
    m = TAG.match(tag)
    return m.group(1) if m else None


def declared_versions(root: Path) -> List[Tuple[str, Optional[str]]]:
    """(source, version-or-None) for each source. None means the file has no version declared."""
    found: List[Tuple[str, Optional[str]]] = []
    pkg = root / "package.json"
    found.append(("package.json", json.loads(pkg.read_text(encoding="utf-8")).get("version") if pkg.is_file() else None))
    cargo = root / "Cargo.toml"
    ver = None
    if cargo.is_file():
        data = tomllib.loads(cargo.read_text(encoding="utf-8"))
        ver = (data.get("workspace", {}).get("package", {}) or {}).get("version") or (data.get("package", {}) or {}).get("version")
    found.append(("Cargo.toml", ver))
    return found


def verify(tag: str, root: Path) -> Tuple[bool, List[str]]:
    msgs: List[str] = []
    want = tag_version(tag)
    if want is None:
        return False, [f"FAIL: {tag!r} is not a vMAJOR.MINOR.PATCH[-prerelease] tag"]
    versions = declared_versions(root)
    if dict(versions).get("package.json") is None:
        return False, ["FAIL: package.json has no version, so there is nothing authoritative to compare the tag to"]
    ok = True
    for source, have in versions:
        if have is None:
            msgs.append(f"skip: {source} declares no version")
        elif have == want:
            msgs.append(f"ok:   {source} version {have} matches {tag}")
        else:
            ok = False
            msgs.append(f"FAIL: {source} version is {have} but the tag is {tag} (expected {want})")
    return ok, msgs


def main(argv: Optional[List[str]] = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("tag")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    args = ap.parse_args(argv)
    ok, msgs = verify(args.tag, Path(args.root))
    print("\n".join(msgs))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
