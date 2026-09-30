#!/usr/bin/env python3
"""Backend line-coverage gate with a checked-in floor and a ratchet (audit A-14). Stdlib only.

The floor lives in scripts/ci/coverage_floor.txt (one number, percent; '#' lines are comments).

    # CI: fail if measured line coverage is below the floor
    python scripts/ci/coverage_ratchet.py check --llvm-cov-json cov.json

    # after a CI run that measured more than the floor: propose the raised floor
    python scripts/ci/coverage_ratchet.py ratchet --llvm-cov-json cov.json          # prints the new floor
    python scripts/ci/coverage_ratchet.py ratchet --llvm-cov-json cov.json --write  # edits the file

Measured value: `totals.lines.percent` of `cargo llvm-cov --json --summary-only` output, or --measured N.

Ratchet rule: new floor = max(current floor, measured - SLACK, rounded down to 0.1). SLACK (1.0 point)
absorbs run-to-run noise so an unrelated PR is not failed by flaky coverage. The floor never goes down
here; lowering it is a deliberate manual edit to coverage_floor.txt and shows up in review.

Nothing in this repo has measured Rust coverage yet: the floor starts at 0, so `check` cannot fail until
someone records the first real CI number and ratchets.
"""
from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path
from typing import List, Optional

FLOOR_FILE = Path(__file__).resolve().parent / "coverage_floor.txt"
SLACK = 1.0


def read_floor(path: Path = FLOOR_FILE) -> float:
    values = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.split("#", 1)[0].strip()
        if line:
            values.append(line)
    if len(values) != 1:
        raise ValueError(f"{path}: expected exactly one number, found {len(values)}")
    floor = float(values[0])
    if not (0.0 <= floor <= 100.0) or math.isnan(floor):
        raise ValueError(f"{path}: floor {floor} is outside 0..100")
    return floor


def measured_from_json(path: Path) -> float:
    data = json.loads(path.read_text(encoding="utf-8"))
    try:
        pct = float(data["data"][0]["totals"]["lines"]["percent"])
    except (KeyError, IndexError, TypeError, ValueError) as exc:
        raise ValueError(f"{path}: no data[0].totals.lines.percent (is this `cargo llvm-cov --json` output?)") from exc
    if not (0.0 <= pct <= 100.0) or math.isnan(pct):
        raise ValueError(f"{path}: implausible coverage {pct}")
    return pct


def next_floor(current: float, measured: float, slack: float = SLACK) -> float:
    candidate = math.floor((measured - slack) * 10) / 10
    return max(current, candidate)


def write_floor(new_floor: float, path: Path = FLOOR_FILE) -> None:
    lines = [ln for ln in path.read_text(encoding="utf-8").splitlines() if ln.strip().startswith("#")]
    lines.append(f"{new_floor:g}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def main(argv: Optional[List[str]] = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=["check", "ratchet"])
    src = ap.add_mutually_exclusive_group(required=True)
    src.add_argument("--llvm-cov-json", type=Path)
    src.add_argument("--measured", type=float)
    ap.add_argument("--floor-file", type=Path, default=FLOOR_FILE)
    ap.add_argument("--write", action="store_true", help="ratchet: edit the floor file")
    args = ap.parse_args(argv)

    try:
        floor = read_floor(args.floor_file)
        measured = args.measured if args.measured is not None else measured_from_json(args.llvm_cov_json)
    except (OSError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    print(f"measured line coverage: {measured:.2f}%   floor: {floor:g}%")
    if args.mode == "check":
        if measured + 1e-9 < floor:
            print(f"FAIL: coverage {measured:.2f}% is below the floor {floor:g}%. Add tests, or (with review) lower {args.floor_file.name}.")
            return 1
        proposed = next_floor(floor, measured)
        if proposed > floor:
            print(f"ok. Ratchet available: floor could rise to {proposed:g}% "
                  f"(python scripts/ci/coverage_ratchet.py ratchet --measured {measured:.2f} --write).")
        else:
            print("ok.")
        return 0

    proposed = next_floor(floor, measured)
    if proposed <= floor:
        print(f"floor stays {floor:g}% (measured - {SLACK:g} slack does not exceed it).")
        return 0
    print(f"new floor: {proposed:g}%")
    if args.write:
        write_floor(proposed, args.floor_file)
        print(f"wrote {args.floor_file}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
