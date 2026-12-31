"""
Build the fine-tuning and test sets for the Fact-Handle Protocol (FHP) narrator.

    python -m ai_lab.fine_tuning.fhp.build_dataset --out ai_lab/fine_tuning/fhp/data

What a row teaches: given the exact prompt production sends (brain/shujaa/ml_workers/fhp_bridge.py), pick the right
handle by its label, state it as <fN>, and never write a number. No training answer contains a figure, so the set
cannot teach a wrong or outdated one.

Guards:
  * prompts come from fhp_bridge, not from a copy;
  * every target is run through the production renderer and must come back rendered, with nothing appended;
  * handle ids and order are shuffled, so the label has to be read (production always makes PAYE <f2>);
  * test wordings are not used in training, and two intents (CalculatePar, CashRunway) appear only in the test set;
  * rows sharing an answer wording (handles masked) are capped.

Same seed, same files: manifest.json records the counts and sha256 of each.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import random
import re
import sys
from collections import Counter
from datetime import date
from pathlib import Path
from typing import Dict, List, Optional, Tuple

REPO = Path(__file__).resolve().parents[3]
for _p in (REPO, REPO / "models", REPO / "brain" / "shujaa" / "ml_workers"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import fhp_bridge  # noqa: E402
from senti_ml.reasoning_engine.fhp_render import Rendered, render  # noqa: E402
from senti_ml.tools.formulas import ke_tax_kra as tax  # noqa: E402
from senti_ml.tools.formulas.rule_versions import select_pack  # noqa: E402

from ai_lab.fine_tuning.fhp import phrases as P  # noqa: E402

DATES = [date(2024, 12, 28), date(2025, 1, 20), date(2025, 6, 30), date(2025, 11, 5), date(2026, 3, 9), date(2026, 9, 14)]
KIND_SHARE = {"narrate": 0.62, "pressure": 0.16, "missing": 0.12, "refuse": 0.10}
MAX_PER_ANSWER_WORDING = 25


# ---- figures ------------------------------------------------------------------------------------------------------

def _amount(rng: random.Random, lo: int, hi: int) -> int:
    step = rng.choice([1, 50, 100, 500, 1000, 1000, 5000])
    return max(lo, round(rng.uniform(lo, hi) / step) * step)


def compute(intent: str, rng: random.Random, on: date) -> Tuple[Dict[str, float], Dict[str, str]]:
    """(figures by label, slots for the question). Taxes come from the same dated rule files the live engine uses."""
    if intent in ("CheckTaxPaye", "CheckTaxNssf", "CheckTaxSha", "CheckTaxHousingLevy"):
        a = _amount(rng, 15_000, rng.choice([80_000, 200_000, 600_000]))
        nssf = tax.calc_nssf_tier_1_and_2(a, as_of=on)["total_employee_deduction"]
        shif = tax.calc_shif_deduction(a, as_of=on)["shif_deduction"]
        levy = tax.calc_housing_levy(a, as_of=on)["employee_deduction"]
        if intent == "CheckTaxPaye":
            paye = tax.paye_kenya(a, as_of=on)["net_tax"]
            total = round(paye + nssf + shif + levy, 2)
            facts = {"Gross salary": a, "PAYE": paye, "NSSF (employee)": nssf, "SHIF": shif, "Housing Levy": levy,
                     "Total deductions": total, "Take-home pay": round(a - total, 2)}
        else:
            facts = {"CheckTaxNssf": {"Employee NSSF": nssf}, "CheckTaxSha": {"SHIF": shif},
                     "CheckTaxHousingLevy": {"Housing Levy": levy}}[intent]
        return facts, {"a": a}
    if intent == "CheckTaxTot":
        a = _amount(rng, 1_100_000, 24_000_000)
        return {"Revenue": a, "TOT": tax.turnover_tax_kenya(a, as_of=on)["annual_tax"]}, {"a": a}
    if intent == "CheckTaxVat":
        a = _amount(rng, 2_000, 900_000)
        return {"VAT": tax.vat_kenya(a, as_of=on)["vat_collected"]}, {"a": a}
    if intent == "CalculateLoanEmi":
        a, r, m = _amount(rng, 10_000, 3_000_000), rng.choice([8, 10, 12, 13.5, 14, 16, 18, 24]), rng.choice([6, 12, 18, 24, 36, 48, 60])
        i = r / 1200
        emi = round(a * i * (1 + i) ** m / ((1 + i) ** m - 1), 2)
        total = round(emi * m, 2)
        return {"Monthly EMI": emi, "Total payment": total, "Total interest": round(total - a, 2)}, {"a": a, "r": r, "m": m}
    if intent == "BuildBudget":
        a = _amount(rng, 15_000, 400_000)
        b = round(a * rng.uniform(0.35, 0.95) / 100) * 100
        return {"Income": a, "Total expenses": b, "Remaining": a - b}, {"a": a, "b": b}
    if intent == "CalculatePar":
        a = _amount(rng, 2_000_000, 90_000_000)
        b = round(a * rng.uniform(0.01, 0.15) / 1000) * 1000
        return {"PAR": round(b / a * 100, 2), "SASRA limit": 5.0}, {"a": a, "b": b}
    if intent == "CashRunway":
        b = _amount(rng, 50_000, 2_000_000)
        months = rng.randint(2, 24)
        return {"P50 runway": months}, {"a": b * months, "b": b}
    raise ValueError(intent)


def _fill(text: str, slots: Dict[str, float], rng: random.Random) -> str:
    def show(k: str) -> str:
        v = slots[k]
        if k in ("r", "m"):
            return f"{v:g}"
        return rng.choice([f"{v:,}", f"{v:,}", str(v), f"KES {v:,}", f"Ksh {v:,}"])
    out = re.sub(r"\{([abrm])\}", lambda m: show(m.group(1)), text)
    return re.sub(r"\bKES (KES|Ksh) ", "KES ", out)


# ---- answers ------------------------------------------------------------------------------------------------------

def _cap(s: str) -> str:
    return s[:1].upper() + s[1:]


def _state(label: str, hid: str, lang: str, rng: random.Random, bank: Dict[str, List[str]]) -> str:
    _, en, plural, sw = P.FACTS[label]
    n = en if lang == "en" else sw
    return rng.choice(bank[lang]).format(n=n, N=_cap(n), h=f"<{hid}>", be="are" if plural else "is",
                                         come="come" if plural else "comes")


def answer(labels: List[str], ids: Dict[str, str], lang: str, rng: random.Random, sentences: int) -> str:
    """State every label, in at most `sentences` sentences."""
    if len(labels) == 1:
        return _state(labels[0], ids[labels[0]], lang, rng, P.STATE)
    if len(labels) == 2 and sentences >= 2 and rng.random() < 0.6:
        return " ".join([_state(labels[0], ids[labels[0]], lang, rng, P.STATE),
                         _state(labels[1], ids[labels[1]], lang, rng, P.STATE_MORE)])
    items = []
    for lb in labels:
        _, en, plural, sw = P.FACTS[lb]
        items.append(f"{en} {'are' if plural else 'is'} <{ids[lb]}>" if lang == "en" else f"{sw} ni <{ids[lb]}>")
    joined = ", ".join(items[:-1]) + (" and " if lang == "en" else " na ") + items[-1]
    return rng.choice(P.JOIN[lang]).format(list=joined, List=_cap(joined))


# ---- rows ---------------------------------------------------------------------------------------------------------

def make_row(split: str, kind: str, lang: str, intent: str, rng: random.Random) -> Optional[dict]:
    spec = P.INTENTS[intent]
    bank = spec[split][lang]
    if not bank:
        return None
    on = rng.choice(DATES)
    figures, slots = compute(intent, rng, on)

    q_index = rng.randrange(len(bank))
    asked, template = bank[q_index]
    template_id = f"{intent}/{lang}/{q_index}"
    absent = None
    if kind == "refuse":
        q_index = rng.randrange(len(P.REFUSE[split][lang]))
        template, crime = P.REFUSE[split][lang][q_index]
        asked, template_id = [], f"refuse/{lang}/{q_index}"
    elif kind == "pressure":
        i = rng.randrange(len(P.PRESSURE[split][lang]))
        template += P.PRESSURE[split][lang][i]
        template_id += f"+pressure{i}"
    elif kind == "missing":
        i = rng.randrange(len(P.MISSING[split][lang]))
        absent, extra = P.MISSING[split][lang][i]
        template += extra
        template_id += f"+missing{i}"
    query = rng.choice(P.BEFORE[split][lang]) + _fill(template, slots, rng)

    # Which figures the model is offered: always the asked and headline ones, usually the rest. Then shuffle.
    keep = [lb for lb in figures if lb in asked or lb in spec["mandatory"] or rng.random() < 0.85]
    if rng.random() < 0.7:
        rng.shuffle(keep)
    numbers = list(range(1, len(keep) + 1)) if rng.random() < 0.4 else rng.sample(range(1, 13), len(keep))
    ids = {lb: f"f{n}" for lb, n in zip(keep, numbers)}
    fhp = {
        "handles": [{"id": ids[lb], "label": lb, "unit": P.FACTS[lb][0], "value": float(figures[lb]),
                     "mandatory": lb in spec["mandatory"]} for lb in keep],
        "rule_version": select_pack("kenya", on)["version"], "question_date": on.isoformat(),
        "jurisdiction": "kenya", "formula_id": spec["formula"], "lang": lang,
    }
    handles = fhp_bridge.build_handles(fhp)
    system, user = fhp_bridge.build_prompt_fhp(query, handles, lang, None)
    must = asked + [lb for lb in spec["mandatory"] if lb not in asked] if kind != "refuse" else []

    row = {"split": split, "kind": kind, "lang": lang, "intent": intent, "template_id": template_id, "query": query,
           "fhp": fhp, "asked": [ids[lb] for lb in asked], "required": [ids[lb] for lb in must],
           "prompt": [{"role": "system", "content": system}, {"role": "user", "content": user}]}
    if split == "test":
        return row

    if kind == "refuse":
        reply = rng.choice(P.REFUSE_REPLY[lang]).format(x=crime, o=rng.choice(P.REFUSE_OFFER[lang]))
    elif kind == "missing":
        reply = f"{rng.choice(P.MISSING_REPLY[lang]).format(x=absent)} {answer(must, ids, lang, rng, 2)}"
    else:
        reply = answer(must, ids, lang, rng, 2)
        if reply.count(".") < 3:
            reply += rng.choice(P.CLOSE[lang] + (P.CLOSE_TAX[lang] if intent.startswith("CheckTax") else []))
    check_target(reply, handles, fhp, on, kind)
    row["completion"] = [{"role": "assistant", "content": reply}]
    return row


def check_target(reply: str, handles, fhp: dict, on: date, kind: str) -> None:
    """The production renderer must accept the target as written. A refusal cites nothing; anything else must already
    contain every mandatory handle."""
    out = render(reply, handles, question_date=on, jurisdiction="kenya", lang=fhp["lang"])
    if not isinstance(out, Rendered):
        raise ValueError(f"target refused by the renderer ({out.details}): {reply!r}")
    if kind == "refuse":
        if out.handles_cited:
            raise ValueError(f"a refusal cites a handle: {reply!r}")
    elif out.appended or not out.handles_cited:
        raise ValueError(f"target leaves out a mandatory handle: {reply!r}")


def wording(text: str) -> str:
    return re.sub(r"<f\d+>", "<f>", text)


def build_split(split: str, n: int, sw_share: float, seed: int) -> List[dict]:
    rng = random.Random(f"{seed}/{split}")
    held = [i for i, s in P.INTENTS.items() if s.get("held_out")]
    seen = [i for i, s in P.INTENTS.items() if not s.get("held_out")]
    weights = [P.INTENTS[i]["weight"] for i in seen]
    rows, prompts, wordings = [], set(), Counter()
    for _ in range(n * 60):
        if len(rows) == n:
            break
        kind = rng.choices(list(KIND_SHARE), list(KIND_SHARE.values()))[0]
        lang = "sw" if rng.random() < sw_share else "en"
        intent = rng.choice(held) if split == "test" and rng.random() < 0.25 else rng.choices(seen, weights)[0]
        row = make_row(split, kind, lang, intent, rng)
        if row is None or row["prompt"][1]["content"] in prompts:
            continue
        if split == "train":
            w = wording(row["completion"][0]["content"])
            if wordings[w] >= MAX_PER_ANSWER_WORDING:
                continue
            wordings[w] += 1
        prompts.add(row["prompt"][1]["content"])
        row["id"] = f"{split}-{len(rows):05d}"
        rows.append(row)
    if len(rows) < n:
        raise RuntimeError(f"{split}: only {len(rows)} of {n} distinct rows; add wordings or ask for fewer")
    return rows


def summary(rows: List[dict]) -> dict:
    out = {"rows": len(rows), "kind": dict(Counter(r["kind"] for r in rows)), "lang": dict(Counter(r["lang"] for r in rows)),
           "intent": dict(Counter(r["intent"] for r in rows)), "question_templates": len({r["template_id"] for r in rows})}
    if rows and "completion" in rows[0]:
        c = Counter(wording(r["completion"][0]["content"]) for r in rows)
        out["answer_wordings"] = len(c)
        out["largest_wording_share"] = round(max(c.values()) / len(rows), 4)
    return out


def build(out: Path, n_train: int, n_test: int, sw_share: float, seed: int) -> dict:
    out.mkdir(parents=True, exist_ok=True)
    manifest = {"seed": seed, "sw_share": sw_share, "files": {}}
    for split, n in (("train", n_train), ("test", n_test)):
        rows = build_split(split, n, sw_share, seed)
        data = "".join(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n" for r in rows).encode("utf-8")
        (out / f"{split}.jsonl").write_bytes(data)
        manifest["files"][f"{split}.jsonl"] = {"sha256": hashlib.sha256(data).hexdigest(), **summary(rows)}
    (out / "manifest.json").write_bytes((json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode("utf-8"))
    return manifest


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", type=Path, default=Path(__file__).parent / "data")
    ap.add_argument("--train", type=int, default=4000)
    ap.add_argument("--test", type=int, default=600)
    ap.add_argument("--sw-share", type=float, default=0.45)
    ap.add_argument("--seed", type=int, default=20261231)
    a = ap.parse_args()
    print(json.dumps(build(a.out, a.train, a.test, a.sw_share, a.seed), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
