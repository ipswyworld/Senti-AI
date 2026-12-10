"""
FHP E6: the deterministic renderer.

The model writes the answer as text with placeholders (``Your PAYE is <f1>.``); the renderer, not the model, puts
each fact's value in. Given the same template, handles, language and channel it always produces the same text.

Rules, in order:
  1. Validity (E5): every handle must be bound to the rule version in force for the question's date and
     jurisdiction, else the STALE_RULE / NO_RULE / OUT_OF_SCOPE refusal is returned and nothing is rendered.
  2. The template may only cite handles it was given, and may not contain numbers of its own: digits are refused
     (EXECUTION_ERROR, "literal_digits") and so are number words in English or Swahili ("twenty thousand",
     "elfu ishirini", "half", "asilimia"; EXECUTION_ERROR, "literal_number_words"), because only handles carry
     numbers and a check that only looks for digits cannot see figures written as words. Whole words only, after
     removing a short list of ordinary non-numeric phrases ("one of", "no one", "moja kwa moja", "mara moja").
  3. Each <fN> becomes the value: English "KES 5,845.85"; Swahili number words ("shilingi elfu tano mia nane
     arobaini na sita").
  4. A mandatory handle the template left out is appended as "label: value"; caveats are appended as given.
  5. Channel limits: SMS 160 (GSM-7) per message, split into numbered parts up to `max_sms_parts`; USSD 182 on one
     screen. Text that cannot fit is refused (OUT_OF_SCOPE, "channel_limit") instead of being cut.
"""
from __future__ import annotations

import re
from dataclasses import dataclass
from datetime import date
from decimal import ROUND_HALF_UP, Decimal
from typing import Dict, Iterable, Mapping, Optional, Sequence, Tuple, Union

from channels.sms.manager import SMSTooLongError, fits_single, sms_length, split

from .fact_handle import FactHandle, check_validity
from .result import RefusalCode, Refused

RENDERER_VERSION = "fhp-render-3"   # 2: number words refused as well as digits; 3: "senti"/"nukta" dropped, names
USSD_LIMIT = 182

_UNITS = ["sifuri", "moja", "mbili", "tatu", "nne", "tano", "sita", "saba", "nane", "tisa"]
_TENS = {1: "kumi", 2: "ishirini", 3: "thelathini", 4: "arobaini", 5: "hamsini",
         6: "sitini", 7: "sabini", 8: "themanini", 9: "tisini"}
_CURRENCY_SW = {"KES": "shilingi", "UGX": "shilingi za Uganda", "TZS": "shilingi za Tanzania"}
_PLACEHOLDER = re.compile(r"<(f[0-9]+)>")

_NUMBER_WORDS_EN = frozenset("""
    zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen
    eighteen nineteen twenty thirty forty fifty sixty seventy eighty ninety hundred hundreds thousand thousands
    million millions billion billions half halves quarter percent percentage dozen
""".split())
_NUMBER_WORDS_SW = frozenset("""
    sifuri moja mbili tatu nne tano sita saba nane tisa kumi ishirini thelathini arobaini hamsini sitini sabini
    themanini tisini mia elfu laki milioni bilioni nusu robo asilimia
""".split())
# Not listed: "senti" (cents; also the product name "Senti") and "nukta" (decimal point; also "moment"). Neither
# carries a figure without a number word next to it, and that number word is caught.
# Number words that are also personal names: a capitalised one not followed by another number word is a name
# ("Mia, kodi yako ni ..."); "Mia moja" or a lowercase "mia" is still a number.
_ALSO_NAMES = frozenset({"mia", "robo", "saba"})
_NUMBER_WORDS = _NUMBER_WORDS_EN | _NUMBER_WORDS_SW
# Ordinary phrases that contain a number word but state no figure. Removed before the scan (whole-word, any case).
_NON_NUMERIC_PHRASES = re.compile(
    r"\b(?:one of|no one|any one|each one|every one|this one|that one|the one|one another|"
    r"moja kwa moja|mara moja|pamoja)\b", re.IGNORECASE)
_WORD = re.compile(r"[^\W\d_]+", re.UNICODE)


def number_words_in(text: str) -> list:
    """Number words (EN or SW) in `text`, outside the allowed ordinary phrases. Whole words only, so "moja" inside
    "pamoja" or "mmoja", "half" inside "behalf" and "one" inside "someone" do not count."""
    tokens = _WORD.findall(_NON_NUMERIC_PHRASES.sub(" ", text))
    found = []
    for i, tok in enumerate(tokens):
        low = tok.lower()
        if low not in _NUMBER_WORDS:
            continue
        nxt = tokens[i + 1].lower() if i + 1 < len(tokens) else ""
        if low in _ALSO_NAMES and tok[0].isupper() and nxt not in _NUMBER_WORDS:
            continue
        found.append(low)
    return found


# ---- Swahili number words ---------------------------------------------------------------------------------------

def _below_100(n: int) -> str:
    if n < 10:
        return _UNITS[n]
    t, u = divmod(n, 10)
    return _TENS[t] if u == 0 else f"{_TENS[t]} na {_UNITS[u]}"


def _below_1000(n: int) -> list:
    h, r = divmod(n, 100)
    parts = [f"mia {_UNITS[h]}"] if h else []
    if r:
        parts.append(_below_100(r))
    return parts


_SCALES = ("mia ", "elfu ", "laki ", "milioni ", "bilioni ")


def _join(parts: list) -> str:
    """Join number components with "na" before the last one ("mia moja na tano", "laki tatu na elfu sabini na
    tano"), except when the last one is a tens-and-units pair that already carries its own "na" ("mia moja
    ishirini na tano")."""
    if len(parts) == 1:
        return parts[0]
    head, last = " ".join(parts[:-1]), parts[-1]
    own_na = " na " in last and not last.startswith(_SCALES)
    return f"{head} {last}" if own_na else f"{head} na {last}"


def swahili_number(n: int) -> str:
    """Whole number in Swahili words, 0 <= n < 10**12. 125 -> 'mia moja ishirini na tano';
    150,000 -> 'laki moja na elfu hamsini'; 1,500,000 -> 'milioni moja na laki tano'."""
    if isinstance(n, bool) or not isinstance(n, int) or not 0 <= n < 10**12:
        raise ValueError(f"swahili_number takes an int in [0, 10**12), got {n!r}")
    if n == 0:
        return _UNITS[0]
    parts = []
    billions, n = divmod(n, 10**9)
    millions, n = divmod(n, 10**6)
    laki, n = divmod(n, 10**5)
    thousands, rest = divmod(n, 1000)
    if billions:
        parts.append(f"bilioni {_join(_below_1000(billions))}")
    if millions:
        parts.append(f"milioni {_join(_below_1000(millions))}")
    if laki:
        parts.append(f"laki {_UNITS[laki]}")
    if thousands:
        parts.append(f"elfu {_below_100(thousands)}")
    parts.extend(_below_1000(rest))
    return _join(parts)


def _decimal_words_sw(text: str) -> str:
    """'1.5' -> 'moja nukta tano' (digits after the point read one by one)."""
    whole, _, frac = text.partition(".")
    words = swahili_number(int(whole))
    return words + (" nukta " + " ".join(_UNITS[int(d)] for d in frac) if frac else "")


# ---- formatting a handle ----------------------------------------------------------------------------------------

def _cents(value: float) -> Tuple[int, int]:
    q = Decimal(str(value)).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    whole = int(q)
    return whole, int((q - whole) * 100)


def format_value(h: FactHandle, lang: str) -> str:
    v = h.value
    if h.type.startswith("Money("):
        if v < 0:
            raise ValueError("negative money is not rendered")
        if lang == "sw":
            shillings, cents = _cents(v)
            text = f"{_CURRENCY_SW.get(h.currency, h.currency)} {swahili_number(shillings)}"
            return text + (f" na senti {swahili_number(cents)}" if cents else "")
        return f"{h.currency} {v:,.2f}"
    if h.type in ("Percent", "Rate"):
        shown = f"{v:.4f}".rstrip("0").rstrip(".")
        return f"asilimia {_decimal_words_sw(shown)}" if lang == "sw" else f"{shown}%"
    n = int(round(v))
    return swahili_number(n) if lang == "sw" else f"{n:,}"


# ---- rendering ----------------------------------------------------------------------------------------------------

@dataclass(frozen=True)
class Rendered:
    text: str
    parts: Tuple[str, ...]          # what is sent: one entry, or the numbered SMS parts
    lang: str
    channel: Optional[str]
    handles_cited: Tuple[str, ...]
    appended: Tuple[str, ...]       # mandatory handles the template left out and the renderer added

    def to_dict(self) -> Dict:
        return {"type": "rendered", "text": self.text, "parts": list(self.parts), "lang": self.lang,
                "channel": self.channel, "handles_cited": list(self.handles_cited), "appended": list(self.appended)}


def render(template: str, handles: Union[Mapping[str, FactHandle], Iterable[FactHandle]], *, question_date: date,
           jurisdiction: str, lang: str = "en", channel: Optional[str] = None, caveats: Sequence[str] = (),
           max_sms_parts: int = 1) -> Union[Rendered, Refused]:
    if lang not in ("en", "sw"):
        raise ValueError("lang must be 'en' or 'sw'")
    if channel not in (None, "sms", "ussd"):
        raise ValueError("channel must be None, 'sms' or 'ussd'")
    by_id: Dict[str, FactHandle] = dict(handles) if isinstance(handles, Mapping) else {h.id: h for h in handles}

    for h in by_id.values():
        refusal = check_validity(h, question_date, jurisdiction)
        if refusal is not None:
            return refusal

    cited = _PLACEHOLDER.findall(template)
    unknown = sorted(set(cited) - set(by_id))
    if unknown:
        return Refused(f"The answer cites facts that were not computed: {', '.join(unknown)}.",
                       RefusalCode.EXECUTION_ERROR, tuple(unknown))
    bare = _PLACEHOLDER.sub(" ", template)
    if re.search(r"[0-9]", bare):
        return Refused("The answer text contains a number the model typed; only fact handles may carry numbers.",
                       RefusalCode.EXECUTION_ERROR, ("literal_digits",))
    words = number_words_in(bare)
    if words:
        return Refused("The answer text contains a number written in words; only fact handles may carry numbers.",
                       RefusalCode.EXECUTION_ERROR, ("literal_number_words", *sorted(set(words))))

    text = _PLACEHOLDER.sub(lambda m: format_value(by_id[m.group(1)], lang), template).strip()
    appended = []
    for hid in sorted(by_id, key=lambda k: int(k[1:])):
        h = by_id[hid]
        if h.mandatory and hid not in cited:
            text = f"{text} {h.label}: {format_value(h, lang)}."
            appended.append(hid)
    for c in caveats:
        text = f"{text} {c.strip()}"
    text = text.strip()

    if channel == "sms":
        try:
            parts = (text,) if fits_single(text) else tuple(split(text, max_parts=max_sms_parts))
        except SMSTooLongError as e:
            return Refused(f"The answer needs {e.parts_needed} SMS messages; at most {max_sms_parts} allowed.",
                           RefusalCode.OUT_OF_SCOPE, ("channel_limit", "sms", str(e.parts_needed)))
    elif channel == "ussd":
        if sms_length(text) > USSD_LIMIT:
            return Refused(f"The answer is longer than one USSD screen ({USSD_LIMIT} characters).",
                           RefusalCode.OUT_OF_SCOPE, ("channel_limit", "ussd", str(sms_length(text))))
        parts = (text,)
    else:
        parts = (text,)
    return Rendered(text=text, parts=parts, lang=lang, channel=channel, handles_cited=tuple(dict.fromkeys(cited)),
                    appended=tuple(appended))
