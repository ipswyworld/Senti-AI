#!/usr/bin/env python3
"""The fee_engine image can only import what requirements-fee.txt installs.

Dockerfile.fee copies models/senti_ml/tools/formulas/ and installs ONLY requirements-fee.txt (no ML stack).
A module in that package importing e.g. scipy passes every host test (the host has scipy) and then crash-loops
the container, and fee_engine/main.py's fallback import hides the real ModuleNotFoundError. This happened
(derivatives_options.py, `from scipy.stats import norm`). This check fails on any top-level import in the
package or in fee_engine/ that is neither stdlib, a sibling module, nor a pinned requirement.

Only modules reachable from the entry points matter (formulas/registry.py, for one, is never loaded by the
container), so this walks the sibling-import closure from fee_engine/main.py and financial_calculator.py.
Usage: python scripts/ci/check_fee_image_imports.py   (exit 1 on an unpinned third-party import)
"""
import ast
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SENTI = ROOT / "models" / "senti_ml"
PACKAGES = [SENTI / "tools" / "formulas", SENTI / "fee_engine"]

# requirement name -> import name, where they differ
IMPORT_NAME = {"python-dotenv": "dotenv", "uvicorn": "uvicorn", "pyyaml": "yaml"}


def pinned() -> set:
    names = set()
    for line in (SENTI / "requirements-fee.txt").read_text(encoding="utf-8").splitlines():
        m = re.match(r"\s*([A-Za-z0-9_.-]+)", line)
        if m and not line.lstrip().startswith("#"):
            n = m.group(1).lower()
            names.add(IMPORT_NAME.get(n, n.replace("-", "_")))
    return names


def top_level_imports(path: Path):
    """Imports executed at module load (not inside functions, where a lazy import is the module's own risk)."""
    tree = ast.parse(path.read_text(encoding="utf-8"))
    for node in tree.body:
        for n in ast.walk(node) if isinstance(node, (ast.Try, ast.If)) else [node]:
            if isinstance(n, ast.Import):
                for a in n.names:
                    yield n.lineno, a.name.split(".")[0]
            elif isinstance(n, ast.ImportFrom) and n.level == 0 and n.module:
                yield n.lineno, n.module.split(".")[0]
            elif isinstance(n, ast.ImportFrom) and n.level == 1:
                # `from . import x` and `from .x import y` are siblings inside the package
                if n.module:
                    yield n.lineno, n.module.split(".")[0]
                else:
                    for a in n.names:
                        yield n.lineno, a.name


def main() -> int:
    ok_names = pinned() | set(sys.stdlib_module_names)
    formulas, fee = PACKAGES
    by_stem = {p.stem: p for pkg in PACKAGES for p in pkg.glob("*.py")}
    todo = [fee / "main.py", formulas / "financial_calculator.py"]
    seen, problems = set(), []
    while todo:
        f = todo.pop()
        if f in seen:
            continue
        seen.add(f)
        for line, name in top_level_imports(f):
            if name in by_stem:
                todo.append(by_stem[name])
            elif name not in ok_names and name not in {"senti_ml", "formulas", "fee_engine", "core_formulas"}:
                problems.append(f"{f.relative_to(ROOT)}:{line} imports '{name}', which requirements-fee.txt does not install")
    if problems:
        print("Fee-image import check FAILED (the container would crash-loop):")
        print(chr(10).join("  " + p for p in problems))
        return 1
    print(f"Fee-image import check passed: {len(seen)} modules reachable from the entry points import only stdlib, siblings, or the {len(pinned())} pinned requirements.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
