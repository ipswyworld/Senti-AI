#!/usr/bin/env python3
"""F-2: the true formula count, measured from the code rather than estimated.

The audit's figures (~598 tracked, "~484 correct", 283 fake `_ext_N`) were estimates that were never reconciled, and
the placeholder clean-up (F-2b) has since removed 944 registrations. This counts what exists now:

  Rust (fee/formulas): `impl Formula for X` blocks, their metadata ids, which ids engine.rs registers, ids per
                       category, and any `_ext_N` placeholder that has come back.
  Python (models/senti_ml/tools/formulas): public top-level functions per module, and which of them the unified
                       registry (formula_registry.py) exposes by name.
  Tests: how many Rust formula files are exercised by a test (#[test] in the file, or named in fee/tests/).

  python scripts/formulas/formula_census.py            # print the census
  python scripts/formulas/formula_census.py --write    # also write docs/formulas/FORMULA_CENSUS.md
  python scripts/formulas/formula_census.py --check    # exit 1 if a placeholder or unregistered formula appears
"""
import argparse
import ast
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FEE = ROOT / "fee"
PY = ROOT / "models" / "senti_ml" / "tools" / "formulas"
DOC = ROOT / "docs" / "formulas" / "FORMULA_CENSUS.md"

IMPL = re.compile(r"impl\s+Formula\s+for\s+(\w+)")
META_ID = re.compile(r'\bid:\s*"([a-z0-9_]+)"')
PLACEHOLDER = re.compile(r"_ext_\d+\b")


def rust_census():
    engine = (FEE / "src" / "engine.rs").read_text(encoding="utf-8")
    test_text = "\n".join(p.read_text(encoding="utf-8") for p in (FEE / "tests").glob("*.rs"))
    formulas, files_with_formulas, tested_files = [], set(), set()
    for f in sorted((FEE / "formulas").rglob("*.rs")):
        text = f.read_text(encoding="utf-8")
        structs = IMPL.findall(text)
        if not structs:
            continue
        rel = f.relative_to(FEE).as_posix()
        files_with_formulas.add(rel)
        category = f.relative_to(FEE / "formulas").parts[0]
        ids = META_ID.findall(text)
        for i, s in enumerate(structs):
            fid = ids[i] if i < len(ids) else None
            formulas.append({"struct": s, "id": fid, "file": rel, "category": category,
                             "registered": re.search(r"\b" + s + r"\b", engine) is not None})
        if "#[test]" in text or any(re.search(r"\b" + s + r"\b", test_text) for s in structs):
            tested_files.add(rel)
    return formulas, files_with_formulas, tested_files


def python_census():
    modules = {}
    registry_text = (PY / "formula_registry.py").read_text(encoding="utf-8")
    for f in sorted(PY.glob("*.py")):
        if f.name.startswith("_") or f.name in ("formula_registry.py",):
            continue
        try:
            tree = ast.parse(f.read_text(encoding="utf-8"))
        except SyntaxError:
            continue
        fns = [n.name for n in tree.body if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))
               and not n.name.startswith("_")]
        if fns:
            modules[f.name] = {"functions": fns,
                               "exposed": [fn for fn in fns if re.search(r"\b" + re.escape(fn) + r"\b", registry_text)]}
    return modules


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    formulas, files, tested = rust_census()
    ids = [f["id"] for f in formulas if f["id"]]
    dup_ids = sorted(i for i, n in Counter(ids).items() if n > 1)
    unregistered = [f for f in formulas if not f["registered"]]
    placeholders = sorted(i for i in ids if PLACEHOLDER.search(i))
    by_cat = Counter(f["category"] for f in formulas)
    py = python_census()
    py_total = sum(len(m["functions"]) for m in py.values())
    py_exposed = sum(len(m["exposed"]) for m in py.values())

    L = ["# Formula census (F-2)", "",
         "Measured from the code by `scripts/formulas/formula_census.py`; regenerate it with `--write`.", "",
         "| | Count |", "|---|---|",
         f"| Rust formulas (`impl Formula`) | {len(formulas)} |",
         f"| Rust formula ids (distinct) | {len(set(ids))} |",
         f"| Registered in `fee/src/engine.rs` | {len(formulas) - len(unregistered)} |",
         f"| Unregistered | {len(unregistered)} |",
         f"| `_ext_N` placeholders | {len(placeholders)} |",
         f"| Duplicate ids (would panic at registration) | {len(dup_ids)} |",
         f"| Rust files with formulas | {len(files)} |",
         f"| ... of which exercised by a test | {len(tested)} ({100 * len(tested) // max(1, len(files))}%) |",
         f"| Python formula functions (`models/senti_ml/tools/formulas`) | {py_total} |",
         f"| ... named explicitly in `formula_registry.py` (the rest are loaded dynamically by module) | {py_exposed} |",
         "", "## Rust formulas by category", "", "| Category | Formulas |", "|---|---|"]
    L += [f"| {c} | {n} |" for c, n in sorted(by_cat.items())]
    L += ["", "## Rust formula files with no test (F-3 backlog)", ""]
    L += [f"- `fee/{f}`" for f in sorted(files - tested)]
    if unregistered:
        L += ["", "## Unregistered Rust formulas", ""] + [f"- `{f['struct']}` ({f['file']})" for f in unregistered]
    text = "\n".join(L) + "\n"
    print(text)
    if args.write:
        DOC.parent.mkdir(parents=True, exist_ok=True)
        DOC.write_text(text, encoding="utf-8")
        print(f"wrote {DOC.relative_to(ROOT)}")
    if args.check and (placeholders or unregistered or dup_ids):
        print("FORMULA CENSUS FAILED: placeholders, unregistered formulas or duplicate ids are present")
        sys.exit(1)


if __name__ == "__main__":
    main()
