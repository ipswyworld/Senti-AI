"""
One question through Senti's path, with every step kept so it can be shown: safety check, the engine's figures under the
rules in force on a date, what the model is allowed to see, what it wrote, and the answer after rendering.

The safety check, tax calculators, prompt, renderer and fallback are the real modules. Two things are demo-only: the small
keyword reader below (the live system reads questions in Rust), and loan and budget sums, which are plain arithmetic here.
"""
from __future__ import annotations

import re
import sys
from datetime import date
from pathlib import Path
from typing import Dict, List, Optional, Tuple

REPO = Path(__file__).resolve().parents[2]
for _p in (REPO, REPO / "models", REPO / "brain" / "shujaa", REPO / "brain" / "shujaa" / "ml_workers"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import fhp_bridge  # noqa: E402
from safety import DISTRESS_HOTLINE, SafetyAction, check_query  # noqa: E402
from senti_ml.tools.formulas import ke_tax_kra as tax  # noqa: E402
from senti_ml.tools.formulas.rule_versions import NoRuleError, select_pack  # noqa: E402

# ---- reading the question -------------------------------------------------------------------------------------------

_SW = re.compile(r"\b(kodi|mshahara|makato|ngapi|kiasi|nitalipa|nihesabie|mkopo|riba|miezi|mwezi|mauzo|bajeti|matumizi|"
                 r"mapato|napata|natumia|ushuru|nyumba|kwa|yangu|wangu|ni|habari)\b", re.I)
_NUM = re.compile(r"(?<![\w.])(\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?)\s*(k|m|million|thousand|milioni|elfu)?(?![\w])\s*(%|percent|asilimia)?", re.I)
_MULT = {"k": 1e3, "thousand": 1e3, "elfu": 1e3, "m": 1e6, "million": 1e6, "milioni": 1e6}
_MONTHS = re.compile(r"\b(?:miezi\s+(\d{1,3})|(\d{1,3})[\s-]*(?:months?|miezi))\b", re.I)

TOPICS = [  # first match wins
    ("loan", r"\b(loan|borrow\w*|instal\w*|emi|mkopo|nikikopa|riba)\b"),
    ("budget", r"\b(budget|spend\w*|expenses|bajeti|matumizi|natumia)\b"),
    ("vat", r"\b(vat|value added tax)\b"),
    ("tot", r"\b(tot|turnover|sales|revenue|mauzo)\b"),
    ("pay", r"\b(paye|salary|net pay|take[- ]home|gross|payslip|earn|nssf|shif|sha|housing levy|income tax|tax|mshahara|kodi|makato|ushuru)\b"),
]


def language(query: str) -> str:
    return "sw" if len({w.lower() for w in _SW.findall(query)}) >= 2 else "en"


def read(query: str) -> dict:
    months = _MONTHS.search(query)
    text = query[:months.start()] + " " + query[months.end():] if months else query
    amounts, rate = [], None
    for m in _NUM.finditer(text):
        value = float(m.group(1).replace(",", ""))
        if m.group(3):
            rate = value
        else:
            amounts.append(value * _MULT.get((m.group(2) or "").lower(), 1))
    topic = next((t for t, p in TOPICS if re.search(p, query, re.I)), None)
    return {"topic": topic, "amounts": amounts, "rate": rate, "months": int(months.group(1) or months.group(2)) if months else None}


# ---- the engine -----------------------------------------------------------------------------------------------------

class CannotAnswer(Exception):
    """The engine will not give a figure; the message says why, for the user."""


Row = Tuple[str, float, str, bool]   # label, value, unit, must be stated


def compute(q: dict, on: date) -> Tuple[str, List[Row]]:
    topic, amounts = q["topic"], q["amounts"]
    if topic is None:
        raise CannotAnswer("This demo answers questions on pay and PAYE, VAT, turnover tax, loans and budgets.")
    if not amounts or amounts[0] <= 0:
        raise CannotAnswer("I need an amount to work with, for example: What is my PAYE on 100,000?")
    a = amounts[0]
    if topic == "pay":
        paye = tax.paye_kenya(a, as_of=on)["net_tax"]
        nssf = tax.calc_nssf_tier_1_and_2(a, as_of=on)["total_employee_deduction"]
        shif = tax.calc_shif_deduction(a, as_of=on)["shif_deduction"]
        levy = tax.calc_housing_levy(a, as_of=on)["employee_deduction"]
        total = round(paye + nssf + shif + levy, 2)
        return "paye_kenya", [("Gross salary", a, "KES", False), ("PAYE", paye, "KES", True), ("NSSF (employee)", nssf, "KES", False),
                              ("SHIF", shif, "KES", False), ("Housing Levy", levy, "KES", False),
                              ("Total deductions", total, "KES", False), ("Take-home pay", round(a - total, 2), "KES", True)]
    if topic == "vat":
        return "vat_kenya", [("VAT", tax.vat_kenya(a, as_of=on)["vat_collected"], "KES", True)]
    if topic == "tot":
        r = tax.turnover_tax_kenya(a, as_of=on)
        if not r["applicable"]:
            raise CannotAnswer(f"Turnover tax does not apply to yearly sales of KES {a:,.0f}. {r['reason']}.")
        return "tot_kenya", [("Revenue", a, "KES", False), ("TOT", r["annual_tax"], "KES", True)]
    if topic == "loan":
        if q["rate"] is None or not q["months"]:
            raise CannotAnswer("For a loan I need the yearly rate and the number of months, for example: 500,000 at 14% for 24 months.")
        i, n = q["rate"] / 1200, q["months"]
        emi = round(a / n if i == 0 else a * i * (1 + i) ** n / ((1 + i) ** n - 1), 2)
        total = round(emi * n, 2)
        return "loan_emi", [("Monthly EMI", emi, "KES", True), ("Total payment", total, "KES", False),
                            ("Total interest", max(0.0, round(total - a, 2)), "KES", False)]
    if len(amounts) < 2:
        raise CannotAnswer("For a budget I need your income and your spending, for example: I earn 80,000 and spend 55,000.")
    if amounts[1] > a:
        raise CannotAnswer(f"You are spending KES {amounts[1] - a:,.0f} more than you earn.")
    return "budget", [("Income", a, "KES", False), ("Total expenses", amounts[1], "KES", False), ("Remaining", a - amounts[1], "KES", True)]


# ---- the whole path -------------------------------------------------------------------------------------------------

async def answer(query: str, on: date, backend=None, timeout: float = 60.0) -> dict:
    query = query.strip()
    lang = language(query)
    out: Dict = {"query": query, "lang": lang, "date": on.isoformat(), "facts": None, "rule_version": None, "prompt": None,
                 "model": None, "reply": None, "answer": "", "status": "", "written_by": "rules"}

    verdict = check_query(query)
    if verdict.action is SafetyAction.ESCALATE:
        return {**out, "status": "support", "answer": f"I'm sorry you are going through this. You are not alone. Please talk to {DISTRESS_HOTLINE}."}
    if not verdict.safe:
        return {**out, "status": "declined", "answer": verdict.message}

    try:
        formula, rows = compute(read(query), on)
        version = select_pack("kenya", on)["version"]
    except NoRuleError:
        return {**out, "status": "no_rule", "answer": f"I hold no Kenyan rules for {on.isoformat()}, so I will not give a figure."}
    except CannotAnswer as e:
        return {**out, "status": "cannot_answer", "answer": str(e)}

    fhp = {"handles": [{"id": f"f{i}", "label": lb, "unit": u, "value": float(v), "mandatory": m} for i, (lb, v, u, m) in enumerate(rows, 1)],
           "rule_version": version, "question_date": on.isoformat(), "jurisdiction": "kenya", "formula_id": formula, "lang": lang}
    handles = fhp_bridge.build_handles(fhp)
    system, prompt = fhp_bridge.build_prompt_fhp(query, handles, lang, None)
    out.update(facts=[{"id": h["id"], "label": h["label"], "value": h["value"]} for h in fhp["handles"]], rule_version=version, prompt=prompt)

    if backend is not None:
        try:
            result = await backend.generate(prompt=prompt, system=system, max_tokens=200, temperature=0.0,
                                            stop=["[USER", "[CONTEXT", "[FACT HANDLES"], timeout_secs=timeout)
            reply = result.text.strip()
            text, status = fhp_bridge.render_model_reply(query, fhp, handles, reply)
            by = "template" if status.startswith("fallback") else "model"
            return {**out, "model": result.model_version, "reply": reply, "answer": text, "status": status, "written_by": by}
        except Exception as e:  # a demo must keep answering when the model drops out
            out["model_error"] = str(e)[:200]
    text, status = fhp_bridge.render_fixed(query, fhp, handles)
    return {**out, "answer": text, "status": status, "written_by": "template"}


def model_from_env(environ) -> Optional[object]:
    """The model to use, or None. Set SENTI_DEMO_MODEL=on plus the usual MODEL_BACKEND variables."""
    if environ.get("SENTI_DEMO_MODEL", "off").lower() not in ("on", "1", "true"):
        return None
    from model_backends import get_backend
    return get_backend()
