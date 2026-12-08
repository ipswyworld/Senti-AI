#!/usr/bin/env python
"""
Dataset audit for the Senti-Shujaa synthetic SFT corpus (Stream 8, L-2 / A-36).

Question this answers honestly: how much *distinct* signal is in
data/senti_v2_{train,eval}.jsonl, and are the numbers in the assistant
answers actually right?  No GPU, no model, stdlib (+ numpy for MinHash,
already in requirements.txt).

Sections of the JSON report
  files            sha256 + row counts per input file (dataset hash, A-37)
  duplicates       exact duplicates (conversation / prompt / answer), train<->eval leakage
  near_duplicates  MinHash-LSH clusters over (prompt + answer body), Jaccard >= threshold
  templates        prompt / answer "skeleton" collapse (numbers -> <N>, proper nouns -> <W>)
  lengths          answer word-count distribution, overall and per domain
  language         English / Swahili / Sheng marker counts
  think_block      how much of the <think> reasoning is boilerplate
  numeric          recomputation of Kenyan tax / levy / loan figures with the FEE
                   Python calculators (models/senti_ml/tools/formulas/)

Usage
  python models/senti_ml/training/audit_dataset.py \
      --train models/senti_ml/training/data/senti_v2_train.jsonl \
      --eval  models/senti_ml/training/data/senti_v2_eval.jsonl \
      --out-json ai_lab/evaluations/dataset_audit.json \
      --out-md   ai_lab/evaluations/DATASET_AUDIT.md
"""
from __future__ import annotations

import argparse
import collections
import hashlib
import json
import math
import re
import statistics
import sys
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Callable, Iterable, Optional

REPO_ROOT = Path(__file__).resolve().parents[3]
TOOLS_DIR = REPO_ROOT / "models" / "senti_ml" / "tools"
DEFAULT_DATA_DIR = Path(__file__).resolve().parent / "data"

# --------------------------------------------------------------------------
# Loading / parsing
# --------------------------------------------------------------------------
THINK_RE = re.compile(r"^\s*<think>\s*(.*?)\s*</think>\s*", re.S)
# 1,234,567.89 | 1234567.89 | 12
NUM_RE = re.compile(r"\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?")
TITLE_RE = re.compile(r"\b[A-Z][a-z]+\b")
WORD_RE = re.compile(r"[a-z']+")


@dataclass
class Example:
    idx: int
    system: str
    user: str
    think: str
    answer: str  # visible answer, <think> block stripped
    domain: str
    intent: str


def parse_num(s: str) -> float:
    return float(s.replace(",", ""))


def split_think(text: str) -> tuple[str, str]:
    m = THINK_RE.match(text)
    if not m:
        return "", text.strip()
    return m.group(1), text[m.end():].strip()


def load_examples(path: Path, limit: Optional[int] = None) -> list[Example]:
    out: list[Example] = []
    with open(path, encoding="utf-8") as fh:
        for i, line in enumerate(fh):
            if limit is not None and i >= limit:
                break
            line = line.strip()
            if not line:
                continue
            msgs = json.loads(line)["messages"]
            by_role = {m["role"]: m["content"] for m in msgs}
            think, answer = split_think(by_role.get("assistant", ""))
            dm = re.search(r"Domain:\s*(\S+)", think)
            im = re.search(r"Intent:\s*(\S+)", think)
            out.append(Example(
                idx=i,
                system=by_role.get("system", ""),
                user=by_role.get("user", ""),
                think=think,
                answer=answer,
                domain=dm.group(1) if dm else "unknown",
                intent=im.group(1) if im else "unknown",
            ))
    return out


def file_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _h(*parts: str) -> str:
    return hashlib.sha1("\x1f".join(parts).encode("utf-8")).hexdigest()


# --------------------------------------------------------------------------
# Normalisation / skeletons
# --------------------------------------------------------------------------
def norm_text(t: str) -> str:
    return re.sub(r"\s+", " ", re.sub(r"[^\w\s]", " ", t.lower())).strip()


def mask_numbers(t: str) -> str:
    return NUM_RE.sub("<N>", t)


class EntityMasker:
    """
    Masks proper nouns (names, towns, banks) with <W>.  A Title-case token is
    treated as a proper noun only if its lowercase form never occurs anywhere
    in the corpus text it is built from (so "Calculate"/"How" stay, "Wafula"
    goes).  The first token of a text is never masked.  This over-collapses a
    little (e.g. "Kenya" is masked too) which is fine: it only merges texts
    that differ solely in a capitalised slot.
    """

    def __init__(self, texts: Iterable[str]):
        self.lower_vocab: set[str] = set()
        for t in texts:
            self.lower_vocab.update(WORD_RE.findall(t))

    def mask(self, t: str) -> str:
        def rep(m: re.Match) -> str:
            if m.start() == 0:
                return m.group(0)
            return m.group(0) if m.group(0).lower() in self.lower_vocab else "<W>"
        return TITLE_RE.sub(rep, t)


def skeleton_stats(skels: list[str]) -> dict:
    n = len(skels)
    if n == 0:
        return {"rows": 0}
    c = collections.Counter(skels)
    distinct = len(c)
    probs = [v / n for v in c.values()]
    entropy = -sum(p * math.log(p) for p in probs)
    top = c.most_common(1)[0][1]
    top10 = sum(v for _, v in c.most_common(10))
    in_big = sum(v for v in c.values() if v >= 100)
    return {
        "rows": n,
        "distinct": distinct,
        "rows_per_skeleton": round(n / distinct, 2),
        "effective_templates": round(math.exp(entropy), 1),  # perplexity
        "top1_share": round(top / n, 4),
        "top10_share": round(top10 / n, 4),
        "share_in_skeletons_with_100plus_rows": round(in_big / n, 4),
        "singleton_skeletons": sum(1 for v in c.values() if v == 1),
    }


# --------------------------------------------------------------------------
# Duplicates
# --------------------------------------------------------------------------
def exact_duplicates(train: list[Example], evals: list[Example]) -> dict:
    def dup_stats(keys: list[str]) -> dict:
        c = collections.Counter(keys)
        return {
            "rows": len(keys),
            "unique": len(c),
            "duplicate_rows": len(keys) - len(c),
            "duplicate_rate": round((len(keys) - len(c)) / max(1, len(keys)), 4),
            "max_copies": max(c.values()) if c else 0,
        }

    out = {
        "train_conversation": dup_stats([_h(e.user, e.think, e.answer) for e in train]),
        "train_prompt": dup_stats([_h(e.user) for e in train]),
        "train_answer": dup_stats([_h(e.answer) for e in train]),
    }
    if evals:
        out["eval_conversation"] = dup_stats([_h(e.user, e.think, e.answer) for e in evals])
        tr_prompts = {_h(e.user) for e in train}
        tr_conv = {_h(e.user, e.think, e.answer) for e in train}
        tr_ans = {_h(e.answer) for e in train}
        n = len(evals)
        lp = sum(1 for e in evals if _h(e.user) in tr_prompts)
        lc = sum(1 for e in evals if _h(e.user, e.think, e.answer) in tr_conv)
        la = sum(1 for e in evals if _h(e.answer) in tr_ans)
        out["train_eval_leakage"] = {
            "eval_rows": n,
            "eval_prompt_in_train": lp, "eval_prompt_in_train_rate": round(lp / n, 4),
            "eval_conversation_in_train": lc, "eval_conversation_in_train_rate": round(lc / n, 4),
            "eval_answer_in_train": la, "eval_answer_in_train_rate": round(la / n, 4),
        }
    return out


# --------------------------------------------------------------------------
# Near-duplicates (MinHash + LSH, numpy)
# --------------------------------------------------------------------------
def _shingles(text: str, k: int = 3) -> set[int]:
    toks = WORD_RE.findall(text.lower()) or ["<empty>"]
    if len(toks) < k:
        return {zlib.crc32(" ".join(toks).encode())}
    return {zlib.crc32(" ".join(toks[i:i + k]).encode()) for i in range(len(toks) - k + 1)}


def near_duplicate_clusters(texts: list[str], threshold: float = 0.8,
                            num_perm: int = 64, bands: int = 16, seed: int = 7) -> dict:
    """
    Greedy leader clustering over MinHash-LSH candidates (estimated Jaccard from
    64-permutation signatures, std. error about 0.05).  A row counts as a
    near-duplicate only if it is >= threshold similar to an earlier cluster
    leader, so the removable-row count is conservative (no transitive chaining).
    """
    try:
        import numpy as np
    except ImportError:  # pragma: no cover
        return {"skipped": "numpy not installed"}
    n = len(texts)
    if n == 0:
        return {"rows": 0}
    rows_per_band = num_perm // bands
    rng = np.random.RandomState(seed)
    P = np.uint64((1 << 32) - 5)
    a = rng.randint(1, 1 << 31, size=num_perm).astype(np.uint64)[:, None]
    b = rng.randint(0, 1 << 31, size=num_perm).astype(np.uint64)[:, None]
    sig = np.empty((n, num_perm), dtype=np.uint64)
    for i, t in enumerate(texts):
        h = np.fromiter(_shingles(t), dtype=np.uint64)
        sig[i] = ((a * h[None, :] + b) % P).min(axis=1)

    # Leader clustering: a row is a duplicate only if its estimated Jaccard with a
    # cluster *representative* (first-seen member) is >= threshold. No transitive
    # chaining, so clusters cannot drift apart through A~B, B~C.
    band_index: list[dict[bytes, list[int]]] = [dict() for _ in range(bands)]
    assigned = list(range(n))
    for i in range(n):
        keys = [sig[i, k * rows_per_band:(k + 1) * rows_per_band].tobytes() for k in range(bands)]
        cands: set[int] = set()
        for k in range(bands):
            cands.update(band_index[k].get(keys[k], ()))
        leader = None
        for j in sorted(cands):
            if float((sig[j] == sig[i]).mean()) >= threshold:
                leader = j
                break
        if leader is None:
            for k in range(bands):
                band_index[k].setdefault(keys[k], []).append(i)
        else:
            assigned[i] = leader

    sizes = collections.Counter(assigned)
    clusters = [s for s in sizes.values() if s > 1]
    return {
        "rows": n,
        "jaccard_threshold": threshold,
        "num_perm": num_perm,
        "clusters_with_2plus_rows": len(clusters),
        "rows_in_clusters": sum(clusters),
        "removable_rows_lower_bound": sum(s - 1 for s in clusters),
        "removable_rate_lower_bound": round(sum(s - 1 for s in clusters) / n, 4),
        "largest_cluster": max(clusters) if clusters else 1,
    }


# --------------------------------------------------------------------------
# Templates
# --------------------------------------------------------------------------
def template_collapse(train: list[Example], evals: list[Example]) -> dict:
    prompt_masker = EntityMasker(e.user for e in train)
    ans_masker = EntityMasker(e.answer for e in train)

    def p_l1(e): return mask_numbers(e.user)
    def p_l2(e): return prompt_masker.mask(mask_numbers(e.user))
    def a_l2(e): return ans_masker.mask(mask_numbers(e.answer))

    by_dom: dict[str, list[Example]] = collections.defaultdict(list)
    for e in train:
        by_dom[e.domain].append(e)

    per_domain = {}
    for dom, es in sorted(by_dom.items()):
        per_domain[dom] = {
            "rows": len(es),
            "prompt_skeletons_numbers_masked": len({p_l1(e) for e in es}),
            "prompt_skeletons_numbers_and_names_masked": len({p_l2(e) for e in es}),
            "answer_skeletons_numbers_and_names_masked": len({a_l2(e) for e in es}),
            "answer_skeleton_top1_share": round(
                collections.Counter(a_l2(e) for e in es).most_common(1)[0][1] / len(es), 4),
        }

    out = {
        "method": ("L1 = numbers -> <N>. L2 = L1 plus corpus-derived proper nouns -> <W> "
                   "(over-collapses slightly; treat L2 counts as a lower bound on template count)."),
        "overall": {
            "prompt_L1": skeleton_stats([p_l1(e) for e in train]),
            "prompt_L2": skeleton_stats([p_l2(e) for e in train]),
            "answer_L2": skeleton_stats([a_l2(e) for e in train]),
        },
        "per_domain": per_domain,
    }
    if evals:
        tr_p2 = {p_l2(e) for e in train}
        tr_a2 = {a_l2(e) for e in train}
        n = len(evals)
        sp = sum(1 for e in evals if p_l2(e) in tr_p2)
        sa = sum(1 for e in evals if a_l2(e) in tr_a2)
        both = sum(1 for e in evals if p_l2(e) in tr_p2 and a_l2(e) in tr_a2)
        out["train_eval_template_overlap"] = {
            "eval_rows": n,
            "eval_prompt_skeleton_seen_in_train": sp, "rate": round(sp / n, 4),
            "eval_answer_skeleton_seen_in_train": sa, "answer_rate": round(sa / n, 4),
            "both_seen_in_train": both, "both_rate": round(both / n, 4),
        }
    return out


# --------------------------------------------------------------------------
# Lengths
# --------------------------------------------------------------------------
def _pct(sorted_vals: list[int], q: float) -> float:
    if not sorted_vals:
        return 0.0
    k = min(len(sorted_vals) - 1, max(0, int(round(q * (len(sorted_vals) - 1)))))
    return float(sorted_vals[k])


def length_distribution(train: list[Example]) -> dict:
    def summarize(vals: list[int]) -> dict:
        s = sorted(vals)
        return {
            "n": len(s), "mean": round(statistics.fmean(s), 1) if s else 0,
            "p5": _pct(s, .05), "p25": _pct(s, .25), "median": _pct(s, .5),
            "p75": _pct(s, .75), "p95": _pct(s, .95), "max": s[-1] if s else 0,
        }

    words = [len(e.answer.split()) for e in train]
    bins = [(0, 10), (11, 25), (26, 50), (51, 100), (101, 200), (201, 10 ** 9)]
    hist = {}
    for lo, hi in bins:
        label = f"{lo}-{hi}" if hi < 10 ** 9 else f"{lo}+"
        hist[label] = sum(1 for w in words if lo <= w <= hi)
    per_dom = collections.defaultdict(list)
    for e, w in zip(train, words):
        per_dom[e.domain].append(w)
    return {
        "answer_words": summarize(words),
        "answer_words_histogram": hist,
        "think_words": summarize([len(e.think.split()) for e in train]),
        "answers_under_30_words_rate": round(sum(1 for w in words if w < 30) / max(1, len(words)), 4),
        "per_domain_median_words": {d: _pct(sorted(v), .5) for d, v in sorted(per_dom.items())},
    }


# --------------------------------------------------------------------------
# Language mix
# --------------------------------------------------------------------------
# Distinctive markers only. "riba" is deliberately excluded: it is an English
# loanword in Islamic-finance prompts. Short function words (ni, na, wa, ya)
# are excluded because they collide with English/names.
SW_MARKERS = frozenset("""
siwezi naweza nawezaje ninaweza nifundishe eleza tafadhali habari asante jinsi
gani ndio hapana sijui biashara benki akiba mshahara faida deni ushuru kodi
mapato pesa mkopo hela nataka ninataka nina yangu wangu yako kwenye lakini
sana kila kama nini maana kuweka kupata kulipa kuficha rushwa hongo uongo
mfumuko bei thamani sheria njia halali michango bima uzeeni kukwepa kuepa
""".split())
SHENG_MARKERS = frozenset("""
mbao doh buda fiti poa manze msee wasee ganji cheche kubamba mtaa nduthi
dem jamaa mzee bro sasa vipi niaje uko wapi kuchoma mingi maze ngware
""".split())
# Sheng markers that are ordinary English words are dropped: only unambiguous ones stay.
SHENG_MARKERS = SHENG_MARKERS - {"bro", "dem", "sasa", "jamaa", "mzee", "vipi", "uko", "wapi", "mingi"}


def classify_language(text: str) -> str:
    toks = set(WORD_RE.findall(text.lower()))
    sw = len(toks & SW_MARKERS)
    sh = len(toks & SHENG_MARKERS)
    if sh >= 1 and (sw >= 1 or sh >= 2):
        return "sheng"
    if sw >= 2:
        return "swahili"
    return "english"


def language_mix(train: list[Example], evals: list[Example]) -> dict:
    def mix(es: list[Example]) -> dict:
        c = collections.Counter(classify_language(e.user) for e in es)
        tagged = collections.Counter()
        for e in es:
            m = re.search(r"Language:\s*(\w+)", e.think)
            if m:
                tagged[m.group(1)] += 1
        n = max(1, len(es))
        return {
            "rows": len(es),
            "prompt_language_by_markers": dict(c),
            "prompt_language_rate": {k: round(v / n, 5) for k, v in c.items()},
            "think_block_language_tag": dict(tagged),
        }
    out = {"train": mix(train)}
    if evals:
        out["eval"] = mix(evals)
    sw_examples = [e.user for e in train if classify_language(e.user) != "english"][:5]
    out["train_non_english_prompt_samples"] = sw_examples
    return out


# --------------------------------------------------------------------------
# <think> block
# --------------------------------------------------------------------------
def think_analysis(train: list[Example]) -> dict:
    boiler = "Applying standard Kenyan financial/regulatory knowledge"
    n = max(1, len(train))
    generic = sum(1 for e in train if boiler in e.think)
    intents = collections.Counter(e.intent for e in train)
    refusals = sum(1 for e in train if "Safety Trigger" in e.think)
    return {
        "think_is_boilerplate_rows": generic,
        "think_is_boilerplate_rate": round(generic / n, 4),
        "intent_distribution": dict(intents.most_common()),
        "generalquery_rate": round(intents.get("GeneralQuery", 0) / n, 4),
        "safety_refusal_rows": refusals,
        "safety_refusal_rate": round(refusals / n, 5),
        "rows_without_think_block": sum(1 for e in train if not e.think),
    }


# --------------------------------------------------------------------------
# Numeric correctness (FEE recomputation)
# --------------------------------------------------------------------------
def load_fee_dispatch() -> dict:
    if str(TOOLS_DIR) not in sys.path:
        sys.path.insert(0, str(TOOLS_DIR))
    from formulas.financial_calculator import calculator  # type: ignore
    return calculator.dispatch


@dataclass
class Check:
    """One recomputation. ok=None means the example was not applicable."""
    name: str
    ok: Optional[bool]
    expected: object = None
    actual: object = None
    reason: str = ""


def _close(a: float, b: float, tol: float = 0.011) -> bool:
    return abs(a - b) <= tol


KES = r"KES\s*(" + NUM_RE.pattern + r")"

RE_PAYE = re.compile(r"gross monthly salary of " + KES + r",? PAYE is computed.*?Approximate PAYE payable:\s*" + KES, re.S)
RE_VAT = re.compile(r"On an invoice of " + KES + r",? VAT due is " + KES + r" x (\d+(?:\.\d+)?)% = " + KES)
RE_TOT = re.compile(r"annual turnover of " + KES + r" is at or below.*?" + KES + r" x (\d+(?:\.\d+)?)% = " + KES, re.S)
RE_TOT_ABOVE = re.compile(r"Annual turnover of " + KES + r" exceeds the KES 25,000,000 Turnover Tax threshold")
RE_WHT = re.compile(r"Withholding tax on a " + KES + r" payment to (?:a |an )?(.*?) is charged at (\d+(?:\.\d+)?)%: " + KES + r" x (\d+(?:\.\d+)?)% = " + KES)
RE_CGT = re.compile(r"Capital Gains Tax in Kenya is charged at (\d+(?:\.\d+)?)% of the net gain\. On a gain of " + KES + r",? CGT due is " + KES + r" x (\d+(?:\.\d+)?)% = " + KES)
RE_NSSF = re.compile(r"gross monthly salary of " + KES + r",? the employee's share is approximately " + KES)
RE_EMI1 = re.compile(r"On a " + KES + r" reducing-balance loan at (\d+(?:\.\d+)?)% p\.a\. over (\d+) years,? the approximate monthly installment is " + KES + r", for a total repayment of about " + KES)
RE_EMI2 = re.compile(r"rate of (\d+(?:\.\d+)?)% p\.a\. reducing balance, borrowing " + KES + r" over (\d+) years gives an approximate monthly installment of " + KES + r" \(about " + KES + r" total\)")
RE_MARGIN = re.compile(r"With revenue of " + KES + r" and expenses of " + KES + r",? net profit is " + KES + r", giving a net profit margin of (\d+(?:\.\d+)?)%")
RE_AXB = re.compile(KES + r" x (\d+(?:\.\d+)?)% = " + KES)
RE_FEE_EMI = re.compile(r"Inputs: principal=(\d+(?:\.\d+)?), rate=(\d+(?:\.\d+)?)%, months=(\d+).*?EMI = (\d+(?:\.\d+)?)", re.S)
RE_PAYROLL = re.compile(
    r"gross_salary=(\d+(?:\.\d+)?).*?NSSF: KES (\d+(?:\.\d+)?).*?SHA \(SHIF\): KES (\d+(?:\.\d+)?)"
    r".*?Housing Levy: KES (\d+(?:\.\d+)?).*?Final PAYE: KES (\d+(?:\.\d+)?).*?Net Salary: KES (\d+(?:\.\d+)?)", re.S)
RE_FEE_VAT = re.compile(r"Exclusive amount: KES (\d+(?:\.\d+)?).*?VAT rate: (\d+(?:\.\d+)?)%.*?VAT amount = .*?= (\d+(?:\.\d+)?)", re.S)
RE_FEE_TOT = re.compile(r"Revenue: KES (\d+(?:\.\d+)?).*?TOT rate: (\d+(?:\.\d+)?)%.*?TOT = .*?= (\d+(?:\.\d+)?)", re.S)

WHT_TYPES = [("professional", "professional_fees"), ("consult", "professional_fees"),
             ("rent", "rent"), ("dividend", "dividends"), ("interest", "interest"),
             ("royalt", "royalties"), ("management", "management_fees"),
             ("contract", "contractual_fees")]


def make_checkers(fee: dict) -> list[Callable[[Example], list[Check]]]:
    paye, nssf, shif, housing = fee["paye"], fee["nssf"], fee["shif_deduction"], fee["housing_levy"]
    vat, tot, wht = fee["vat_kenya"], fee["turnover_tax_kenya"], fee["withholding_tax_kenya"]
    cgt, emi = fee["calc_capital_gains_tax_property"], fee["loan_emi"]

    def c_paye(e: Example) -> list[Check]:
        m = RE_PAYE.search(e.answer)
        if not m:
            return []
        sal, val = parse_num(m.group(1)), parse_num(m.group(2))
        exp = paye(sal)["net_tax"]
        return [Check("paye.template_net_tax", _close(val, exp), exp, val,
                      "" if _close(val, exp) else "PAYE differs from FEE paye_kenya_2024")]

    def c_vat(e: Example) -> list[Check]:
        m = RE_VAT.search(e.answer)
        if not m:
            return []
        base, val, rate = parse_num(m.group(1)), parse_num(m.group(4)), float(m.group(3))
        exp = vat(base, vat_inclusive=False)["vat_collected"]  # the template states the net base (VAT on top)
        return [
            Check("vat.template_amount", _close(val, exp), exp, val),
            Check("vat.template_rate_is_16pct", rate == 16.0, 16.0, rate),
        ]

    def c_tot(e: Example) -> list[Check]:
        out: list[Check] = []
        m = RE_TOT.search(e.answer)
        if m:
            rev, val = parse_num(m.group(1)), parse_num(m.group(4))
            r = tot(rev)
            if not r.get("applicable"):
                out.append(Check("tot.template_amount", False, "not applicable", val,
                                 "FEE says TOT not applicable (" + r.get("reason", "") + ")"))
            else:
                out.append(Check("tot.template_amount", _close(val, r["annual_tax"]), r["annual_tax"], val))
        m = RE_TOT_ABOVE.search(e.answer)
        if m:
            r = tot(parse_num(m.group(1)))
            out.append(Check("tot.above_25m_not_eligible", not r.get("applicable"), False, r.get("applicable")))
        m = RE_FEE_TOT.search(e.think)
        if m:
            monthly, val = parse_num(m.group(1)), parse_num(m.group(3))
            r = tot(monthly * 12)  # FEE ToT works on annual revenue
            if not r.get("applicable"):
                out.append(Check("tot.fee_trace_monthly_revenue", False, "not applicable", val,
                                 f"FEE says TOT not applicable on annualised revenue {monthly*12:,.0f} ({r.get('reason','')})"))
            else:
                out.append(Check("tot.fee_trace_monthly_revenue", _close(val, r["monthly_tax"]), r["monthly_tax"], val))
        return out

    def c_wht(e: Example) -> list[Check]:
        m = RE_WHT.search(e.answer)
        if not m:
            return []
        base, desc, val = parse_num(m.group(1)), m.group(2).lower(), parse_num(m.group(6))
        ptype = next((t for k, t in WHT_TYPES if k in desc), None)
        if ptype is None:
            return [Check("wht.template_amount", None, reason="unmapped payment type: " + desc)]
        exp = wht(base, ptype)["wht_amount"]
        return [Check("wht.template_amount", _close(val, exp), exp, val)]

    def c_cgt(e: Example) -> list[Check]:
        m = RE_CGT.search(e.answer)
        if not m:
            return []
        gain, val = parse_num(m.group(2)), parse_num(m.group(5))
        exp = cgt(gain, 0)["cgt_payable"]
        return [Check("cgt.template_amount", _close(val, exp), exp, val)]

    def c_nssf(e: Example) -> list[Check]:
        m = RE_NSSF.search(e.answer)
        if not m:
            return []
        sal, val = parse_num(m.group(1)), parse_num(m.group(2))
        exp = nssf(sal)["total_employee_deduction"]
        return [Check("nssf.template_employee_share", _close(val, exp), exp, val,
                      "" if _close(val, exp) else "NSSF differs from FEE calc_nssf_tier_1_and_2 (7,000/36,000 limits)")]

    def c_emi(e: Example) -> list[Check]:
        out: list[Check] = []
        m = RE_EMI1.search(e.answer)
        if m:
            p, r, y, val, tot_pay = parse_num(m.group(1)), float(m.group(2)), int(m.group(3)), parse_num(m.group(4)), parse_num(m.group(5))
            f = emi(p, r / 100, y * 12)
            out.append(Check("emi.template_monthly", _close(val, f["emi"]), f["emi"], val))
            out.append(Check("emi.template_total", _close(tot_pay, f["total_payment"], 1.0), f["total_payment"], tot_pay))
        m = RE_EMI2.search(e.answer)
        if m:
            r, p, y, val, tot_pay = float(m.group(1)), parse_num(m.group(2)), int(m.group(3)), parse_num(m.group(4)), parse_num(m.group(5))
            f = emi(p, r / 100, y * 12)
            out.append(Check("emi.template_monthly", _close(val, f["emi"]), f["emi"], val))
            out.append(Check("emi.template_total", _close(tot_pay, f["total_payment"], 1.0), f["total_payment"], tot_pay))
        m = RE_FEE_EMI.search(e.think)
        if m:
            p, r, mo, val = parse_num(m.group(1)), float(m.group(2)), int(m.group(3)), float(m.group(4))
            f = emi(p, r / 100, mo)
            out.append(Check("emi.fee_trace", _close(val, f["emi"]), f["emi"], val))
        return out

    def c_payroll(e: Example) -> list[Check]:
        m = RE_PAYROLL.search(e.think)
        if not m:
            return []
        gross, d_nssf, d_shif, d_hl, d_paye, d_net = (float(x) for x in m.groups())
        f_nssf = nssf(gross)["total_employee_deduction"]
        f_shif = shif(gross)["shif_deduction"]
        f_hl = housing(gross)["employee_deduction"]
        # Dataset PAYE convention: taxable pay = gross less (its own) NSSF; also accept
        # plain gross. Compare against the FEE calculator under both conventions.
        f_paye_gross = paye(gross)["net_tax"]
        f_paye_taxable = paye(gross - f_nssf)["net_tax"]
        paye_ok = _close(d_paye, f_paye_gross) or _close(d_paye, f_paye_taxable)
        net_ok = _close(d_net, gross - (d_paye + d_nssf + d_shif + d_hl))
        return [
            Check("payroll.nssf", _close(d_nssf, f_nssf), f_nssf, d_nssf,
                  "" if _close(d_nssf, f_nssf) else "dataset NSSF implies old 6,000/18,000 limits"),
            Check("payroll.shif", _close(d_shif, f_shif), f_shif, d_shif),
            Check("payroll.housing_levy", _close(d_hl, f_hl), f_hl, d_hl),
            Check("payroll.paye", paye_ok, {"on_gross": f_paye_gross, "on_gross_less_fee_nssf": f_paye_taxable}, d_paye,
                  "" if paye_ok else "PAYE matches neither gross nor gross-less-FEE-NSSF (dataset taxable pay uses its stale NSSF)"),
            Check("payroll.net_salary_internally_consistent", net_ok, gross - (d_paye + d_nssf + d_shif + d_hl), d_net),
        ]

    def c_fee_vat(e: Example) -> list[Check]:
        m = RE_FEE_VAT.search(e.think)
        if not m:
            return []
        base, rate, val = float(m.group(1)), float(m.group(2)), float(m.group(3))
        exp = vat(base * (1 + rate / 100), rate / 100)["vat_collected"]
        return [Check("vat.fee_trace_amount", _close(val, exp), exp, val)]

    def c_margin(e: Example) -> list[Check]:
        m = RE_MARGIN.search(e.answer)
        if not m:
            return []
        rev, exp_, prof, margin = parse_num(m.group(1)), parse_num(m.group(2)), parse_num(m.group(3)), float(m.group(4))
        return [
            Check("margin.profit_equals_rev_minus_exp", _close(prof, rev - exp_), rev - exp_, prof),
            Check("margin.percent", _close(margin, prof / rev * 100, 0.011), round(prof / rev * 100, 2), margin),
        ]

    def c_axb(e: Example) -> list[Check]:
        out = []
        for m in RE_AXB.finditer(e.answer):
            a, r, b = parse_num(m.group(1)), float(m.group(2)), parse_num(m.group(3))
            out.append(Check("arithmetic.A_x_pct_equals_B", _close(a * r / 100, b), round(a * r / 100, 2), b))
        return out

    return [c_paye, c_vat, c_tot, c_wht, c_cgt, c_nssf, c_emi, c_payroll, c_fee_vat, c_margin, c_axb]


def numeric_audit(train: list[Example], max_examples_per_check: int = 4) -> dict:
    fee = load_fee_dispatch()
    checkers = make_checkers(fee)
    stats: dict[str, dict] = {}
    for e in train:
        for chk_fn in checkers:
            for c in chk_fn(e):
                s = stats.setdefault(c.name, {"checked": 0, "match": 0, "mismatch": 0, "skipped": 0,
                                              "mismatch_reasons": collections.Counter(), "examples": []})
                if c.ok is None:
                    s["skipped"] += 1
                    continue
                s["checked"] += 1
                if c.ok:
                    s["match"] += 1
                else:
                    s["mismatch"] += 1
                    if c.reason:
                        s["mismatch_reasons"][c.reason[:90]] += 1
                    if len(s["examples"]) < max_examples_per_check:
                        s["examples"].append({"row": e.idx, "prompt": e.user[:160],
                                              "expected": c.expected, "actual": c.actual, "note": c.reason[:120]})
    for s in stats.values():
        s["mismatch_rate"] = round(s["mismatch"] / s["checked"], 4) if s["checked"] else None
        s["mismatch_reasons"] = dict(s["mismatch_reasons"])
    tot_checked = sum(s["checked"] for s in stats.values())
    tot_mis = sum(s["mismatch"] for s in stats.values())

    # rows that mention the statutory deductions the task cares about
    def mentions(rx: str) -> int:
        r = re.compile(rx, re.I)
        return sum(1 for e in train if r.search(e.user))
    coverage = {
        "prompts_mentioning_PAYE": mentions(r"\bPAYE\b"),
        "prompts_mentioning_VAT": mentions(r"\bVAT\b"),
        "prompts_mentioning_NSSF": mentions(r"\bNSSF\b"),
        "prompts_mentioning_SHIF_or_SHA": mentions(r"\bSHIF\b|\bSHA\b"),
        "prompts_mentioning_housing_levy": mentions(r"housing levy"),
        "note": "No standalone SHIF or housing-levy question exists; those figures appear only in the 9-row payroll breakdown template.",
    }
    # realism of PAYE salary amounts
    sal = [parse_num(m.group(1)) for e in train if (m := RE_PAYE.search(e.answer))]
    realism = {}
    if sal:
        s = sorted(sal)
        realism = {
            "paye_template_rows": len(s),
            "median_gross_monthly_salary": s[len(s) // 2],
            "share_above_KES_500k_per_month": round(sum(1 for x in s if x > 500_000) / len(s), 3),
            "distinct_salary_values": len(set(s)),
        }
    return {
        "fee_source": "models/senti_ml/tools/formulas (financial_calculator.calculator.dispatch)",
        "total_checks": tot_checked,
        "total_mismatches": tot_mis,
        "overall_mismatch_rate": round(tot_mis / tot_checked, 4) if tot_checked else None,
        "checks": dict(sorted(stats.items())),
        "coverage": coverage,
        "paye_salary_realism": realism,
    }


# --------------------------------------------------------------------------
# Orchestration / reporting
# --------------------------------------------------------------------------
def run_audit(train_path: Path, eval_path: Optional[Path], limit: Optional[int] = None,
              near_dup_threshold: float = 0.8, skip_near_dup: bool = False) -> dict:
    train = load_examples(train_path, limit)
    evals = load_examples(eval_path, limit) if eval_path and eval_path.exists() else []
    report: dict = {
        "schema": "senti.dataset_audit.v1",
        "files": {
            "train": {"path": str(train_path), "sha256": file_sha256(train_path), "rows": len(train)},
        },
        "limit": limit,
    }
    if evals:
        report["files"]["eval"] = {"path": str(eval_path), "sha256": file_sha256(eval_path), "rows": len(evals)}
    report["duplicates"] = exact_duplicates(train, evals)
    if not skip_near_dup:
        report["near_duplicates"] = near_duplicate_clusters(
            [e.user + " || " + e.answer for e in train], threshold=near_dup_threshold)
    report["templates"] = template_collapse(train, evals)
    report["lengths"] = length_distribution(train)
    report["language"] = language_mix(train, evals)
    report["think_block"] = think_analysis(train)
    report["numeric"] = numeric_audit(train)
    return report


def render_markdown(r: dict) -> str:
    f = r["files"]
    d = r["duplicates"]
    t = r["templates"]
    tr = f["train"]["rows"]
    L: list[str] = []
    L.append("# Senti-Shujaa SFT dataset audit")
    L.append("")
    L.append("Generated by `models/senti_ml/training/audit_dataset.py` (no GPU, no model). "
             "Full numbers: `dataset_audit.json`.")
    L.append("")
    L.append(f"- train: {tr:,} rows, sha256 `{f['train']['sha256'][:16]}...`")
    if "eval" in f:
        L.append(f"- eval: {f['eval']['rows']:,} rows, sha256 `{f['eval']['sha256'][:16]}...`")
    L.append("")
    L.append("## Headline")
    L.append("")
    o = t["overall"]
    L.append(f"- Prompt skeletons (numbers masked): **{o['prompt_L1']['distinct']:,}** distinct for {tr:,} rows; "
             f"with proper nouns also masked: **{o['prompt_L2']['distinct']:,}**.")
    L.append(f"- Answer skeletons (numbers + names masked): **{o['answer_L2']['distinct']:,}** distinct; "
             f"effective number of answer templates {o['answer_L2']['effective_templates']}; "
             f"{o['answer_L2']['share_in_skeletons_with_100plus_rows']:.0%} of rows sit in a skeleton shared by 100+ rows.")
    L.append(f"- Exact duplicates: {d['train_conversation']['duplicate_rows']:,} conversations "
             f"({d['train_conversation']['duplicate_rate']:.2%}); duplicate answers "
             f"{d['train_answer']['duplicate_rows']:,} ({d['train_answer']['duplicate_rate']:.1%}).")
    if "near_duplicates" in r and "removable_rows_lower_bound" in r["near_duplicates"]:
        nd = r["near_duplicates"]
        L.append(f"- Near-duplicates (MinHash Jaccard >= {nd['jaccard_threshold']}): about "
                 f"{nd['removable_rows_lower_bound']:,} rows ({nd['removable_rate_lower_bound']:.1%}) removable; "
                 f"largest cluster {nd['largest_cluster']:,} rows.")
    if "train_eval_leakage" in d:
        lk = d["train_eval_leakage"]
        L.append(f"- Train/eval leakage: {lk['eval_prompt_in_train_rate']:.1%} of eval prompts and "
                 f"{lk['eval_answer_in_train_rate']:.1%} of eval answers appear verbatim in train; "
                 f"{t['train_eval_template_overlap']['both_rate']:.1%} of eval rows share BOTH prompt and answer skeleton with train.")
    tb = r["think_block"]
    L.append(f"- `<think>` blocks are boilerplate in {tb['think_is_boilerplate_rate']:.1%} of rows; "
             f"intent label is `GeneralQuery` in {tb['generalquery_rate']:.1%}; safety refusals are "
             f"{tb['safety_refusal_rows']} rows ({tb['safety_refusal_rate']:.3%}).")
    lg = r["language"]["train"]["prompt_language_by_markers"]
    L.append(f"- Language (marker-based prompt classification): {dict(lg)} - Swahili/Sheng is effectively absent.")
    n = r["numeric"]
    L.append(f"- Numeric recomputation with FEE calculators: **{n['total_mismatches']:,} mismatches out of {n['total_checks']:,} checks**.")
    L.append("")
    L.append("## Template collapse per domain (train)")
    L.append("")
    L.append("| domain | rows | prompt skeletons (L1) | prompt skeletons (L2) | answer skeletons (L2) | top answer template share |")
    L.append("|---|---:|---:|---:|---:|---:|")
    for dom, s in t["per_domain"].items():
        L.append(f"| {dom} | {s['rows']:,} | {s['prompt_skeletons_numbers_masked']:,} | "
                 f"{s['prompt_skeletons_numbers_and_names_masked']:,} | "
                 f"{s['answer_skeletons_numbers_and_names_masked']:,} | {s['answer_skeleton_top1_share']:.1%} |")
    L.append("")
    ln = r["lengths"]["answer_words"]
    L.append("## Answer length (words)")
    L.append("")
    L.append(f"mean {ln['mean']}, p5 {ln['p5']:.0f}, median {ln['median']:.0f}, p95 {ln['p95']:.0f}, max {ln['max']}. "
             f"{r['lengths']['answers_under_30_words_rate']:.1%} of answers are under 30 words. "
             f"Histogram: {r['lengths']['answer_words_histogram']}.")
    L.append("")
    L.append("## Numeric correctness (recomputed with FEE)")
    L.append("")
    L.append("| check | checked | mismatches | rate | main reason |")
    L.append("|---|---:|---:|---:|---|")
    for name, s in n["checks"].items():
        if not s["checked"]:
            continue
        reason = next(iter(s["mismatch_reasons"]), "")
        L.append(f"| {name} | {s['checked']:,} | {s['mismatch']:,} | {s['mismatch_rate']:.1%} | {reason} |")
    L.append("")
    L.append(f"Coverage: {n['coverage']['note']} Prompt counts: {{"
             + ", ".join(f"{k.replace('prompts_mentioning_', '')}: {v}" for k, v in n["coverage"].items() if k != "note") + "}.")
    if n.get("paye_salary_realism"):
        pr = n["paye_salary_realism"]
        L.append(f"PAYE prompts: {pr['paye_template_rows']:,} rows but only {pr['distinct_salary_values']} distinct "
                 f"salaries; median KES {pr['median_gross_monthly_salary']:,.0f}/month; "
                 f"{pr['share_above_KES_500k_per_month']:.0%} above KES 500,000/month.")
    L.append("")
    L.append("## Caveats")
    L.append("")
    L.append("- Skeleton L2 masking treats any Title-case token whose lowercase form is absent from the corpus as a proper noun; "
             "it can over-collapse, so L2 distinct counts are lower bounds on template count.")
    L.append("- Near-duplicate clustering is greedy leader clustering on MinHash signatures (estimated Jaccard); no transitive chaining.")
    L.append("- FEE is the reference for figures, so a mismatch means dataset and FEE disagree, not necessarily that FEE is "
             "legally right. PAYE is compared under two conventions (on gross, and on gross less FEE NSSF).")
    L.append("- DAT and corporate-tax lines have no FEE recomputation beyond the generic `A x R% = B` arithmetic check.")
    L.append("")
    return "\n".join(L)


def main(argv: Optional[list[str]] = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--train", type=Path, default=DEFAULT_DATA_DIR / "senti_v2_train.jsonl")
    ap.add_argument("--eval", type=Path, default=DEFAULT_DATA_DIR / "senti_v2_eval.jsonl")
    ap.add_argument("--limit", type=int, default=None, help="first N rows of each file (quick runs)")
    ap.add_argument("--near-dup-threshold", type=float, default=0.8)
    ap.add_argument("--skip-near-dup", action="store_true")
    ap.add_argument("--out-json", type=Path, default=None)
    ap.add_argument("--out-md", type=Path, default=None)
    args = ap.parse_args(argv)

    report = run_audit(args.train, args.eval, args.limit, args.near_dup_threshold, args.skip_near_dup)
    if args.out_json:
        args.out_json.parent.mkdir(parents=True, exist_ok=True)
        args.out_json.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    md = render_markdown(report)
    if args.out_md:
        args.out_md.parent.mkdir(parents=True, exist_ok=True)
        args.out_md.write_text(md, encoding="utf-8")
    print(md)
    return 0


if __name__ == "__main__":
    sys.exit(main())
