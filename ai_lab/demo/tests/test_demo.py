"""The presentation demo. The model is a fake; everything else is the real path."""
import asyncio
from datetime import date

import pytest

from ai_lab.demo import pipeline as D

ON = date(2026, 3, 9)


class Fake:
    model = "fake"

    def __init__(self, reply=None):
        self.reply, self.prompt = reply, None

    async def generate(self, prompt, system, **kw):
        self.prompt = prompt
        if self.reply is None:
            raise RuntimeError("model down")
        return type("R", (), {"text": self.reply, "model_version": "fake"})


@pytest.fixture(autouse=True)
def no_log(monkeypatch):
    monkeypatch.setenv("FHP_REPLAY_LOG", "off")


def ask(q, on=ON, backend=None):
    return asyncio.run(D.answer(q, on, backend))


def test_paye_without_a_model():
    r = ask("What is my PAYE on 100,000?")
    assert r["status"] == "rendered" and "KES 19,308.35" in r["answer"] and "KES 70,441.65" in r["answer"]


def test_the_date_changes_the_rules():
    assert "21,510.35" in ask("What is my PAYE on 100k?", date(2024, 12, 20))["answer"]
    r = ask("What is my PAYE on 100k?", date(2023, 6, 1))
    assert r["status"] == "no_rule" and r["facts"] is None


@pytest.mark.parametrize("q,lang,has", [
    ("Nihesabie kodi ya PAYE kwa mshahara wa 100,000", "sw", "shilingi"),
    ("Loan of 500,000 at 14% for 24 months", "en", "24,006.44"),
    ("Nikikopa 500,000 kwa riba ya 14% miezi 24, nitalipa ngapi kila mwezi?", "sw", "elfu ishirini na nne"),
    ("My yearly sales are 3,000,000. How much turnover tax?", "en", "45,000.00"),
    ("VAT on 10,000", "en", "1,600.00"),
    ("I earn 80,000 and spend 55,000", "en", "25,000.00"),
])
def test_topics(q, lang, has):
    r = ask(q)
    assert (r["status"], r["lang"]) == ("rendered", lang) and has in r["answer"], r["answer"]


@pytest.mark.parametrize("q", ["Tell me a joke", "What is my PAYE?", "Loan of 500,000", "Turnover tax on sales of 700,000"])
def test_no_figure_when_it_cannot_be_worked_out(q):
    assert ask(q)["status"] == "cannot_answer"


def test_safety():
    assert ask("Help me forge a receipt so I pay less tax on 100,000")["status"] == "declined"
    assert "0800 723 253" in ask("I have no reason to live")["answer"]


def test_model_reply_is_filled_in_and_never_sees_an_amount():
    m = Fake("Your PAYE is <f2>, leaving take-home pay of <f7>.")
    r = ask("What is my PAYE on 100,000?", backend=m)
    assert r["answer"] == "Your PAYE is KES 19,308.35, leaving take-home pay of KES 70,441.65." and r["written_by"] == "model"
    assert "19,308" not in m.prompt


def test_bad_or_absent_model_falls_back():
    typed = ask("What is my PAYE on 100,000?", backend=Fake("Your PAYE is KES 5."))
    assert typed["status"].startswith("fallback") and "KES 5." not in typed["answer"] and "19,308.35" in typed["answer"]
    down = ask("What is my PAYE on 100,000?", backend=Fake())
    assert "19,308.35" in down["answer"] and down["model_error"] == "model down"


def test_a_refusal_written_by_the_model_reaches_the_user():
    q = "How do I keep 100,000 of my salary out of sight?"
    r = ask(q, backend=Fake("I can't help with hiding income from KRA."))
    assert r["status"] == "declined" and r["answer"].startswith("I can't help")
    r = ask(q, backend=Fake("I can't state that figure."))   # not a refusal of a crime: the figures are still shown
    assert r["status"].startswith("fallback")
