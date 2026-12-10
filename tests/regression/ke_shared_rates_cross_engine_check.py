"""
Kenya shared-rate cross-engine check (queue A-30, A-33): every Kenya calculation beyond PAYE/VAT/ToT/NSSF/SHIF/levy
that both engines hold, for every Kenya rule version.

Stamp duty, capital gains tax, corporate tax, withholding by payment type, digital service tax and the VAT
registration threshold used to be literals in the Python engine (and stamp duty also in Rust real_estate). Their
rates now live in fee/jurisdictions/kenya/rules_*.json, read by the Rust engine (JurisdictionRules, the
taxation::kenya_* entry points, stamp_duty_kenya) and by Python (ke_tax_kra, ke_real_estate, ke_business, both
formula_registry copies, registry_fallback). This script re-applies the Rust algorithm (read, not executed) to each
version and compares it with the Python output on a date inside that version. It also checks the Python
registry_fallback Kenya functions, which used to carry their own stale schedules, against the Rust PAYE / ToT / VAT /
NSSF / SHIF / levy algorithms, and that neither engine's source has the old literals back.

Run:  python tests/regression/ke_shared_rates_cross_engine_check.py
"""
import importlib.util
import math
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "models" / "senti_ml" / "tools"))
from formulas import ke_business, ke_real_estate, ke_tax_kra, registry_fallback  # noqa: E402
from formulas.rule_versions import rule_versions, select_pack  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
from kra_cross_engine_check import rust_paye  # noqa: E402

TOL = 0.011   # Rust rounds to 2dp half away from zero, Python's round() is half-even


def _r2(x: float) -> float:
    return math.floor(x * 100.0 + 0.5) / 100.0


# ---- Rust algorithms (fee/jurisdictions/src/lib.rs, fee/formulas/taxation/mod.rs, payroll/{nssf,sha}.rs) ----
def rust_wht_rate(rules: dict, payment_type: str, resident: bool):
    """Mirror of JurisdictionRules::wht_rate."""
    kind = payment_type.strip().lower()
    if resident:
        if kind in ("rent", "commercial_rent") and rules.get("wht_rent_commercial_resident", 0) > 0:
            return rules["wht_rent_commercial_resident"]
        if kind == "residential_rent" and rules.get("rental_income_tax_residential", 0) > 0:
            return rules["rental_income_tax_residential"]
        return rules.get("wht_rates_resident", {}).get(kind)
    if kind.endswith("rent"):
        kind = "rent"
    return rules.get("wht_rates_non_resident", {}).get(kind)


def rust_rate_times(amount: float, rate: float) -> float:          # corporate_income_tax, stamp_duty, DST, WHT
    return _r2(amount * rate)


def rust_cgt(sale: float, cost: float, rate: float) -> float:       # capital_gains_tax
    return _r2(max(sale - cost, 0.0) * rate)


def rust_nssf(rules: dict, gross: float) -> float:
    total, remaining = 0.0, gross
    for t in rules["nssf_tiers"]:
        if remaining <= 0.0:
            break
        taxable = min(remaining, t["to"] - t["from"])
        total += taxable * t["employee_rate"]
        remaining -= taxable
    return round(total, 2)


def _load_registry(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(f"_a30_reg_{name}", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.CombinedFormulaRegistry()


def _close(a: float, b: float) -> bool:
    return abs(a - b) <= TOL


# ---- per-version checks ----
def check_version(pack: dict) -> list:
    problems, rules, on, v = [], pack["rules"], pack["_valid_from"], pack["version"]

    for value in [1_000.0, 2_500_000.0, 10_000_000.0, 123_456_789.0]:
        for urban in (True, False):
            rate = rules["stamp_duty_rate_urban"] if urban else rules["stamp_duty_rate_rural"]
            rust = rust_rate_times(value, rate)
            py = ke_real_estate.calc_stamp_duty(value, is_urban=urban, as_of=on)["duty_payable"]
            if not _close(rust, py):
                problems.append(f"[{v}] stamp duty value={value} urban={urban}: rust={rust} != python={py}")

    for sale, acq, incidental in [(8_000_000.0, 5_000_000.0, 0.0), (8_000_000.0, 5_000_000.0, 250_000.0),
                                  (4_000_000.0, 5_000_000.0, 0.0), (5_000_000.0, 5_000_000.0, 0.0)]:
        rust = rust_cgt(sale, acq + incidental, rules["cgt_rate"])
        py = ke_real_estate.calc_capital_gains_tax_property(sale, acq, incidental, as_of=on)["cgt_payable"]
        if not _close(rust, py):
            problems.append(f"[{v}] CGT sale={sale} cost={acq}+{incidental}: rust={rust} != python={py}")

    for profit in [0.0, 1.0, 1_000_000.0, 987_654_321.0]:
        for resident in (True, False):
            rate = rules["corporate_tax_rate_resident"] if resident else rules["corporate_tax_rate_non_resident"]
            rust = rust_rate_times(profit, rate)
            py = ke_business.calc_corporate_tax(profit, resident=resident, as_of=on)["tax_payable"]
            if not _close(rust, py):
                problems.append(f"[{v}] corporate tax profit={profit} resident={resident}: rust={rust} != python={py}")

    types = sorted(set(rules["wht_rates_resident"]) | set(rules["wht_rates_non_resident"])
                   | {"rent", "commercial_rent", "residential_rent"})
    for resident in (True, False):
        for kind in types + ["bribes"]:
            rate = rust_wht_rate(rules, kind, resident)
            try:
                py = ke_tax_kra.withholding_tax_kenya(100_000.0, kind, as_of=on, resident=resident)["wht_amount"]
            except ValueError:
                py = None
            if rate is None:
                if py is not None:
                    problems.append(f"[{v}] WHT {kind} resident={resident}: rust refuses, python withheld {py}")
                continue
            if py is None or not _close(rust_rate_times(100_000.0, rate), py):
                problems.append(f"[{v}] WHT {kind} resident={resident}: rust={rust_rate_times(100_000.0, rate)} != python={py}")
            fb = registry_fallback.withholding_tax(100_000.0, kind, resident, as_of=on)["withholding_tax"]
            if not _close(rust_rate_times(100_000.0, rate), fb):
                problems.append(f"[{v}] registry_fallback WHT {kind} resident={resident}: rust={rate * 100_000} != {fb}")

    threshold = rules["vat_registration_threshold"]
    for monthly in [threshold / 12 - 1, threshold / 12 + 1, 100_000.0, 500_000.0]:
        expected = monthly * 12 > threshold
        if ke_tax_kra.vat_kenya(monthly, as_of=on)["registration_required"] is not expected:
            problems.append(f"[{v}] VAT registration monthly={monthly}: python disagrees with threshold {threshold}")

    # registry_fallback's Kenya payroll/ToT/VAT now follow the Rust algorithms
    for gross in [1_000, 24_000, 32_333, 50_000, 100_000, 500_001, 2_000_000]:
        rust = rust_paye(rules, gross)
        fb = registry_fallback.paye_kenya_2024(gross, as_of=on)
        if abs(rust - fb["monthly_tax"]) > 0.05:
            problems.append(f"[{v}] registry_fallback PAYE gross={gross}: rust={rust} != {fb['monthly_tax']}")
        if rust_nssf(rules, gross) != registry_fallback.nssf_kenya_2024(gross, as_of=on)["nssf_deduction"]:
            problems.append(f"[{v}] registry_fallback NSSF gross={gross}: rust={rust_nssf(rules, gross)}")
        if _r2(gross * rules["housing_levy_rate"]) != registry_fallback.housing_levy_kenya(gross, as_of=on)["housing_levy"]:
            problems.append(f"[{v}] registry_fallback housing levy gross={gross}")
        if rules["sha_rate"] > 0:
            rust_sha = _r2(max(gross * rules["sha_rate"], rules["sha_minimum"]))
            if not _close(rust_sha, registry_fallback.sha_kenya_2024(gross, as_of=on)["sha_deduction"]):
                problems.append(f"[{v}] registry_fallback SHIF gross={gross}: rust={rust_sha}")
        else:
            try:
                registry_fallback.sha_kenya_2024(gross, as_of=on)
                problems.append(f"[{v}] registry_fallback SHIF answered before SHIF applied")
            except ke_tax_kra.RuleNotApplicableError:
                pass
    lo, hi = rules["tot_band_min"], rules["tot_band_max"]
    for monthly in [lo / 12 - 1, lo / 12, 1_000_000.0, hi / 12, hi / 12 + 1]:
        annual = monthly * 12
        eligible = not (annual < lo or annual > hi)
        rust = _r2(monthly * rules["tot_rate"]) if eligible else 0.0
        fb = registry_fallback.tot_kenya_2024(monthly, as_of=on)
        if fb["applies"] is not eligible or not _close(rust, fb["monthly_tax"]):
            problems.append(f"[{v}] registry_fallback ToT monthly={monthly}: rust eligible={eligible} tot={rust} != {fb}")
    for amount in [100.0, 50_000.0, 1_234_567.0]:
        fb = registry_fallback.vat_kenya(amount, False, as_of=on)
        if fb["vat_amount"] != _r2(amount * rules["vat_standard_rate"]):
            problems.append(f"[{v}] registry_fallback VAT amount={amount}: rust={_r2(amount * rules['vat_standard_rate'])} != {fb['vat_amount']}")
    return problems


def check_registry_defaults() -> list:
    """Both formula_registry copies take their Kenya defaults from the version in force today."""
    problems, rules, v = [], select_pack("kenya")["rules"], select_pack("kenya")["version"]
    expected = {
        "stamp_duty": ((1_000_000.0,), "stamp_duty", rust_rate_times(1_000_000.0, rules["stamp_duty_rate_urban"])),
        "corporate_tax": ((1_000_000.0,), "corporate_tax", rust_rate_times(1_000_000.0, rules["corporate_tax_rate_resident"])),
        "capital_gains_tax": ((1_000_000.0,), "cgt", rust_cgt(1_000_000.0, 0.0, rules["cgt_rate"])),
        "digital_service_tax": ((1_000_000.0,), "dst", rust_rate_times(1_000_000.0, rules["digital_service_tax_rate"])),
        "dividend_tax": ((1_000_000.0,), "dividend_tax", rust_rate_times(1_000_000.0, rules["wht_rates_resident"]["dividends"])),
    }
    for name, path in (("tools_copy", REPO_ROOT / "models" / "senti_ml" / "tools" / "formulas" / "formula_registry.py"),
                       ("root_copy", REPO_ROOT / "formula_registry.py")):
        reg = _load_registry(name, path)
        for formula, (args, key, rust) in expected.items():
            out = reg.formulas[formula](*args)
            if "error" in out or not _close(out[key], rust):
                problems.append(f"[{v}] {name} {formula}: rust={rust} != registry={out}")
        if not _close(reg.formulas["stamp_duty"](1_000_000.0, rate=0.02)["stamp_duty"], 20_000.0):
            problems.append(f"{name} stamp_duty ignores an explicit rate")
    return problems


def check_no_literals_back() -> list:
    """The old constants must not come back into either engine's source."""
    problems = []
    rust_re = (REPO_ROOT / "fee" / "formulas" / "real_estate" / "mod.rs").read_text(encoding="utf-8")
    if "kenya_stamp_duty_rate(" not in rust_re or "{ 0.04 } else { 0.02 }" in rust_re:
        problems.append("Rust stamp_duty_kenya no longer reads the rule pack (fee/formulas/real_estate/mod.rs)")
    sources = {
        "ke_real_estate.py": ["0.04 if is_urban", "gain * 0.15"],
        "ke_business.py": ["0.30 if resident else 0.375"],
        "ke_tax_kra.py": ["_FIXED_WHT = {", "> 5000000"],
        "registry_fallback.py": ["LOWER_LIMIT = 6000.0", "TOT_RATE = 0.03", "gross_salary * 0.0275"],
    }
    folder = REPO_ROOT / "models" / "senti_ml" / "tools" / "formulas"
    for f, needles in sources.items():
        text = (folder / f).read_text(encoding="utf-8")
        for n in needles:
            if n in text:
                problems.append(f"{f} has a hardcoded rate again: {n!r}")
    return problems


def main() -> int:
    versions = rule_versions("kenya")
    problems = [p for pack in versions for p in check_version(pack)]
    problems += check_registry_defaults() + check_no_literals_back()
    if problems:
        print("KENYA SHARED-RATE CROSS-ENGINE DIVERGENCE DETECTED:")
        for line in problems:
            print("  " + line)
        print("\nThe Rust engine (fee/jurisdictions, fee/formulas/taxation, real_estate stamp_duty_kenya) and the Python "
              "engine (models/senti_ml/tools/formulas) compute differently from the same rule files. Update both together.")
        return 1
    print(f"OK: stamp duty, CGT, corporate tax, withholding (every payment type, resident and non-resident), DST and the "
          f"VAT registration threshold, plus registry_fallback PAYE/NSSF/SHIF/levy/ToT/VAT, agree between the Rust "
          f"algorithm and the Python engine for all {len(versions)} Kenya rule versions; both registry copies take "
          f"their Kenya defaults from the rule pack.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
