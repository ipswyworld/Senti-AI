#!/usr/bin/env python3
"""Text contrast of every app's colour tokens against WCAG AA (docs/design/DESIGN_LANGUAGE.md).

Reads the tokens from the files the apps use, so changing one below the limit fails here. 4.5:1 is the limit for text.
It checks token pairs, not pages: axe in tests/ui checks rendered pages.

    python scripts/ci/check_contrast.py          # exit 1 if a pair is too low
    python scripts/ci/check_contrast.py --all    # print every pair
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEXT = 4.5

# app: (file, start of the block to read, [(foreground, background), ...])
PAIRS = {
    "personal web, light": ("apps/web/personal/src/index.css", ":root {", [
        ("--color-text", "--color-background"), ("--color-text-muted", "--color-background"),
        ("--color-text-muted", "--color-sidebar"), ("--color-text-faint", "--color-background"),
        ("--color-text-faint", "--color-surface"), ("--color-primary", "--color-background"),
        ("--color-on-primary", "--color-primary"), ("--color-on-primary", "--color-primary-hover")]),
    "personal web, dark": ("apps/web/personal/src/index.css", ":root.dark {", [
        ("--color-text", "--color-background"), ("--color-text-muted", "--color-surface"),
        ("--color-text-faint", "--color-surface"), ("--color-primary", "--color-surface"),
        ("--color-on-primary", "--color-primary"), ("--color-on-primary", "--color-primary-hover")]),
    "business web": ("apps/web/business/tailwind.config.js", "colors:", [
        ("textMain", "background"), ("textMuted", "background"), ("primary", "background"), ("accent", "surface"),
        ("surface", "accent"), ("surface", "primary"), ("surface", "success"), ("warning", "surface"), ("danger", "surface")]),
    "institutional web": ("apps/web/institutional/tailwind.config.js", "colors:", [
        ("textMain", "background"), ("textMuted", "background"), ("textMutedOnDark", "sidebar"),
        ("textMutedOnDark", "primary"), ("gold", "sidebar"), ("sidebar", "gold"), ("warning", "surface"),
        ("safe", "surface"), ("danger", "surface")]),
    "landing": ("apps/web/landing/tailwind.config.js", "colors:", [
        ("ink", "background"), ("inkMuted", "background"), ("inkFaint", "background"), ("inkFaint", "surfaceRaised"),
        ("primary", "background"), ("onPrimary", "primary"), ("primaryDeep", "primaryTint")]),
    "personal mobile": ("apps/mobile/personal/src/theme/colors.ts", "export const colors", [
        ("text", "background"), ("textSecondary", "background"), ("textMuted", "background"), ("muted", "surface"),
        ("primary", "background"), ("textOnPrimary", "primary"), ("textOnPrimary", "gradientEnd"),
        ("textOnPrimary", "warning"), ("success", "surface"), ("error", "surface"), ("tabBarInactive", "surface")]),
    "business mobile": ("apps/mobile/business/src/theme/colors.ts", "export const Colors", [
        ("textPrimary", "background"), ("textSecondary", "background"), ("textMuted", "background"),
        ("textLight", "background"), ("textOnPrimary", "primary"), ("textOnPrimary", "gradientEnd"),
        ("textOnPrimary", "success"), ("warning", "warningLight"), ("danger", "dangerLight"),
        ("success", "successLight"), ("info", "infoLight"), ("tabInactive", "tabBar")]),
}

TOKEN = re.compile(r"""^\s*['"]?([\w-]+)['"]?\s*:\s*['"]?(#[0-9A-Fa-f]{6})\b""", re.M)


def tokens(source: str, start: str) -> dict[str, str]:
    """Colour tokens of the block that begins at `start`, up to its closing brace."""
    begin = source.index(start)
    depth, end = 0, begin
    for end in range(source.index("{", begin), len(source)):
        depth += {"{": 1, "}": -1}.get(source[end], 0)
        if depth == 0:
            break
    return dict(TOKEN.findall(source[begin:end]))


def luminance(colour: str) -> float:
    parts = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    r, g, b = (p / 12.92 if p <= 0.04045 else ((p + 0.055) / 1.055) ** 2.4 for p in parts)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: str, b: str) -> float:
    low, high = sorted((luminance(a), luminance(b)))
    return (high + 0.05) / (low + 0.05)


def main() -> int:
    failed = 0
    for app, (path, start, pairs) in PAIRS.items():
        found = tokens((ROOT / path).read_text(encoding="utf-8"), start)
        for fg, bg in pairs:
            if fg not in found or bg not in found:
                print(f"MISSING {app}: {fg if fg not in found else bg} is not in {path}")
                failed += 1
                continue
            ratio = contrast(found[fg], found[bg])
            if ratio < TEXT:
                failed += 1
            if ratio < TEXT or "--all" in sys.argv:
                print(f"{'LOW ' if ratio < TEXT else 'ok  '} {app}: {fg} {found[fg]} on {bg} {found[bg]} = {ratio:.2f}:1")
    print(f"{failed} problem(s)." if failed else "Every text colour reaches 4.5:1.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
