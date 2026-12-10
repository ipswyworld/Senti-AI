"""
SMS channel: measuring, splitting and parsing. Run:  pytest channels/sms/test_sms_manager.py -v
"""
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from channels.sms.manager import (  # noqa: E402
    SMSManager, SMSTooLongError, encoding_of, fits_single, normalise_msisdn, sms_length, split)


def test_gsm7_extension_characters_cost_two():
    assert encoding_of("PAYE KES 5,845.85") == "GSM-7"
    assert sms_length("a{b}") == 6          # { and } are in the extension table
    assert sms_length("Kodi: €10") == 10    # € costs 2


def test_non_gsm_characters_switch_to_ucs2():
    assert encoding_of("Asante 🙏") == "UCS-2"
    assert sms_length("🙏") == 2            # one emoji is two UTF-16 code units


def test_exactly_160_gsm7_fits_one_sms_and_161_does_not():
    assert fits_single("x" * 160)
    assert not fits_single("x" * 161)
    assert split("x" * 160) == ["x" * 160]


def test_ucs2_single_limit_is_70():
    assert fits_single("é" * 0 + "ж" * 70)   # Cyrillic is outside GSM-7
    assert not fits_single("ж" * 71)


def test_split_parts_each_fit_and_carry_markers():
    text = " ".join(["Kodi ya mapato"] * 30)           # 449 characters
    # each part holds 153 - len(" (i/n)") = 147: 3 x 147 = 441 < 449, so it takes 4 parts
    parts = split(text, max_parts=4)
    assert len(parts) == 4
    for i, p in enumerate(parts, 1):
        assert p.endswith(f"({i}/4)")
        assert sms_length(p) <= 153
    # nothing lost: rejoining the bodies gives the text back
    assert " ".join(p.rsplit(" (", 1)[0] for p in parts) == text


def test_extension_characters_are_counted_when_splitting():
    text = "{" * 100                                    # 200 units, one long "word"
    parts = split(text, max_parts=3)
    assert len(parts) == 2 and all(sms_length(p) <= 153 for p in parts)


def test_too_long_is_refused_not_truncated():
    with pytest.raises(SMSTooLongError) as e:
        split("word " * 200, max_parts=2)
    assert e.value.parts_needed > 2 and e.value.encoding == "GSM-7"


@pytest.mark.parametrize("raw,expected", [
    ("0712 345 678", "254712345678"), ("+254712345678", "254712345678"), ("712345678", "254712345678"),
    ("0110123456", "254110123456"), ("+256772123456", "256772123456"), ("255712345678", "255712345678"),
])
def test_msisdn_normalisation(raw, expected):
    assert normalise_msisdn(raw) == expected


@pytest.mark.parametrize("bad", ["020123456", "12345", "", "+1 202 555 0100"])
def test_non_mobile_numbers_are_refused(bad):
    with pytest.raises(ValueError):
        normalise_msisdn(bad)


def test_manager_sends_each_part_and_parses_keywords():
    sent = []
    mgr = SMSManager(sender=lambda to, text: sent.append((to, text)), max_parts=3)
    msg = mgr.send("0712345678", "Habari " * 40)
    assert msg.to == "254712345678" and len(sent) == len(msg.parts) == 2
    assert all(u <= 153 for u in msg.units)
    inbound = mgr.parse_incoming("+254 712 345 678", "  kodi   ya mshahara 50000 ")
    assert inbound.keyword == "KODI" and inbound.text == "kodi ya mshahara 50000"
