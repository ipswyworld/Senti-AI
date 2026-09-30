#!/usr/bin/env python3
"""Generate release notes from commit subjects between two tags (audit item C-4). Stdlib only.

Usage:
    python scripts/release/changelog.py --tag v1.2.3 [--repo-url https://github.com/o/r] [--output notes.md]

Rules (deliberately boring, so the output can be trusted):
  * Every bullet is a real commit subject from `git log`. Nothing is summarised, reworded or invented;
    the only edit is stripping a leading conventional prefix ("fix(api): ") from the text.
  * The range is <previous tag>..<tag>. The previous tag is the highest semver tag lower than this one
    (stable tags only when releasing a stable version). With no previous tag (the first release), the
    range is the whole history reachable from the tag.
  * Merge commits and the deploy bot's "deploy(staging|production): ..." bump commits are skipped.
  * Grouping: Security > Fixed > Added > Changed.
      - conventional types: feat -> Added, fix -> Fixed, security|sec -> Security, and
        refactor|perf|chore|docs|build|ci|style|test|revert|deploy|change -> Changed.
      - a "(security)" scope forces Security.
      - subjects with no conventional prefix are grouped by their first word only when it is
        unambiguous: Fix/Fixes/Fixed -> Fixed; Add/Adds/Added -> Added; Security -> Security.
        Anything else lands in Changed, verbatim.
  * A "!" after the type ("feat!:") marks the bullet BREAKING; it keeps its group.
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
from typing import Iterable, List, Optional, Tuple

SEMVER_TAG = re.compile(r"^v(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$")
CONVENTIONAL = re.compile(r"^(?P<type>[A-Za-z]+)(?:\((?P<scope>[^)]*)\))?(?P<bang>!)?:\s+(?P<text>\S.*)$")

SECTION_ORDER = ("Security", "Fixed", "Added", "Changed")
TYPE_TO_SECTION = {
    "feat": "Added", "feature": "Added",
    "fix": "Fixed", "bugfix": "Fixed",
    "security": "Security", "sec": "Security",
    "refactor": "Changed", "perf": "Changed", "chore": "Changed", "docs": "Changed",
    "build": "Changed", "ci": "Changed", "style": "Changed", "test": "Changed",
    "revert": "Changed", "deploy": "Changed", "change": "Changed",
}
FIRST_WORD_TO_SECTION = {
    "fix": "Fixed", "fixes": "Fixed", "fixed": "Fixed",
    "add": "Added", "adds": "Added", "added": "Added",
    "security": "Security",
}
SKIP_SUBJECT = re.compile(r"^(Merge (branch|pull request|remote-tracking branch)\b|deploy\((staging|production)\):)")


def parse_tag(tag: str):
    """Return (major, minor, patch, prerelease-or-None) or None if not a strict vX.Y.Z[-pre] tag."""
    m = SEMVER_TAG.match(tag)
    if not m:
        return None
    return int(m.group(1)), int(m.group(2)), int(m.group(3)), m.group(4)


def _prerelease_key(pre: Optional[str]):
    # A release sorts above any of its prereleases; numeric identifiers sort below alphanumeric ones.
    if pre is None:
        return (1,)
    parts = []
    for ident in pre.split("."):
        parts.append((0, int(ident), "") if ident.isdigit() else (1, 0, ident))
    return (0, tuple(parts))


def sort_key(tag: str):
    parsed = parse_tag(tag)
    if parsed is None:
        raise ValueError(f"not a semver tag: {tag!r}")
    major, minor, patch, pre = parsed
    return (major, minor, patch, _prerelease_key(pre))


def previous_tag(current: str, tags: Iterable[str]) -> Optional[str]:
    """Highest semver tag strictly lower than `current`; None for the first release.

    Releasing a stable version compares against the previous stable tag only, so a changelog for
    v1.2.0 covers everything since v1.1.0 even if v1.2.0-rc.1 exists. Non-semver tags are ignored.
    """
    cur = parse_tag(current)
    if cur is None:
        raise ValueError(f"not a semver tag: {current!r}")
    stable_only = cur[3] is None
    cur_key = sort_key(current)
    candidates = []
    for t in tags:
        p = parse_tag(t)
        if p is None or t == current:
            continue
        if stable_only and p[3] is not None:
            continue
        if sort_key(t) < cur_key:
            candidates.append(t)
    return max(candidates, key=sort_key) if candidates else None


def classify(subject: str) -> Optional[Tuple[str, str, bool]]:
    """Return (section, text, breaking) for a commit subject, or None if it should be skipped."""
    subject = subject.strip()
    if not subject or SKIP_SUBJECT.match(subject):
        return None
    m = CONVENTIONAL.match(subject)
    if m:
        ctype = m.group("type").lower()
        scope = (m.group("scope") or "").strip().lower()
        if ctype in TYPE_TO_SECTION or scope == "security":
            section = "Security" if scope == "security" else TYPE_TO_SECTION[ctype]
            return section, m.group("text").strip(), bool(m.group("bang"))
        # Looks like "Agent engine: bounded loop": a plain-English subject, not a conventional type.
    first = re.split(r"[\s:]+", subject, maxsplit=1)[0].lower()
    return FIRST_WORD_TO_SECTION.get(first, "Changed"), subject, False


def build_notes(commits: List[Tuple[str, str]], tag: str, prev: Optional[str], repo_url: Optional[str] = None) -> str:
    """commits: (short_hash, subject) pairs. Returns Markdown release notes."""
    grouped = {s: [] for s in SECTION_ORDER}
    for short, subject in commits:
        c = classify(subject)
        if c is None:
            continue
        section, text, breaking = c
        grouped[section].append(f"- {'**BREAKING** ' if breaking else ''}{text} ({short})")
    out = [f"## {tag}", ""]
    if not any(grouped.values()):
        out.append("No user-visible changes recorded in commit subjects.")
        out.append("")
    for section in SECTION_ORDER:
        if grouped[section]:
            out.append(f"### {section}")
            out.extend(grouped[section])
            out.append("")
    if repo_url and prev:
        out.append(f"**Full diff**: {repo_url.rstrip('/')}/compare/{prev}...{tag}")
        out.append("")
    elif prev is None:
        out.append("First tagged release: covers the full history reachable from this tag.")
        out.append("")
    return "\n".join(out).rstrip("\n") + "\n"


def _git(*args: str) -> str:
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True, encoding="utf-8").stdout


def collect_commits(tag: str, prev: Optional[str]) -> List[Tuple[str, str]]:
    rng = f"{prev}..{tag}" if prev else tag
    raw = _git("log", "--no-merges", "--format=%h%x1f%s", rng)
    commits = []
    for line in raw.splitlines():
        if "\x1f" in line:
            short, subject = line.split("\x1f", 1)
            commits.append((short, subject))
    return commits


def main(argv: Optional[List[str]] = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tag", required=True, help="the release tag, e.g. v1.2.3 (must already exist locally)")
    ap.add_argument("--repo-url", help="https://github.com/owner/repo, used for the compare link")
    ap.add_argument("--output", help="write notes here instead of stdout")
    args = ap.parse_args(argv)
    if parse_tag(args.tag) is None:
        print(f"error: {args.tag!r} is not a vMAJOR.MINOR.PATCH[-prerelease] tag", file=sys.stderr)
        return 2
    prev = previous_tag(args.tag, _git("tag", "--list", "v*.*.*").split())
    notes = build_notes(collect_commits(args.tag, prev), args.tag, prev, args.repo_url)
    if args.output:
        with open(args.output, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(notes)
    else:
        sys.stdout.write(notes)
    print(f"previous tag: {prev or '(none, first release)'}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
