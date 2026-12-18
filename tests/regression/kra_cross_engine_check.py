"""
PAYE / VAT / Turnover Tax cross-engine drift check (queue items A-31, A-33), for every Kenya rule version.

Both engines now read the same rule files (fee/jurisdictions/kenya/rules_*.json): Rust compiles them in, Python loads
them through models/senti_ml/tools/formulas/rule_versions.py. So the constants cannot drift any more; what can drift
is the ALGORITHM. This script re-applies the Rust algorithm (fee/formulas/taxation/{paye,vat,tot}.rs, read not
executed) to each version and compares it with the real ke_tax_kra.py output on a date inside that version, over
a grid that includes every PAYE band boundary.

Run:  python tests/regression/kra_cross_engine_check.py
"""
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "models" / "senti_ml" / "tools"))
from formulas import ke_tax_kra  # noqa: E402
from formulas.rule_versions import rule_versions  # noqa: E402


def _r2(x: float) -> float:
    # Rust: (x * 100.0).round() / 100.0 (round half away from zero; values here are non-negative)
    import math
    return math.floor(x * 100.0 + 0.5) / 100.0


def rust_paye(rules: dict, gross: float) -> float:
    """Mirror of PayeFormula::compute (fee/formulas/taxation/paye.rs): deductible contributions first, bands on the
    taxable pay with each band rounded, then personal relief and the housing relief."""
    nssf, rem = 0.0, gross
    for t in rules["nssf_tiers"]:
        if rem <= 0:
            break
        taxable = min(rem, t["to"] - t["from"])
        nssf += taxable * t["employee_rate"]
        rem -= taxable
    nssf = _r2(nssf)
    sha = _r2(max(gross * rules["sha_rate"], rules["sha_minimum"])) if rules["sha_rate"] > 0 else 0.0
    levy = _r2(gross * rules["housing_levy_rate"])
    ded = sum({"nssf": nssf, "shif": sha, "housing_levy": levy}.get(d, 0.0) for d in rules.get("paye_deductions", []))
    taxable_pay = _r2(max(gross - ded, 0.0))
    income_tax, remaining = 0.0, taxable_pay
    for band in rules["paye_bands"]:
        if remaining <= 0.0:
            break
        size = remaining if band["to"] is None else min(float(round(band["to"] - band["from"])), remaining)
        taxable = min(remaining, size)
        income_tax += _r2(taxable * band["rate"])
        remaining -= taxable
    relief = 0.0
    if rules.get("housing_levy_relief_rate", 0) > 0:
        relief = _r2(min(levy * rules["housing_levy_relief_rate"], rules["housing_levy_relief_cap"]))
    return _r2(max(income_tax - rules["personal_relief"] - relief, 0.0))


def check_version(pack: dict) -> list:
    problems, rules, on = [], pack["rules"], pack["_valid_from"]
    v = pack["version"]
    grid = [1, 1000, 23999, 24000, 24001, 24500, 32332, 32333, 32334, 50000, 100000,
            499999, 500000, 500001, 799999, 800000, 800001, 2_000_000, 10_000_000]
    for g in grid:
        rust = rust_paye(rules, g)
        py = round(ke_tax_kra.paye_kenya_2024(g, as_of=on)["net_tax"], 2)
        if abs(rust - py) > 0.05:  # Rust rounds each band and each contribution to 2dp, Python rounds once
            problems.append(f"[{v}] PAYE gross={g}: rust={rust} != python={py}")
    for amount in [100.0, 1000.0, 50000.0, 1_234_567.0]:
        rust_vat = _r2(amount * rules["vat_standard_rate"])
        py = ke_tax_kra.vat_kenya(amount, as_of=on)
        if rust_vat != round(py["vat_collected"], 2) or py["vat_inclusive"] is not False:
            problems.append(f"[{v}] VAT (default, exclusive) amount={amount}: rust={rust_vat} != python={py['vat_collected']}")
        back = ke_tax_kra.vat_kenya(round(amount + rust_vat, 2), vat_inclusive=True, as_of=on)
        if abs(back["revenue_excl_vat"] - amount) > 0.011:
            problems.append(f"[{v}] VAT inclusive round-trip amount={amount}: python={back}")
    # Rust vat.rs with inclusive=true (2026-12-18): net = r2(a / (1 + r)), vat = r2(a - a / (1 + r)), both from the
    # unrounded net. Odd amounts included, because that is where rounding order would show.
    for gross in [116.0, 1160.0, 1161.0, 999.99, 58_000.0, 1_432_097.72]:
        net_raw = gross / (1 + rules["vat_standard_rate"])
        rust_net, rust_vat = _r2(net_raw), _r2(gross - net_raw)
        py = ke_tax_kra.vat_kenya(gross, vat_inclusive=True, as_of=on)
        if (rust_net, rust_vat) != (py["revenue_excl_vat"], py["vat_collected"]):
            problems.append(f"[{v}] VAT inclusive gross={gross}: rust=({rust_net}, {rust_vat}) != "
                            f"python=({py['revenue_excl_vat']}, {py['vat_collected']})")
    lo, hi = rules["tot_band_min"], rules["tot_band_max"]
    for annual in [lo, 1_200_000.0, 12_000_000.0, hi]:
        py = ke_tax_kra.turnover_tax_kenya(annual, as_of=on)
        if not py.get("applicable"):
            problems.append(f"[{v}] TOT annual={annual}: python says not applicable inside the window")
            continue
        if abs(py["annual_tax"] - _r2(annual * rules["tot_rate"])) > 0.011:
            problems.append(f"[{v}] TOT annual={annual}: rust={_r2(annual * rules['tot_rate'])} != python={py['annual_tax']}")
    for outside in [lo - 1, hi + 1]:
        if ke_tax_kra.turnover_tax_kenya(outside, as_of=on).get("applicable"):
            problems.append(f"[{v}] TOT annual={outside}: python applies ToT outside the window")
    return problems


def main() -> int:
    versions = rule_versions("kenya")
    problems = [p for pack in versions for p in check_version(pack)]
    if problems:
        print("KRA CROSS-ENGINE DIVERGENCE DETECTED (PAYE / VAT / TOT):")
        for line in problems:
            print("  " + line)
        print("\nThe Rust formulas (fee/formulas/taxation) and models/senti_ml/tools/formulas/ke_tax_kra.py compute "
              "differently from the same rule files. Update both together.")
        return 1
    print(f"OK: PAYE (19 incomes incl. every band edge), VAT (exclusive default + inclusive round-trip) and TOT "
          f"(rate + KES {versions[-1]['rules']['tot_band_min']:,.0f}-{versions[-1]['rules']['tot_band_max']:,.0f} window) "
          f"agree between the Rust algorithm and ke_tax_kra.py for all {len(versions)} Kenya rule versions.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
