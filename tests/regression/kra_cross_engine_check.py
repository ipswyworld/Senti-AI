"""
PAYE / VAT / Turnover Tax cross-engine drift check (queue items A-31, A-33).

Sibling of nssf_cross_engine_check.py (which covers NSSF, SHIF, housing levy). Rust and Python
do not share a config loader, so their Kenyan tax constants can drift silently. This script reads
the JSON the Rust fee/ engine loads at runtime (fee/jurisdictions/kenya/rules_2025.json), re-applies the
same algorithm as fee/formulas/taxation/{paye,vat,tot}.rs to it, and compares the result with the
real output of models/senti_ml/tools/formulas/ke_tax_kra.py over a grid that includes every PAYE
band boundary. No cargo is needed; the Rust side is a faithful mirror of the Rust source
("read, not executed").

Known, intentional differences (reported, NOT failures; each needs a human decision):
  * VAT convention: Rust treats its amount as VAT-EXCLUSIVE; the Python default treats it as
    VAT-INCLUSIVE. The check compares like with like (Python vat_inclusive=False vs Rust).
  * TOT thresholds: Rust has no KES 1M-25M eligibility window (rules JSON has only tot_rate) and is
    per-period; Python enforces the window on ANNUAL revenue. Only the rate and the in-window
    arithmetic are compared.

Run:  python tests/regression/kra_cross_engine_check.py
"""
import inspect
import json
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
RULES_JSON = REPO_ROOT / "fee" / "jurisdictions" / "kenya" / "rules_2025.json"

sys.path.insert(0, str(REPO_ROOT / "models" / "senti_ml" / "tools"))
from formulas import ke_tax_kra  # noqa: E402


def _rules() -> dict:
    return json.loads(RULES_JSON.read_text(encoding="utf-8"))["rules"]


def _r2(x: float) -> float:
    # Rust: (x * 100.0).round() / 100.0 (round half away from zero; values here are non-negative)
    import math
    return math.floor(x * 100.0 + 0.5) / 100.0


def rust_paye_from_json(gross: float) -> float:
    """Mirror of PayeFormula::compute's income-tax part (fee/formulas/taxation/paye.rs)."""
    rules = _rules()
    income_tax, remaining = 0.0, gross
    for band in rules["paye_bands"]:
        if remaining <= 0.0:
            break
        if band["to"] is None:
            size = remaining
        else:
            size = min(float(round(band["to"] - band["from"])), remaining)
        taxable = min(remaining, size)
        income_tax += _r2(taxable * band["rate"])
        remaining -= taxable
    return _r2(max(income_tax - rules["personal_relief"], 0.0))


def rust_vat_from_json(amount: float) -> float:
    """Mirror of VatFormula::compute (amount is VAT-exclusive)."""
    return _r2(amount * _rules()["vat_standard_rate"])


def rust_tot_from_json(revenue: float) -> float:
    """Mirror of TotFormula::compute (flat rate, no eligibility window)."""
    return _r2(revenue * _rules()["tot_rate"])


def check_paye() -> list:
    problems = []
    rules = _rules()
    if rules["personal_relief"] != 2400.0:
        problems.append(f"personal_relief in JSON is {rules['personal_relief']}, expected 2400")
    # Band-edge grid: each statutory boundary +/- 1, plus interior points.
    grid = [1, 1000, 23999, 24000, 24001, 24500, 32332, 32333, 32334, 50000, 100000,
            499999, 500000, 500001, 799999, 800000, 800001, 2_000_000, 10_000_000]
    for g in grid:
        rust = rust_paye_from_json(g)
        py = round(ke_tax_kra.paye_kenya_2024(g)["net_tax"], 2)
        if abs(rust - py) > 0.011:  # Rust rounds each band to 2dp, Python rounds once
            problems.append(f"PAYE gross={g}: rust/json={rust} != python={py}")
    # Marginal rate inside each band must equal the JSON rate.
    for probe, band in [(12000, 0), (28000, 1), (300000, 2), (600000, 3), (1_000_000, 4)]:
        rate = rules["paye_bands"][band]["rate"]
        d = ke_tax_kra.paye_kenya_2024(probe + 100)["gross_tax"] - ke_tax_kra.paye_kenya_2024(probe)["gross_tax"]
        if abs(d - 100 * rate) > 0.011:
            problems.append(f"PAYE marginal rate at {probe}: python={d / 100:.4f} != json band {band + 1} rate={rate}")
    return problems


def check_vat() -> list:
    problems = []
    rate = _rules()["vat_standard_rate"]
    default_rate = inspect.signature(ke_tax_kra.vat_kenya).parameters["vat_rate"].default
    if default_rate != rate:
        problems.append(f"VAT default rate: python={default_rate} != json vat_standard_rate={rate}")
    for amount in [100.0, 1000.0, 50000.0, 1_234_567.0]:
        rust_vat = rust_vat_from_json(amount)
        py_vat = round(ke_tax_kra.vat_kenya(amount, vat_inclusive=False)["vat_collected"], 2)
        if rust_vat != py_vat:
            problems.append(f"VAT (exclusive) amount={amount}: rust/json={rust_vat} != python={py_vat}")
        # Inclusive mode must be the exact inverse of the exclusive mode.
        incl = round(amount + rust_vat, 2)
        py_incl = ke_tax_kra.vat_kenya(incl)
        if abs(py_incl["revenue_excl_vat"] - amount) > 0.011 or abs(py_incl["vat_collected"] - rust_vat) > 0.011:
            problems.append(f"VAT inclusive round-trip amount={amount}: python={py_incl}")
    return problems


def check_tot() -> list:
    problems = []
    rate = _rules()["tot_rate"]
    for annual in [1_000_000.0, 1_200_000.0, 12_000_000.0, 25_000_000.0]:
        py = ke_tax_kra.turnover_tax_kenya(annual)
        if not py.get("applicable"):
            problems.append(f"TOT annual={annual}: python says not applicable inside the KES 1M-25M window")
            continue
        rust_annual = _r2(annual * rate)
        if abs(py["annual_tax"] - rust_annual) > 0.011:
            problems.append(f"TOT annual={annual}: rust/json={rust_annual} != python={py['annual_tax']}")
        rust_monthly = rust_tot_from_json(annual / 12)
        if abs(py["monthly_tax"] - rust_monthly) > 0.011:
            problems.append(f"TOT monthly (annual={annual}): rust/json={rust_monthly} != python={py['monthly_tax']}")
    return problems


def main() -> int:
    problems = check_paye() + check_vat() + check_tot()
    if problems:
        print("KRA CROSS-ENGINE DIVERGENCE DETECTED (PAYE / VAT / TOT):")
        for line in problems:
            print("  " + line)
        print("\nfee/jurisdictions/kenya/rules_2025.json and models/senti_ml/tools/formulas/ke_tax_kra.py "
              "have drifted apart. Update both together.")
        return 1
    print("OK: PAYE (19 incomes incl. every band edge + marginal rates), VAT (exclusive parity + inclusive "
          "round-trip) and TOT (rate parity) agree between rules_2025.json and ke_tax_kra.py. "
          "Known, reported differences: VAT input convention (Rust exclusive vs Python default inclusive); "
          "Rust has no TOT KES 1M-25M window.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
