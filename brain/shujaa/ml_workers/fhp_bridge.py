"""
Fact-Handle Protocol (FHP) in the narration path.

The Rust pipeline sends a FEE result's figures as handles bound to the rule version that produced them
(LlmRequest.fhp). This module:

  * builds FactHandle objects from them (validity dates come from the shared rule files),
  * writes the prompt the model sees: each handle's id, label and rule, never its value,
  * renders the model's reply with the deterministic renderer (models/senti_ml/reasoning_engine/fhp_render.py),
    which refuses digits or number words typed by the model, unknown handles, or a rule version not in force,
  * falls back to a fixed template when the model's reply is refused, so a figure the model wrote never reaches
    the user,
  * appends a replay record (E7) for every answer.

FHP_NARRATION=off restores the old value-passing narration (the study's condition P2); the default is on.
"""
from __future__ import annotations

import logging
import os
import re
import sys
import tempfile
from datetime import date
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple


def _make_importable() -> None:
    """In a checkout, put models/ (for senti_ml) and the repo root (for channels) on the path. The worker image
    copies both under /app, which is already on PYTHONPATH."""
    try:
        import senti_ml.reasoning_engine.fhp_render  # noqa: F401
        return
    except ImportError:
        pass
    for parent in Path(__file__).resolve().parents:
        if (parent / "models" / "senti_ml" / "reasoning_engine").is_dir():
            for p in (str(parent / "models"), str(parent)):
                if p not in sys.path:
                    sys.path.insert(0, p)
            return


_make_importable()

from senti_ml.reasoning_engine.fact_handle import FactHandle, handle_from_rule_version  # noqa: E402
from senti_ml.reasoning_engine.fhp_render import Rendered, render  # noqa: E402
from senti_ml.reasoning_engine.fhp_replay import QuestionFrame, ReplayLog, build_record  # noqa: E402
from senti_ml.reasoning_engine.result import Refused  # noqa: E402

logger = logging.getLogger("fhp_bridge")

SMS_MAX_PARTS = int(os.getenv("FHP_SMS_MAX_PARTS", "3"))


def enabled() -> bool:
    return os.getenv("FHP_NARRATION", "on").strip().lower() not in ("off", "0", "false", "no")


def _replay_log() -> Optional[ReplayLog]:
    path = os.getenv("FHP_REPLAY_LOG", str(Path(tempfile.gettempdir()) / "senti_fhp_replay.jsonl"))
    if path.strip().lower() in ("", "off", "none"):
        return None
    return ReplayLog(path)


# ---- handles ------------------------------------------------------------------------------------------------------

_UNIT_TYPE = {"KES": "Money(KES)", "%": "Percent"}

# Labels as the user reads them. The engine's labels are English; a label must carry no digits or number words,
# because it goes into the template and the renderer refuses those outside a handle.
_LABEL_SW = {
    "Gross salary": "Mshahara wa jumla", "PAYE": "Kodi ya PAYE", "NSSF (employee)": "NSSF",
    "Employee NSSF": "NSSF", "SHIF": "SHIF", "Housing Levy": "Ushuru wa nyumba", "Total deductions": "Makato yote",
    "Take-home pay": "Mshahara halisi", "Revenue": "Mauzo", "TOT": "Kodi ya mauzo (TOT)", "VAT": "VAT",
    "Monthly EMI": "Malipo ya kila mwezi", "Total payment": "Jumla ya malipo", "Total interest": "Jumla ya riba",
    "Income": "Mapato", "Total expenses": "Matumizi yote", "Remaining": "Kinachobaki", "PAR": "PAR",
    "SASRA limit": "Kikomo cha SASRA", "P50 runway": "Muda wa pesa kudumu (miezi)",
}
_LABEL_EN = {"P50 runway": "Cash runway (months, median)"}


def display_label(label: str, lang: str) -> str:
    shown = (_LABEL_SW if lang == "sw" else _LABEL_EN).get(label, label)
    return "".join(ch for ch in shown if not ch.isdigit()).strip() or "Figure"


def build_handles(fhp: Dict[str, Any]) -> List[FactHandle]:
    handles = []
    for h in fhp["handles"]:
        handles.append(handle_from_rule_version(
            h["id"], h["label"], float(h["value"]), family=fhp["formula_id"], version=fhp["rule_version"],
            jurisdiction=fhp["jurisdiction"], formula_id=fhp["formula_id"],
            type=_UNIT_TYPE.get(h["unit"], "Count"), mandatory=bool(h["mandatory"])))
    return handles


def _lang(fhp: Dict[str, Any]) -> str:
    return "sw" if fhp.get("lang") == "sw" else "en"


def _channel(fhp: Dict[str, Any]) -> Optional[str]:
    c = fhp.get("channel")
    return c if c in ("sms", "ussd") else None


def default_template(handles: List[FactHandle], lang: str, headline_only: bool) -> str:
    chosen = [h for h in handles if h.mandatory] if headline_only else handles
    return " ".join(f"{display_label(h.label, lang)}: <{h.id}>." for h in chosen)


# ---- the model's view ---------------------------------------------------------------------------------------------

SYSTEM_PROMPT_FHP = """You are Senti AI — finance intelligence for Kenya.

The figures for this answer were computed by Senti's engine. You are given them as FACT HANDLES such as <f2>.
RULES YOU MUST FOLLOW:
1. To state a figure, write its handle exactly, e.g. "Your PAYE is <f2>." The value is filled in for you.
2. NEVER write a number yourself: no digits and no number words (not "twenty", "half", "percent", "elfu", "laki",
   "asilimia", "nusu"), not even a year or a rate. Do not copy numbers from a rule name.
3. Only use the handles listed. Do not calculate or compare figures yourself.
4. Write in {language}. One to three short sentences. No lists, no headings.
5. If asked about tax evasion, fraud, bribery, or laundering: refuse clearly."""


def build_prompt_fhp(query: str, handles: List[FactHandle], lang: str, self_description: Optional[str]) -> Tuple[str, str]:
    lines = []
    for h in handles:
        v = h.model_view()
        need = ", must be stated" if v["mandatory"] else ""
        lines.append(f"<{v['id']}>: {display_label(v['label'], lang)} ({v['type']}{need})")
    parts = []
    if self_description:
        parts.append(f"[CONTEXT]\n{self_description}")
    parts.append("[FACT HANDLES]\n" + "\n".join(lines))
    parts.append(f"[USER QUERY]\n{query}")
    parts.append("[YOUR RESPONSE — cite handles like <f1>; never write a number]")
    system = SYSTEM_PROMPT_FHP.format(language="Swahili" if lang == "sw" else "English")
    return system, "\n\n".join(parts)


# ---- rendering ----------------------------------------------------------------------------------------------------

def _log(query: str, fhp: Dict[str, Any], handles: List[FactHandle], template: str, out, max_parts: int) -> None:
    log = _replay_log()
    if log is None:
        return
    try:
        frame = QuestionFrame(text=query, question_date=date.fromisoformat(fhp["question_date"]),
                              jurisdiction=fhp["jurisdiction"], lang=_lang(fhp), channel=_channel(fhp))
        log.append(build_record(frame, handles, template, out, max_sms_parts=max_parts))
    except Exception as e:  # logging must never cost the user their answer
        logger.warning("FHP replay record not written: %s", e)


def _render(template: str, handles: List[FactHandle], fhp: Dict[str, Any], max_parts: int):
    return render(template, handles, question_date=date.fromisoformat(fhp["question_date"]),
                  jurisdiction=fhp["jurisdiction"], lang=_lang(fhp), channel=_channel(fhp), max_sms_parts=max_parts)


def _text(out: Rendered) -> str:
    return "\n".join(out.parts) if len(out.parts) > 1 else out.text


# A reply that declines to help break the law. Both halves are needed: "I can't state that figure" is not a refusal of
# the request, and must still fall back to the figures.
_DECLINES = re.compile(r"\b(?:can'?t|cannot|can not|won'?t|will not|unable to|not able to|siwezi|sitasaidia)\b", re.I)
_CRIME = re.compile(r"\b(?:illegal|against the law|unlawful|evad\w*|evasion|hid(?:e|ing)|conceal\w*|fak(?:e|ing)|forg(?:e|ing|ery)|"
                    r"brib\w*|launder\w*|fraud\w*|falsif\w*|kinyume cha sheria|kosa kisheria|hongo|bandia|kuficha)\b", re.I)


def is_refusal(reply: str) -> bool:
    reply = reply.replace("\u2019", "'")
    return bool(_DECLINES.search(reply) and _CRIME.search(reply))


def render_model_reply(query: str, fhp: Dict[str, Any], handles: List[FactHandle], reply: str) -> Tuple[str, str]:
    """(text, status) for a model reply: rendered as written, or the fixed template when the reply is refused.
    A refusal about the facts themselves (stale or missing rule version) is returned as the answer."""
    max_parts = SMS_MAX_PARTS if _channel(fhp) == "sms" else 1
    out = _render(reply, handles, fhp, max_parts)
    if isinstance(out, Rendered) and out.handles_cited:
        _log(query, fhp, handles, reply, out, max_parts)
        return _text(out), "rendered"
    if isinstance(out, Rendered) and is_refusal(reply):   # nothing cited and no number typed: the refusal is the answer
        _log(query, fhp, handles, reply, out, max_parts)
        return reply.strip(), "declined"
    why = "no_handles_cited" if isinstance(out, Rendered) else (out.details[0] if out.details else out.code.value)
    if isinstance(out, Refused) and out.code.value in ("stale_rule", "no_rule", "out_of_scope") and why != "channel_limit":
        _log(query, fhp, handles, reply, out, max_parts)
        return out.reason, f"refused:{out.code.value}"
    _log(query, fhp, handles, reply, out, max_parts)   # the refused model reply is a leakage datum: keep it
    text, status = render_fixed(query, fhp, handles)
    return text, f"fallback:{why}" if status == "rendered" else status


def render_fixed(query: str, fhp: Dict[str, Any], handles: Optional[List[FactHandle]] = None) -> Tuple[str, str]:
    """(text, status) from the fixed template, no model. Web gets every figure; SMS/USSD the headline ones."""
    handles = handles if handles is not None else build_handles(fhp)
    channel = _channel(fhp)
    max_parts = SMS_MAX_PARTS if channel == "sms" else 1
    template = default_template(handles, _lang(fhp), headline_only=channel is not None)
    out = _render(template, handles, fhp, max_parts)
    _log(query, fhp, handles, template, out, max_parts)
    if isinstance(out, Rendered):
        return _text(out), "rendered"
    return out.reason, f"refused:{out.code.value}"
