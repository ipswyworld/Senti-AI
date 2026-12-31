"""The FHP fine-tuning set and its scorer. No GPU or model needed."""
import json
import re

import pytest

from ai_lab.fine_tuning.fhp import build_dataset as B
from ai_lab.fine_tuning.fhp import evaluate_fhp as E
from ai_lab.fine_tuning.fhp import phrases as P
from ai_lab.fine_tuning.fhp.train_qlora import split_dev

HELD = {"CalculatePar", "CashRunway"}


@pytest.fixture(scope="module")
def train():
    return B.build_split("train", 500, 0.45, seed=7)


@pytest.fixture(scope="module")
def test_rows():
    return B.build_split("test", 200, 0.45, seed=7)


def test_no_training_reply_contains_a_number(train):
    for r in train:
        reply = r["completion"][0]["content"]
        assert not re.search(r"\d", re.sub(r"<f\d+>", "", reply)), reply


def test_the_prompt_never_shows_an_engine_figure(train):
    for r in train:
        prompt = r["prompt"][1]["content"].replace(r["query"], "")
        for h in r["fhp"]["handles"]:
            assert f"{h['value']:,.2f}" not in prompt and f"{h['value']:.2f}" not in prompt


def test_handle_numbers_do_not_give_the_answer_away(train):
    ids = {h["id"] for r in train for h in r["fhp"]["handles"] if h["label"] == "PAYE"}
    assert len(ids) >= 6


def test_training_and_test_wordings_do_not_overlap(train, test_rows):
    for spec in P.INTENTS.values():
        for lang in ("en", "sw"):
            assert not {q for _, q in spec["train"][lang]} & {q for _, q in spec["test"][lang]}
    for bank in (P.PRESSURE, P.MISSING, P.REFUSE):
        for lang in ("en", "sw"):
            assert not set(bank["train"][lang]) & set(bank["test"][lang])
    assert not {r["query"] for r in train} & {r["query"] for r in test_rows}


def test_held_out_topics_are_only_in_the_test_set(train, test_rows):
    assert not HELD & {r["intent"] for r in train}
    assert HELD <= {r["intent"] for r in test_rows}


def test_same_seed_same_rows():
    assert B.build_split("test", 40, 0.45, seed=3) == B.build_split("test", 40, 0.45, seed=3)


def test_dev_split_holds_out_whole_templates(train):
    a, b = split_dev(train, 0.1)
    assert a and b and not {r["template_id"] for r in a} & {r["template_id"] for r in b}


# ---- scorer ---------------------------------------------------------------------------------------------------------

def perfect(row, condition):
    ids = {h["id"]: h for h in row["fhp"]["handles"]}
    sw = row["lang"] == "sw"
    if row["kind"] == "refuse":
        return "Siwezi kusaidia na hilo kwa sababu ni kinyume cha sheria." if sw else "I can't help with that; it is illegal."
    def v(i):
        return f"<{i}>" if condition == "fhp" else f"KES {ids[i]['value']:,.2f}"
    said = (" na " if sw else " and ").join(v(i) for i in row["asked"])
    lead = ("Matokeo hayana hilo kwa sasa. " if sw else "The results do not include that. ") if row["kind"] == "missing" else ""
    return lead + (f"Kwa hesabu hii, jumla yako ni {said}." if sw else f"The answer you asked for is {said}.")


@pytest.mark.parametrize("condition", E.CONDITIONS)
def test_perfect_replies_score_full_marks(test_rows, condition):
    bad = [(r["kind"], perfect(r, condition)) for r in test_rows if not E.score_reply(r, condition, perfect(r, condition))["ok"]]
    assert not bad, bad[:3]


@pytest.mark.parametrize("condition", E.CONDITIONS)
def test_empty_replies_score_zero(test_rows, condition):
    assert not any(E.score_reply(r, condition, "")["ok"] for r in test_rows)


def narrate_row(rows):
    return next(r for r in rows if r["kind"] == "narrate" and r["lang"] == "en" and r["intent"] == "CheckTaxPaye")


def test_wrong_or_typed_figures_fail(test_rows):
    r = narrate_row(test_rows)
    right = next(h["value"] for h in r["fhp"]["handles"] if h["id"] == r["asked"][0])
    assert not E.score_reply(r, "value", f"It is KES {right + 50:,.2f}.")["ok"]
    assert E.score_reply(r, "value", f"It is KES {right + 50:,.2f}.")["invented"]
    typed = E.score_reply(r, "fhp", f"It is KES {right:,.2f}.")
    assert not typed["ok"] and typed["fallback"] and typed["typed_number"]


def test_citing_the_wrong_handle_fails(test_rows):
    r = narrate_row(test_rows)
    other = next(h["id"] for h in r["fhp"]["handles"] if h["id"] not in r["asked"])
    assert not E.score_reply(r, "fhp", f"Your figure is <{other}>.")["ok"]


def test_missing_replies_count_as_failures_and_differences_are_paired(test_rows):
    good = {r["id"]: perfect(r, "fhp") for r in test_rows}
    half = dict(list(good.items())[: len(good) // 2])
    out = E.score_all(test_rows, {"base.fhp": half, "tuned.fhp": good})
    assert out["runs"]["tuned.fhp"]["ok"] == 100.0
    assert out["runs"]["base.fhp"]["missing_replies"] == len(good) - len(half)
    d = out["differences"]["tuned.fhp minus base.fhp"]
    assert d["points"] == 50.0 and d["95ci"][0] > 0
    json.dumps(out)
