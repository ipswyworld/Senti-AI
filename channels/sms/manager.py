"""
SMS channel for Senti V2.

Outbound: measures a message the way the network does and splits it into numbered parts that each fit one SMS, or
refuses when it would need more parts than allowed. Inbound: normalises the sender's number and the text and turns
it into a request for the agent layer.

Limits (3GPP TS 23.038 / 23.040):
  * GSM-7 alphabet: 160 characters in a single SMS; 153 per part once a message is split (the joining header
    takes 7). Characters from the GSM-7 extension table (^ { } [ ] ~ | \\ €, form feed) cost two.
  * Anything outside GSM-7 (most emoji, many accented letters) switches the whole message to UCS-2:
    70 characters in a single SMS, 67 per part.
The hard limit is enforced on what is sent, including the " (1/3)" part markers this module adds.

Kept separate from core/api/src/omnichannel/dispatcher.rs (which truncates to 160 characters) so the rest of the
platform, and the fact-handle renderer, can ask "does this fit?" before sending anything.
"""
from __future__ import annotations

import logging
import re
from dataclasses import dataclass, field
from typing import Callable, List, Optional

logger = logging.getLogger("senti.channels.sms")

SINGLE_GSM7, PART_GSM7 = 160, 153
SINGLE_UCS2, PART_UCS2 = 70, 67

_GSM7_BASIC = set(
    "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./0123456789:;<=>?"
    "¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà"
)
_GSM7_EXTENDED = set("^{}\\[~]|€\f")


class SMSTooLongError(ValueError):
    """The message needs more SMS parts than the caller allows."""

    def __init__(self, parts_needed: int, max_parts: int, encoding: str):
        self.parts_needed, self.max_parts, self.encoding = parts_needed, max_parts, encoding
        super().__init__(f"message needs {parts_needed} SMS parts ({encoding}); at most {max_parts} allowed")


def encoding_of(text: str) -> str:
    """'GSM-7' when every character is in the GSM-7 alphabet (basic or extension table), else 'UCS-2'."""
    return "GSM-7" if all(c in _GSM7_BASIC or c in _GSM7_EXTENDED for c in text) else "UCS-2"


def sms_length(text: str, encoding: Optional[str] = None) -> int:
    """Length in network character units: GSM-7 extension characters count 2; UCS-2 counts UTF-16 code units."""
    encoding = encoding or encoding_of(text)
    if encoding == "GSM-7":
        return sum(2 if c in _GSM7_EXTENDED else 1 for c in text)
    return len(text.encode("utf-16-le")) // 2


def single_limit(encoding: str) -> int:
    return SINGLE_GSM7 if encoding == "GSM-7" else SINGLE_UCS2


def part_limit(encoding: str) -> int:
    return PART_GSM7 if encoding == "GSM-7" else PART_UCS2


def fits_single(text: str) -> bool:
    """True when `text` goes as exactly one SMS."""
    enc = encoding_of(text)
    return sms_length(text, enc) <= single_limit(enc)


def _take(words: List[str], budget: int, enc: str) -> tuple[str, List[str]]:
    """Greedily take whole words (splitting a single over-long word) up to `budget` units."""
    out = ""
    while words:
        w = words[0]
        candidate = w if not out else out + " " + w
        if sms_length(candidate, enc) <= budget:
            out = candidate
            words.pop(0)
            continue
        if not out:  # one word longer than a whole part: cut it
            cut, used = "", 0
            for ch in w:
                cost = sms_length(ch, enc)
                if used + cost > budget:
                    break
                cut, used = cut + ch, used + cost
            words[0] = w[len(cut):]
            return cut, words
        break
    return out, words


def split(text: str, max_parts: int = 3) -> List[str]:
    """Split `text` into SMS parts that each fit one SMS, numbered " (i/n)" when there is more than one.

    Breaks on whitespace where possible. Raises SMSTooLongError when it needs more than `max_parts` parts, so the
    caller refuses or shortens instead of the network silently truncating.
    """
    text = re.sub(r"[ \t]+", " ", text.strip())
    enc = encoding_of(text)
    if sms_length(text, enc) <= single_limit(enc):
        return [text] if text else []
    for n in range(2, max_parts + 1):
        marker_len = len(f" ({n}/{n})")
        words, parts = text.split(" "), []
        while words and len(parts) < n:
            chunk, words = _take(words, part_limit(enc) - marker_len, enc)
            parts.append(chunk)
        if not words:
            return [f"{p} ({i}/{len(parts)})" for i, p in enumerate(parts, 1)]
    words, needed = text.split(" "), 0
    while words:
        _, words = _take(words, part_limit(enc) - len(" (99/99)"), enc)
        needed += 1
    raise SMSTooLongError(needed, max_parts, enc)


_PHONE_PREFIXES = {"254": 9, "256": 9, "255": 9}   # Kenya, Uganda, Tanzania: 9 digits after the country code


def normalise_msisdn(raw: str, default_country: str = "254") -> str:
    """'0712 345 678', '+254712345678', '712345678' -> '254712345678'. Raises ValueError for anything else."""
    digits = re.sub(r"\D", "", raw or "")
    if digits.startswith("0") and len(digits) == 10:
        digits = default_country + digits[1:]
    elif len(digits) == 9 and digits[0] in "17":
        digits = default_country + digits
    for cc, rest in _PHONE_PREFIXES.items():
        if digits.startswith(cc) and len(digits) == len(cc) + rest and digits[len(cc)] in "17":
            return digits
    raise ValueError(f"not a Kenyan, Ugandan or Tanzanian mobile number: {raw!r}")


@dataclass
class OutboundSMS:
    to: str
    parts: List[str]
    encoding: str
    units: List[int] = field(default_factory=list)


@dataclass
class InboundSMS:
    sender: str
    text: str
    keyword: Optional[str]


class SMSManager:
    """Prepares outbound messages and parses inbound ones.

    `sender` is called once per part with (msisdn, text); inject the Africa's Talking client (as the notification
    dispatcher does) or a fake in tests. Without one, parts are only logged.
    """

    KEYWORDS = {"HELP", "STOP", "BALANCE", "TAX", "KODI"}

    def __init__(self, sender: Optional[Callable[[str, str], None]] = None, max_parts: int = 3):
        self.sender = sender
        self.max_parts = max_parts

    def prepare(self, to: str, text: str, max_parts: Optional[int] = None) -> OutboundSMS:
        parts = split(text, self.max_parts if max_parts is None else max_parts)
        enc = encoding_of(text)
        units = [sms_length(p, enc) for p in parts]
        assert all(u <= (single_limit(enc) if len(parts) == 1 else part_limit(enc)) for u in units)
        return OutboundSMS(to=normalise_msisdn(to), parts=parts, encoding=enc, units=units)

    def send(self, to: str, text: str, max_parts: Optional[int] = None) -> OutboundSMS:
        msg = self.prepare(to, text, max_parts)
        for part in msg.parts:
            if self.sender:
                self.sender(msg.to, part)
            else:
                logger.info("sms (no sender configured) to=%s units=%d", msg.to, sms_length(part, msg.encoding))
        return msg

    def parse_incoming(self, sender: str, text: str) -> InboundSMS:
        clean = re.sub(r"\s+", " ", (text or "").strip())
        first = clean.split(" ", 1)[0].upper() if clean else ""
        return InboundSMS(sender=normalise_msisdn(sender), text=clean, keyword=first if first in self.KEYWORDS else None)
