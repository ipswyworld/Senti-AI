"""
Statutory-deduction cross-engine equivalence check: NSSF, SHIF (with its KES 300 minimum) and Housing Levy, for
every Kenya rule version.

History: the Rust fee/ engine (chat) and the Python fee_engine (REST calculator) once hardcoded two different NSSF
schedules (1,080 vs 2,160 on a KES 100,000 salary). Both now read the same rule files
(fee/jurisdictions/kenya/rules_*.json), so the limits cannot drift; this script checks the two ALGORITHMS still
agree. It re-applies the Rust algorithm (fee/formulas/payroll/{nssf,sha}.rs, read not executed) to each version and
compares it with ke_tax_kra.py on a date inside that version.

Run:  python tests/regression/nssf_cross_engine_check.py
"""
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "models" / "senti_ml" / "tools"))
from formulas.ke_tax_kra import (  # noqa: E402
    RuleNotApplicableError, calc_housing_levy, calc_nssf_tier_1_and_2, calc_shif_deduction)
from formulas.rule_versions import rule_versions  # noqa: E402


def rust_nssf(rules: dict, gross: float) -> float:
    total, remaining = 0.0, gross
    for tier in rules["nssf_tiers"]:
        if remaining <= 0.0:
            break
        taxable = min(remaining, tier["to"] - tier["from"])
        total += taxable * tier["employee_rate"]
        remaining -= taxable
    return round(total, 2)


def check_version(pack: dict) -> list:
    problems, rules, on, v = [], pack["rules"], pack["_valid_from"], pack["version"]
    lel, uel = rules["nssf_tiers"][0]["to"], rules["nssf_tiers"][-1]["to"]
    for salary in [3000, lel - 1, lel, lel + 1, 18000, uel - 1, uel, uel + 1, 50000, 100000, 250000]:
        rust = rust_nssf(rules, salary)
        py = round(calc_nssf_tier_1_and_2(salary, as_of=on)["total_employee_deduction"], 2)
        if rust != py:
            problems.append(f"[{v}] NSSF salary={salary}: rust={rust} != python={py}")
    for salary in [1000, 5000, 10900, 11000, 50000, 250000]:   # 10,909.09 is where the KES 300 floor stops binding
        if rules["sha_rate"] > 0:
            rust_shif = round(max(salary * rules["sha_rate"], rules["sha_minimum"]), 2)
            py_shif = round(calc_shif_deduction(salary, as_of=on)["shif_deduction"], 2)
            if rust_shif != py_shif:
                problems.append(f"[{v}] SHIF salary={salary}: rust={rust_shif} != python={py_shif}")
        else:
            try:
                calc_shif_deduction(salary, as_of=on)
                problems.append(f"[{v}] SHIF salary={salary}: python answered although SHIF did not apply yet")
            except RuleNotApplicableError:
                pass
        rust_levy = round(salary * rules["housing_levy_rate"], 2)
        py_levy = round(calc_housing_levy(salary, as_of=on)["employee_deduction"], 2)
        if rust_levy != py_levy:
            problems.append(f"[{v}] Housing levy salary={salary}: rust={rust_levy} != python={py_levy}")
    return problems


def main() -> int:
    versions = rule_versions("kenya")
    problems = [p for pack in versions for p in check_version(pack)]
    if problems:
        print("NSSF / SHIF / HOUSING LEVY CROSS-ENGINE DIVERGENCE DETECTED:")
        for line in problems:
            print("  " + line)
        print("\nThe Rust formulas (fee/formulas/payroll) and models/senti_ml/tools/formulas/ke_tax_kra.py compute "
              "differently from the same rule files. Update both together.")
        return 1
    print(f"OK: NSSF (11 salaries incl. both limits), SHIF (6 salaries, refused before 1 Oct 2024) and housing levy "
          f"agree across both engines for all {len(versions)} Kenya rule versions.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
