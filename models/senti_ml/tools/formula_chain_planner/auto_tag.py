"""
Auto-tags every formula in a given CombinedFormulaRegistry category (e.g.
"Tax", "Loan") into a FormulaMeta, by introspecting each function's
signature and calling it once with dummy numeric inputs to discover its
output keys.

Concept types are deliberately formula-scoped (`"<formula_name>.<param_or_
key>"`) rather than shared across formulas. These registry formulas reuse
generic parameter names ("value", "rate", "p") for genuinely different
real-world quantities and unit conventions — a tax-rate fraction is not an
interest rate, and "value" means a gift's value in one formula and a
property's value in another. Sharing concept names across them would let
the planner silently chain numbers that don't actually mean the same
thing, which is worse than not chaining at all.

The result: every tagged formula becomes a correct, individually callable
leaf node the planner can reach directly. Deliberately shared concepts
(GrossSalaryKES, LoanPrincipalKES, ...) stay confined to meta_registry.py,
where a human has actually confirmed the units line up — merging any of
these 50 into that shared vocabulary is a follow-up task, not something
this auto-tagger should guess at.

Confidence model
----------------
Confidence used to be one flat guess (0.75) for every auto-tagged formula.
That's gone. FORMULA_INVENTORY_AND_FIXES.md's 2026-09-14 line-by-line audit
of all 30 Tax and 20 Loan formulas found real, per-formula trust signals —
fakes, a logic bug, flat-rate simplifications of variable-rate taxes,
categories worth double-checking against current KRA rules, and formulas
whose output name promises more than they compute. This module now encodes
those findings directly:

  - EXCLUDED_FORMULAS is a hard gate. `vat_input_deduction` (echoes its
    input as output, computes nothing) and `extra_payment_calculator`
    (ignores its own `extra` parameter, hardcodes a flat 20% term cut) are
    confirmed FAKE; `prepayment_penalty` has a confirmed LOGIC BUG (accepts
    `months` but never uses it). Per the hard-gate design in
    SENTI_REASONING_ENGINE.md, these must never become plannable leaves at
    all — a low confidence number isn't enough, because a short/otherwise-
    empty chain could still end up preferring a fake formula over no answer.
    auto_tag_category skips them before introspection, so they never get a
    FormulaMeta and the planner can never reach them.
  - ConfidenceTier + _FORMULA_CONFIDENCE_TIER give every other audited
    Tax/Loan formula the confidence its specific audit finding warrants,
    keyed by formula name. Anything audited-correct with no caveat falls
    back to CONFIRMED_CORRECT_CONFIDENCE. Categories the audit hasn't
    reached yet keep using the old flat UNVERIFIED_CONFIDENCE guess, so
    this only changes behavior for Tax and Loop where we actually have
    evidence.

Relative ordering (not the exact numbers) is what encodes the audit's
findings: solid-confirmed > flat-rate-simplification > verify-against-
source > name-overpromises-what-it-computes > (excluded entirely). All of
these stay below the hand-verified pilot formulas in meta_registry.py
(0.98/0.97), since none of the below have been checked against a live
authoritative source the way calculate_paye_ke/calculate_emi have.
"""

import inspect
import sys
from enum import Enum
from typing import Dict, List, Optional, Tuple

from .types import FormulaMeta, cost_from_confidence

DUMMY_VALUE = 100.0
# Deterministic arithmetic, but not checked against an authoritative source
# (no FEE verification wrapper) the way calculate_paye_ke/calculate_emi are.
# Fallback only — used for categories the audit hasn't reached yet. Tax and
# Loan formulas get their confidence from ConfidenceTier / the per-formula
# table below instead.
UNVERIFIED_CONFIDENCE = 0.75

# Categories the FORMULA_INVENTORY_AND_FIXES.md audit has actually checked
# line-by-line. Only these get the per-formula confidence tiers below; any
# other category auto-tagged in the future keeps falling back to the old
# flat UNVERIFIED_CONFIDENCE guess until it gets its own audit pass.
_AUDITED_CATEGORIES = frozenset({"Tax", "Loan"})


class ConfidenceTier(Enum):
    """
    Confidence buckets derived from the audit's actual findings, not a
    single flat guess. Higher = more trustworthy = lower planner cost
    (cost = -log(confidence)).
    """
    # Confirmed correct, no caveat raised in the audit (Tax: corporate_tax,
    # capital_gains_tax, ...; Loan: balloon_payment_loan, ...). This is the
    # ceiling for auto-tagged formulas — still below the hand-verified
    # pilot formulas, which have an actual FEE verification wrapper.
    SOLID_CORRECT = 0.95
    # Mechanism is right but the rate/base is a flat-rate stand-in for a
    # real tax that actually varies (by product, region, instrument type,
    # payment category, ...). E.g. excise_duty's generic 10% vs. real
    # per-product excise rates.
    FLAT_RATE_SIMPLIFICATION = 0.85
    # Not confirmed wrong, but the audit flagged a real reason to distrust
    # the current number: either the tax category's existence/shape needs
    # confirming against current KRA rules (gift_tax, property_tax, ...),
    # or the regime is known to have changed since (digital_service_tax
    # folded into SEP Tax; gaming_tax rate revised more than once).
    VERIFY_AGAINST_SOURCE = 0.60
    # The formula computes something real, but its output name promises
    # more than the computation delivers (biweekly_loan_payment is just
    # emi/2 with no payoff-acceleration math; debt_consolidation_calculator
    # returns one month's interest-only payment, not an amortizing EMI) or
    # is a rough linear stand-in for what should be a richer calculation
    # (reverse_mortgage_calculator's age/100 multiplier vs. actuarial
    # tables). Treat the shape as roughly right, the number as not to be
    # trusted at face value.
    NAME_OVERPROMISES = 0.50


# Confirmed correct in the audit, no specific caveat. Distinct from
# UNVERIFIED_CONFIDENCE (the pre-audit flat guess) so it's clear this
# number reflects an actual line-by-line read, not a placeholder.
CONFIRMED_CORRECT_CONFIDENCE = ConfidenceTier.SOLID_CORRECT.value

# Hard gate: confirmed FAKE (echoes input / hardcoded constant, computes
# nothing real) or a confirmed LOGIC BUG (silently ignores one of its own
# parameters). These formulas are excluded from auto-tagging entirely —
# they never get a FormulaMeta, so the planner cannot chain through them
# even by accident. See FORMULA_INVENTORY_AND_FIXES.md for the line-by-line
# evidence.
EXCLUDED_FORMULAS = frozenset({
    "vat_input_deduction",        # Tax:  lambda purchase_vat: {"deductible": purchase_vat} — pure echo
    "extra_payment_calculator",   # Loan: `extra` param never used; always -20% term regardless of input
    "prepayment_penalty",         # Loan: `months` param never used (confirmed logic bug)
})

# Per-formula confidence tier for every audited Tax/Loan formula that isn't
# hard-gated and isn't plain confirmed-correct. Keyed by formula name (the
# same key used in registry.categories / registry.formulas), built directly
# from the "Audit pass: Tax (30) and Loan (20)" section of
# FORMULA_INVENTORY_AND_FIXES.md.
_FORMULA_CONFIDENCE_TIER: Dict[str, "ConfidenceTier"] = {
    # --- Tax: flat-rate simplification of a real but variable-rate tax ---
    "excise_duty": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "advance_tax": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "stamp_duty": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "customs_duty": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "motor_vehicle_tax": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "export_levy": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "withholding_tax_non_resident": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "fringe_benefit_tax": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,
    "hotel_levy": ConfidenceTier.FLAT_RATE_SIMPLIFICATION,

    # --- Tax: concept may not match a current standalone KRA tax category,
    # or worth verifying against current KRA rules ---
    "gift_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "inheritance_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "property_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "luxury_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "carbon_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "turnover_tax_incentive": ConfidenceTier.VERIFY_AGAINST_SOURCE,

    # --- Tax: temporal risk — regime/rate confirmed to have changed since.
    # Bucketed with VERIFY_AGAINST_SOURCE: same "known risk, not asserted
    # wrong" shape as the KRA-verification group above. ---
    "digital_service_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,
    "gaming_tax": ConfidenceTier.VERIFY_AGAINST_SOURCE,

    # --- Loan: output name promises more than the formula computes ---
    "biweekly_loan_payment": ConfidenceTier.NAME_OVERPROMISES,
    "debt_consolidation_calculator": ConfidenceTier.NAME_OVERPROMISES,

    # --- Loan: oversimplified real-world heuristic (linear stand-in for
    # actuarial underwriting) — same "trust the shape, not the number"
    # caveat as NAME_OVERPROMISES. ---
    "reverse_mortgage_calculator": ConfidenceTier.NAME_OVERPROMISES,
}


def _confidence_for(name: str, category: str) -> float:
    """
    Look up the audit-derived confidence for one formula. Falls back to
    CONFIRMED_CORRECT_CONFIDENCE for audited categories (Tax/Loan) with no
    specific caveat, or to the old flat UNVERIFIED_CONFIDENCE guess for any
    category the audit hasn't reached yet.
    """
    tier = _FORMULA_CONFIDENCE_TIER.get(name)
    if tier is not None:
        return tier.value
    if category in _AUDITED_CATEGORIES:
        return CONFIRMED_CORRECT_CONFIDENCE
    return UNVERIFIED_CONFIDENCE


def _unwrap(fn):
    """
    formula_registry.py wraps every follow-up formula in a generic
    wrapped_fn(*args, **kwargs) shim (for _meta bookkeeping and to swallow
    exceptions into {"error": ...} instead of raising). That shim hides the
    real signature from inspect.signature() and hides real failures from
    the planner. Unwrap via the closure to get back the original lambda,
    which is what we actually want to introspect and call.
    """
    try:
        closure_vars = inspect.getclosurevars(fn)
        inner = closure_vars.nonlocals.get("fn")
        if inner is not None and callable(inner):
            return inner
    except TypeError:
        pass
    return fn


def _introspect(name: str, fn) -> Optional[Tuple[Dict[str, str], Dict[str, str]]]:
    try:
        sig = inspect.signature(fn)
    except (TypeError, ValueError):
        return None

    required = [
        p.name for p in sig.parameters.values()
        if p.default is inspect.Parameter.empty
        and p.kind in (p.POSITIONAL_OR_KEYWORD, p.KEYWORD_ONLY)
    ]
    try:
        result = fn(**{p: DUMMY_VALUE for p in required})
    except Exception:
        return None

    inputs = {p: f"{name}.{p}" for p in required}
    if isinstance(result, dict):
        outputs = {k: f"{name}.{k}" for k in result.keys()}
    else:
        outputs = {"_": f"{name}.result"}
    return inputs, outputs


def auto_tag_category(registry, category: str) -> Dict[str, FormulaMeta]:
    metas: Dict[str, FormulaMeta] = {}
    skipped: List[str] = []
    excluded: List[str] = []
    for name in registry.categories.get(category, []):
        if name in EXCLUDED_FORMULAS:
            # Hard gate: confirmed fake or a confirmed logic bug. Never
            # introspected, never given a FormulaMeta, never reachable by
            # the planner — see EXCLUDED_FORMULAS docstring above.
            excluded.append(name)
            continue
        fn = _unwrap(registry.formulas[name])
        introspected = _introspect(name, fn)
        if introspected is None:
            skipped.append(name)
            continue
        inputs, outputs = introspected
        metas[name] = FormulaMeta(
            name=name,
            fn=fn,
            inputs=inputs,
            outputs=outputs,
            cost=cost_from_confidence(_confidence_for(name, category)),
            verified=False,
        )
    if excluded:
        print(f"[auto_tag] hard-gated {len(excluded)} confirmed-fake/buggy "
              f"formulas in '{category}' (see FORMULA_INVENTORY_AND_FIXES.md): "
              f"{excluded}", file=sys.stderr)
    if skipped:
        print(f"[auto_tag] skipped {len(skipped)} formulas in '{category}' "
              f"(could not introspect/call safely): {skipped}", file=sys.stderr)
    return metas
