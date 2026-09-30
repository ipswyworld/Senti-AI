"""
Statutory-deduction cross-engine equivalence check: NSSF, SHIF (with its KES 300 minimum) and Housing Levy.
(Originally NSSF only; SHIF and the levy were added when the Rust engine was found to lack the SHIF minimum.)

NSSF cross-engine equivalence check.

Multi-persona audit (verified live 2026-08-12): the Rust fee/ engine
(used by chat) and the Python fee_engine (used by the REST calculator)
independently hardcoded two DIFFERENT NSSF tier schedules - same
product, two different statutory answers for the same salary depending
on which surface a customer hit (1,080 vs 2,160 for a KES 100,000
salary). Fixed by aligning both to the same Feb-2024 NSSF Act 2013
phase (7,000/36,000 @ 6%), but Rust and Python don't share a config
loader, so the two copies (fee/jurisdictions/kenya/rules_2025.json and
models/senti_ml/tools/formulas/ke_tax_kra.py) can silently drift again
if only one is edited in the future.

This script re-derives the NSSF calculation from the JSON file Rust
actually reads at runtime (not a third hardcoded copy) and compares it
against the Python engine's real output for the same salaries - so it
fails loudly the next time someone changes one without the other,
instead of shipping a second silent divergence.

Run:  python tests/regression/nssf_cross_engine_check.py
"""
import json
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
RULES_JSON = REPO_ROOT / "fee" / "jurisdictions" / "kenya" / "rules_2025.json"

TOOLS = REPO_ROOT / "models" / "senti_ml" / "tools"
sys.path.insert(0, str(TOOLS))
from formulas.ke_tax_kra import calc_nssf_tier_1_and_2, calc_shif_deduction, calc_housing_levy  # noqa: E402


def nssf_from_rust_jurisdiction_json(gross_salary: float) -> float:
    """Same tiered-deduction algorithm as fee/formulas/payroll/nssf.rs's
    compute(), applied to the exact tiers Rust reads from rules_2025.json -
    not a re-hardcoded guess at what Rust does."""
    rules = json.loads(RULES_JSON.read_text())
    tiers = rules["rules"]["nssf_tiers"]

    total = 0.0
    remaining = gross_salary
    for tier in tiers:
        if remaining <= 0.0:
            break
        tier_size = tier["to"] - tier["from"]
        taxable = min(remaining, tier_size)
        total += taxable * tier["employee_rate"]
        remaining -= taxable

    return round(total, 2)


def shif_from_rust_jurisdiction_json(gross_salary: float) -> float:
    """Same rule as fee/formulas/payroll/sha.rs: max(gross * sha_rate, sha_minimum), from the JSON Rust reads."""
    rules = json.loads(RULES_JSON.read_text())["rules"]
    return round(max(gross_salary * rules["sha_rate"], rules.get("sha_minimum", 0.0)), 2)


def housing_levy_from_rust_jurisdiction_json(gross_salary: float) -> float:
    rules = json.loads(RULES_JSON.read_text())["rules"]
    return round(gross_salary * rules["housing_levy_rate"], 2)


def check_shif_and_levy() -> list:
    problems = []
    for salary in [1000, 5000, 10900, 11000, 50000, 250000]:      # 10,909.09 is where the KES 300 floor stops binding
        rust_shif = shif_from_rust_jurisdiction_json(salary)
        py_shif = round(calc_shif_deduction(salary)["shif_deduction"], 2)
        if rust_shif != py_shif:
            problems.append(f"SHIF salary={salary}: rust/jurisdiction-json={rust_shif} != python/ke_tax_kra={py_shif}")
        rust_levy = housing_levy_from_rust_jurisdiction_json(salary)
        py_levy = round(calc_housing_levy(salary)["employee_deduction"], 2)
        if rust_levy != py_levy:
            problems.append(f"Housing levy salary={salary}: rust={rust_levy} != python={py_levy}")
    return problems


def main() -> int:
    salaries = [3000, 7000, 18000, 36000, 50000, 100000, 250000]
    failures = []

    for salary in salaries:
        rust_side = nssf_from_rust_jurisdiction_json(salary)
        python_side = round(calc_nssf_tier_1_and_2(salary)["total_employee_deduction"], 2)
        if rust_side != python_side:
            failures.append((salary, rust_side, python_side))

    other = check_shif_and_levy()
    if other:
        print("SHIF / HOUSING LEVY CROSS-ENGINE DIVERGENCE DETECTED:")
        for line in other:
            print("  " + line)
        return 1

    if failures:
        print("NSSF CROSS-ENGINE DIVERGENCE DETECTED:")
        for salary, rust_side, python_side in failures:
            print(f"  salary={salary}: rust/jurisdiction-json={rust_side} != python/ke_tax_kra={python_side}")
        print("\nfee/jurisdictions/kenya/rules_2025.json and "
              "models/senti_ml/tools/formulas/ke_tax_kra.py have drifted apart again. "
              "Update both together.")
        return 1

    print(f"OK: NSSF agrees across both engines for {len(salaries)} salaries; SHIF (with KES 300 minimum) and housing levy agree for 6 more.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
