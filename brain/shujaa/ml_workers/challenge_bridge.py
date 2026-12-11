"""
R-5 in the live narration path: the Agent Challenge Loop (operator ``A``) over a FEE result.

The Rust pipeline computes the figures (``D``) and sends them here as fact handles. Before the user sees them,
the specialist agents for that formula (the same system prompts the agent registry uses, registry/prompts/*.md)
each review the figures through the model backend and return a structured claim: agree, caveat, or dispute.
``reasoning_engine.agent_challenge.achallenge`` runs them in parallel, merges in agent-name order, writes the
claims to the append-only claim log, and adjudicates: a dispute at or above the threshold refuses the answer;
nothing an agent says ever changes a figure.

AGENT_CHALLENGE selects the mode:

  * ``shadow`` (default): agents run in the background after the answer is sent; claims are logged, the user's
    answer is never delayed or changed. Use this to measure how often the agents dispute correct figures before
    letting them refuse.
  * ``enforce``: agents run alongside narration; a confident dispute replaces the answer with a refusal (and the
    gateway drops the figures), caveats travel with the answer.
  * ``off``: no agents run.

Other settings: AGENT_CHALLENGE_LOG (claim log path, default <tmp>/senti_agent_claims.jsonl),
AGENT_CHALLENGE_THRESHOLD (default 0.8), AGENT_CHALLENGE_TIMEOUT_SECS (one deadline for the whole fan-out,
default 20), AGENT_PROMPTS_DIR (default: the repo's or image's registry/prompts).
"""
from __future__ import annotations

import json
import logging
import os
import re
import tempfile
import uuid
from pathlib import Path
from typing import Any, Awaitable, Callable, Dict, Optional

import fhp_bridge  # noqa: F401  (makes senti_ml importable, same as the FHP path)
from senti_ml.reasoning_engine.agent_challenge import (
    DEFAULT_REFUSE_THRESHOLD, ChallengeInput, ChallengeOutcome, Claim, ClaimKind, InMemoryClaimLog, JsonlClaimLog,
    achallenge,
)
from senti_ml.reasoning_engine.result import Answer, Refused

logger = logging.getLogger("challenge_bridge")

MODES = ("off", "shadow", "enforce")

# Which specialists review which FEE formula (fee/src/engine.rs `formula_used`). Agent name = registry key;
# value = its system prompt file under registry/prompts/. A formula not listed here is not challenged.
AGENTS_BY_FORMULA: Dict[str, Dict[str, str]] = {
    "paye_kenya":              {"tax.paye": "tax_paye.md", "tax.income_tax": "tax_income_tax.md"},
    "vat_kenya":               {"tax.vat": "tax_vat.md"},
    "tot_kenya":               {"tax.income_tax": "tax_income_tax.md", "tax.vat": "tax_vat.md"},
    "loan_emi":                {"banking.personal_loan": "banking_personal_loan.md",
                                "personal_finance.debt_management": "personal_finance_debt_management.md"},
    "par_ratio":               {"sacco.par": "sacco_par.md", "sacco.sasra_reporting": "sacco_sasra_reporting.md"},
    "monthly_budget":          {"personal_finance.budget": "personal_finance_budget.md"},
    "cash_runway_monte_carlo": {"accounting.cashflow_analysis": "accounting_cashflow_analysis.md"},
}

REVIEW_INSTRUCTIONS = """
## Your task now: review a computed result

Senti's calculation engine has already computed the figures below from the statutory rules in force. You are
reviewing them as the specialist, not recomputing them for the user. Your review never changes a figure.

Reply with ONE JSON object and nothing else:
{"kind": "agree" | "caveat" | "dispute",
 "confidence": <number from 0 to 1>,
 "reason": "<one or two sentences>",
 "alternative_value": <the figure you believe is correct, or null>,
 "evidence": ["<short reference, e.g. a section of the Act>", ...]}

- "agree": the figures are what the rules give for this question.
- "caveat": the figures stand, but the user should know something (an exemption that may apply, a filing step,
  an assumption the engine made).
- "dispute": you believe a figure is wrong for this question. Only dispute with high confidence when you can
  name the rule it breaks; arithmetic you cannot check exactly is not a reason to dispute.
""".strip()


def mode() -> str:
    m = os.getenv("AGENT_CHALLENGE", "shadow").strip().lower()
    return m if m in MODES else "shadow"


def threshold() -> float:
    try:
        t = float(os.getenv("AGENT_CHALLENGE_THRESHOLD", str(DEFAULT_REFUSE_THRESHOLD)))
    except ValueError:
        return DEFAULT_REFUSE_THRESHOLD
    return t if 0.0 <= t <= 1.0 else DEFAULT_REFUSE_THRESHOLD


def timeout_secs() -> float:
    try:
        return max(1.0, float(os.getenv("AGENT_CHALLENGE_TIMEOUT_SECS", "20")))
    except ValueError:
        return 20.0


# ---- claim log (one per process: JsonlClaimLog loads the file once and keeps it in memory) ---------------------

_LOG = None
_LOG_PATH: Optional[str] = None


def claim_log():
    global _LOG, _LOG_PATH
    path = os.getenv("AGENT_CHALLENGE_LOG", str(Path(tempfile.gettempdir()) / "senti_agent_claims.jsonl"))
    if _LOG is None or path != _LOG_PATH:
        _LOG_PATH = path
        _LOG = InMemoryClaimLog() if path.strip().lower() in ("", "off", "none") else JsonlClaimLog(Path(path))
    return _LOG


# ---- prompts --------------------------------------------------------------------------------------------------

def prompts_dir() -> Optional[Path]:
    env = os.getenv("AGENT_PROMPTS_DIR")
    if env:
        return Path(env)
    for parent in Path(__file__).resolve().parents:
        if (parent / "registry" / "prompts").is_dir():
            return parent / "registry" / "prompts"
    return None


def load_prompt(filename: str) -> Optional[str]:
    d = prompts_dir()
    if d is None:
        return None
    p = d / filename
    try:
        return p.read_text(encoding="utf-8")
    except OSError:
        return None


# ---- the agent adapter ----------------------------------------------------------------------------------------

_JSON_OBJECT = re.compile(r"\{.*\}", re.DOTALL)


def parse_claim(name: str, text: str) -> Claim:
    """The model's reply as a Claim. Anything that is not a well-formed claim raises (recorded as an ERROR claim)."""
    m = _JSON_OBJECT.search(text or "")
    if not m:
        raise ValueError("reply contained no JSON object")
    d = json.loads(m.group(0))
    if not isinstance(d, dict):
        raise ValueError("reply was not a JSON object")
    kind = ClaimKind(str(d.get("kind", "")).strip().lower())
    if kind is ClaimKind.ERROR:
        raise ValueError("an agent may not report kind=error")
    evidence = d.get("evidence") or ()
    if isinstance(evidence, str):
        evidence = (evidence,)
    return Claim(agent=name, kind=kind, confidence=d.get("confidence"), reason=str(d.get("reason", "")).strip(),
                 alternative_value=d.get("alternative_value"), evidence=tuple(str(e) for e in evidence))


def review_prompt(inp: ChallengeInput, fhp: Dict[str, Any]) -> str:
    rows = "\n".join(f"- {h['label']}: {h['value']} {h['unit']}" for h in fhp["handles"])
    return (f"[QUESTION]\n{inp.question}\n\n"
            f"[COMPUTED BY]\nformula {fhp['formula_id']}, rules {fhp['rule_version']} ({fhp['jurisdiction']}), "
            f"as of {fhp['question_date']}\n\n"
            f"[FIGURES]\n{rows}\n\n"
            "[YOUR REVIEW: one JSON object]")


AsyncAgent = Callable[[ChallengeInput], Awaitable[Optional[Claim]]]


def model_agent(name: str, system_prompt: str, backend, fhp: Dict[str, Any], per_call_timeout: float) -> AsyncAgent:
    system = f"{system_prompt.strip()}\n\n{REVIEW_INSTRUCTIONS}"

    async def run(inp: ChallengeInput) -> Optional[Claim]:
        result = await backend.generate(prompt=review_prompt(inp, fhp), system=system, max_tokens=300,
                                        temperature=0.0, json_mode=True, stop=None, timeout_secs=per_call_timeout)
        return parse_claim(name, result.text)
    return run


def agents_for(fhp: Dict[str, Any], backend, per_call_timeout: float) -> Dict[str, AsyncAgent]:
    roster = AGENTS_BY_FORMULA.get(fhp.get("formula_id", ""), {})
    agents: Dict[str, AsyncAgent] = {}
    for name, filename in roster.items():
        prompt = load_prompt(filename)
        if prompt is None:
            logger.warning("agent %s has no system prompt (%s); it is left out of the challenge", name, filename)
            continue
        agents[name] = model_agent(name, prompt, backend, fhp, per_call_timeout)
    return agents


# ---- the answer D gave, and running A over it -----------------------------------------------------------------

def answer_from_fhp(fhp: Dict[str, Any]) -> Optional[Answer]:
    handles = fhp.get("handles") or []
    if not handles:
        return None
    head = next((h for h in handles if h.get("mandatory")), handles[0])
    try:
        return Answer(value=float(head["value"]), confidence=1.0, goal=str(head.get("label", "")),
                      formulas=(str(fhp.get("formula_id", "")),))
    except (ValueError, TypeError, KeyError):
        return None


def new_run_id() -> str:
    return uuid.uuid4().hex


async def run(query: str, fhp: Dict[str, Any], backend, run_id: str) -> Optional[ChallengeOutcome]:
    """Run the challenge for one FEE result. None when the formula has no specialists (nothing to challenge)."""
    answer = answer_from_fhp(fhp)
    if answer is None:
        return None
    deadline = timeout_secs()
    agents = agents_for(fhp, backend, per_call_timeout=deadline)
    if not agents:
        return None
    return await achallenge(answer, run_id=run_id, question=query, agents=agents,
                            log=claim_log(), threshold=threshold(), timeout_secs=deadline)


# ---- what the gateway is told ---------------------------------------------------------------------------------

_REFUSAL_TEXT = {
    "en": ("I can't give you this figure. Senti's own specialist check ({names}) disagrees with it: {why} "
           "Please confirm with a qualified adviser or the KRA before relying on any figure for this."),
    "sw": ("Siwezi kukupa takwimu hii. Ukaguzi wa wataalamu wa Senti ({names}) haukubaliani nayo: {why} "
           "Tafadhali thibitisha na mshauri aliyehitimu au KRA kabla ya kuitegemea."),
}


def without_figures(text: str) -> str:
    """Agent reasons are model text. The Fact-Handle Protocol's rule holds here too: no figure the model wrote
    reaches the user, so digits (and the separators inside numbers) are removed before any of it is shown."""
    return re.sub(r"\s{2,}", " ", re.sub(r"\d[\d,\.]*%?", "", text)).strip()


def refusal_text(refused: Refused, lang: str) -> str:
    names = ", ".join(d.split(":", 1)[0] for d in refused.details) or "review"
    why = " ".join(d.split(":", 1)[1].strip() for d in refused.details if ":" in d)
    why = without_figures(why)
    if why and why[-1] not in ".!?":
        why += "."
    return _REFUSAL_TEXT.get(lang, _REFUSAL_TEXT["en"]).format(names=names, why=why)


def verdict(outcome: Optional[ChallengeOutcome], run_id: Optional[str],
            status_if_none: str = "not_applicable") -> Dict[str, Any]:
    if outcome is None:
        return {"status": status_if_none, "run_id": None, "reasons": [], "caveats": []}
    caveats = [without_figures(f"{c.agent}: {c.reason}") for c in outcome.claims
               if c.kind is ClaimKind.CAVEAT and c.reason.strip()]
    if isinstance(outcome.result, Refused):
        return {"status": "challenged", "run_id": run_id,
                "reasons": [without_figures(d) for d in outcome.result.details], "caveats": caveats}
    return {"status": "caveats" if caveats else "agreed", "run_id": run_id, "reasons": [], "caveats": caveats}
