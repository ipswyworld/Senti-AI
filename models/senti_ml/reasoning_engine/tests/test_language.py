"""R-10 (deterministic part): closed-vocabulary language step L."""
import ast
import inspect
from datetime import date, datetime, timedelta, timezone

import pytest

from models.senti_ml.reasoning_engine import language
from models.senti_ml.reasoning_engine.concept_registry import ConceptRegistry, default_registry
from models.senti_ml.reasoning_engine.decision import decide
from models.senti_ml.reasoning_engine.facts import FactStatus, FactValidationError
from models.senti_ml.reasoning_engine.language import (
    DiscardReason, _find_numbers, extract_facts, match_phrase,
)
from models.senti_ml.reasoning_engine.result import Answer
from models.senti_ml.tools.formula_chain_planner.meta_registry import calculate_emi, calculate_paye_ke

T = date(2026, 9, 30)
FULL = ("I earn a gross salary of KES 100,000 and want a loan of KES 500,000 "
        "at an interest rate of 14% for 36 months")


@pytest.fixture(scope="module")
def reg():
    return default_registry()


def facts_of(text, reg, **kw):
    res = extract_facts(text, reg, T, **kw)
    return {f.concept: f for f in res.facts}, res


def small(*concepts):
    return ConceptRegistry.from_dict({"schema_version": 1, "concepts": list(concepts)})


def cpt(cid, syn, cues, unit=None):
    return dict(id=cid, gloss="g", synonyms=syn, cue_words=cues, unit=unit, category="Test")


# --- happy path -------------------------------------------------------------

def test_full_sentence_extracts_four_given_facts_in_text_order(reg):
    by, res = facts_of(FULL, reg)
    assert [f.concept for f in res.facts] == ["GrossSalaryKES", "LoanPrincipalKES", "AnnualRatePct", "LoanTermMonths"]
    assert [f.value for f in res.facts] == [100000.0, 500000.0, 14.0, 36.0]
    assert res.discarded == ()
    for f in res.facts:
        assert f.status is FactStatus.GIVEN and f.time == T and f.source == "user_query"
        assert 0.3 <= f.confidence <= 1.0
    assert by["GrossSalaryKES"].confidence == pytest.approx(1.0)     # exact phrase, leading context, cue support


def test_provenance_records_tier_and_span(reg):
    res = extract_facts("gross salary of KES 100,000", reg, T, source="chat:42")
    f = res.facts[0]
    assert f.source == "chat:42"
    start, end = (int(x) for x in f.provenance[1].removeprefix("span:").split("-"))
    assert "gross salary of KES 100,000"[start:end] == "KES 100,000"
    assert f.provenance[2] == "text:KES 100,000" and f.provenance[0].startswith("L:closed-vocabulary tier")


def test_time_is_explicit_date_or_aware_datetime(reg):
    aware = datetime(2026, 9, 30, 8, 0, tzinfo=timezone(timedelta(hours=3)))
    assert extract_facts("gross salary 5000", reg, aware).facts[0].time == aware
    with pytest.raises(FactValidationError):
        extract_facts("gross salary 5000", reg, datetime(2026, 9, 30, 8, 0))        # naive
    with pytest.raises(FactValidationError):
        extract_facts("gross salary 5000", reg, None)                                # no implicit "now"
    with pytest.raises(FactValidationError):
        extract_facts("no numbers here", reg, "2026-09-30")                          # checked even with no numbers
    with pytest.raises(TypeError):
        extract_facts(None, reg, T)


def test_empty_and_numberless_text(reg):
    for text in ["", "   ", "what is my take home pay?"]:
        res = extract_facts(text, reg, T)
        assert res.facts == () and res.discarded == ()


# --- number formats ---------------------------------------------------------

@pytest.mark.parametrize("text, value", [
    ("gross salary of 100,000", 100000.0),
    ("gross salary of 100000", 100000.0),
    ("gross salary of 100000.50", 100000.5),
    ("gross salary of 100k", 100000.0),
    ("gross salary of 1.5 million", 1500000.0),
    ("gross salary of 2mn", 2000000.0),
    ("gross salary of KES 1,234,567", 1234567.0),
    ("gross salary of Ksh500000", 500000.0),
    ("gross salary of kshs 80 thousand", 80000.0),
])
def test_number_formats(reg, text, value):
    by, res = facts_of(text, reg)
    assert by["GrossSalaryKES"].value == value, res


@pytest.mark.parametrize("text", ["interest rate of 14%", "interest rate of 14 %", "interest rate of 14 percent",
                                   "interest rate of 14 per cent"])
def test_percent_forms(reg, text):
    by, _ = facts_of(text, reg)
    assert by["AnnualRatePct"].value == 14.0


def test_m_is_not_read_as_million(reg):
    nums = _find_numbers("loan term 36m")
    assert nums[0].value == 36.0          # never 36,000,000


def test_numbers_glued_to_words_are_not_numbers():
    assert _find_numbers("co2 emissions abc123 x9") == []


# --- discard and report, never guess ---------------------------------------

def test_unmatched_numbers_are_discarded_and_reported(reg):
    by, res = facts_of("my take home pay is 80k, VAT is 16% in 2025 and I have 5 cats", reg)
    assert set(by) == {"NetPayKES"} and by["NetPayKES"].value == 80000.0
    reported = {d.text: d for d in res.discarded}
    assert set(reported) == {"16%", "2025", "5"}
    assert all(d.reason is DiscardReason.NO_MATCH for d in reported.values())
    assert reported["2025"].value == 2025.0 and reported["2025"].detail
    # positions point back into the original text
    text = "my take home pay is 80k, VAT is 16% in 2025 and I have 5 cats"
    for d in reported.values():
        assert text[d.start:d.end] == d.text


def test_bare_percent_is_not_guessed_as_the_only_percent_concept(reg):
    # AnnualRatePct is the only registry concept with unit pct, but "16%" with
    # no rate words around it must not be assigned to it by elimination.
    by, res = facts_of("the rate of vat is 16%", reg)
    assert "AnnualRatePct" not in by
    assert res.discarded[0].reason is DiscardReason.NO_MATCH


def test_unit_mismatch_is_discarded_with_candidates_listed(reg):
    by, res = facts_of("gross salary of 14%", reg)           # a % can never be a KES amount
    assert by == {}
    d = res.discarded[0]
    assert d.reason is DiscardReason.NO_MATCH and "GrossSalaryKES" in d.candidates and "'pct'" in d.detail
    by, res = facts_of("interest rate of KES 14", reg)         # ...nor a KES amount a rate
    assert "AnnualRatePct" not in by and res.discarded
    by, res = facts_of("loan term of 14%", reg)
    assert by == {} and res.discarded[0].reason is DiscardReason.NO_MATCH


def test_percent_never_binds_to_fraction_rates(reg):
    # heloc_apr-style concepts hold fractions (0.14), not percent numbers.
    by, res = facts_of("heloc rate of 14%", reg)
    assert by == {}
    assert "heloc_minimum_payment.apr" in res.discarded[0].candidates


def test_conflicting_numbers_for_one_concept_are_both_dropped(reg):
    by, res = facts_of("gross salary 100000 and gross salary 120000", reg)
    assert by == {}
    assert [d.reason for d in res.discarded] == [DiscardReason.CONFLICTING_VALUES] * 2
    assert {d.value for d in res.discarded} == {100000.0, 120000.0}


def test_repeated_identical_number_is_deduplicated_and_reported(reg):
    by, res = facts_of("gross salary 100000 and again gross salary 100000", reg)
    assert len(res.facts) == 1 and res.facts[0].value == 100000.0
    assert [d.reason for d in res.discarded] == [DiscardReason.DUPLICATE]


# --- three tiers ------------------------------------------------------------

def test_tier1_unique_phrase_and_longest_phrase_wins(reg):
    m = match_phrase("take home pay", reg)
    assert (m.concept_id, m.tier, m.reason) == ("NetPayKES", 1, None)
    by, _ = facts_of("loan amount for ltv of 400,000", reg)
    assert set(by) == {"loan_to_value_ratio.loan"}             # 3-word phrase beats "loan amount" / "loan"
    by, _ = facts_of("loan amount of 400,000", reg)
    assert set(by) == {"LoanPrincipalKES"}


def test_tier2_cue_word_breaks_a_tie_at_a_discount():
    r = small(cpt("A", ["alpha beta"], ["alpha"]), cpt("B", ["beta gamma"], ["delta"]))
    res = extract_facts("alpha beta gamma 42", r, T)
    assert [f.concept for f in res.facts] == ["A"]
    assert res.facts[0].provenance[0] == "L:closed-vocabulary tier2"
    tier1_conf = 1.0 * (0.9 + 0.1 * 0.5)
    assert res.facts[0].confidence == pytest.approx(language.TIER2_DISCOUNT * tier1_conf)


def test_tier3_tie_that_cues_cannot_break_is_unresolved():
    r = small(cpt("A", ["alpha beta"], ["alpha"]), cpt("B", ["beta gamma"], ["gamma"]))
    res = extract_facts("alpha beta gamma 42", r, T)          # both cues present: equal evidence
    assert res.facts == ()
    d = res.discarded[0]
    assert d.reason is DiscardReason.AMBIGUOUS and d.candidates == ("A", "B")
    r = small(cpt("A", ["alpha beta"], ["one"]), cpt("B", ["beta gamma"], ["two"]))
    assert extract_facts("alpha beta gamma 42", r, T).discarded[0].reason is DiscardReason.AMBIGUOUS  # no cues at all


def test_cue_only_needs_two_leading_cues_and_a_strict_winner():
    r = small(cpt("A", ["zzz one"], ["salary", "pay"]))
    ok = extract_facts("salary pay 42", r, T)                               # two leading cues: accepted, modest confidence
    assert ok.facts[0].concept == "A" and ok.facts[0].confidence == pytest.approx(0.6)
    one = extract_facts("salary 42", r, T)                                  # a single generic cue is not enough
    assert one.facts == () and one.discarded[0].reason is DiscardReason.NO_MATCH
    weak = extract_facts("42 salary pay", r, T)                             # trailing cues are discounted below the bar
    assert weak.facts == () and weak.discarded[0].reason is DiscardReason.NO_MATCH
    r2 = small(cpt("A", ["zzz one"], ["salary", "pay"]), cpt("B", ["yyy two"], ["salary", "pay"]))
    tie = extract_facts("salary pay 42", r2, T)
    assert tie.facts == () and tie.discarded[0].reason is DiscardReason.AMBIGUOUS


def test_unit_hint_breaks_a_tie_but_at_a_discount():
    r = small(cpt("A", ["alpha beta"], ["one"], unit="KES"), cpt("B", ["beta gamma"], ["two"], unit="pct"))
    res = extract_facts("alpha beta gamma KES 42", r, T)
    assert [f.concept for f in res.facts] == ["A"]
    assert res.facts[0].provenance[0].endswith("tier2")
    assert res.facts[0].confidence == pytest.approx(language.TIER2_DISCOUNT * 0.9)


def test_unit_hint_never_reroutes_to_a_weaker_candidate():
    r = small(cpt("Strong", ["heloc rate"], ["one"], unit="fraction"), cpt("Weak", ["rate"], ["two"], unit="pct"))
    res = extract_facts("heloc rate of 14%", r, T)
    assert res.facts == () and res.discarded[0].reason is DiscardReason.NO_MATCH
    assert res.discarded[0].candidates == ("Strong",)


def test_phrase_evidence_beats_cue_only_candidates():
    r = small(cpt("A", ["salary"], ["x"]), cpt("B", ["zzz"], ["salary", "pay"]))
    res = extract_facts("salary pay 42", r, T)
    assert [f.concept for f in res.facts] == ["A"]


def test_leading_context_outweighs_trailing_context(reg):
    by, res = facts_of("salary 100000 income tax 20000", reg)   # no clause boundary between the numbers
    assert by["GrossSalaryKES"].value == 100000.0 and by["TaxAmountKES"].value == 20000.0


def test_clause_boundaries_keep_contexts_apart(reg):
    by, _ = facts_of("salary of 100000 and a loan of 500000", reg)
    assert by["GrossSalaryKES"].value == 100000.0 and by["LoanPrincipalKES"].value == 500000.0
    by, _ = facts_of("salary of 100000, loan of 500000", reg)
    assert by["GrossSalaryKES"].value == 100000.0 and by["LoanPrincipalKES"].value == 500000.0


def test_unit_word_after_number_filters_concepts(reg):
    by, _ = facts_of("5000 litres of beer", reg)
    assert by["excise_duty_beer.litres"].value == 5000.0
    by, _ = facts_of("loan term 36 months", reg)
    assert by["LoanTermMonths"].value == 36.0


# --- closed vocabulary, determinism, no LLM/network -------------------------

def test_only_registry_concepts_can_be_emitted(reg):
    only = small(cpt("OnlyThis", ["gross salary"], ["salary"], unit="KES"))
    res = extract_facts(FULL, only, T)
    assert {f.concept for f in res.facts} <= {"OnlyThis"}
    for text in [FULL, "gift value 5000", "salary 1 tax 2 loan 3"]:
        assert {f.concept for f in extract_facts(text, reg, T).facts} <= set(reg.ids())


def test_match_phrase_resolves_or_returns_none(reg):
    assert match_phrase("gross salary", reg).concept_id == "GrossSalaryKES"
    for junk in ["quantum flux", "", "   ", "!!!"]:
        m = match_phrase(junk, reg)
        assert m.concept_id is None and m.reason is DiscardReason.NO_MATCH and m.confidence == 0.0


def test_deterministic_and_registry_order_independent(reg):
    a = extract_facts(FULL, reg, T)
    b = extract_facts(FULL, reg, T)
    assert a == b
    rows = list(reg.to_dict()["concepts"])
    shuffled = ConceptRegistry.from_dict({"schema_version": 1, "concepts": rows[::-1]})
    assert extract_facts(FULL, shuffled, T) == a


def test_language_module_uses_no_network_or_model_libraries():
    tree = ast.parse(inspect.getsource(language))
    imported = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            imported |= {n.name.split(".")[0] for n in node.names}
        elif isinstance(node, ast.ImportFrom) and node.level == 0:
            imported.add((node.module or "").split(".")[0])
    stdlib = {"__future__", "re", "dataclasses", "datetime", "enum", "typing"}
    assert imported <= stdlib, f"unexpected imports: {imported - stdlib}"


# --- end to end: L -> D ------------------------------------------------------

def test_l_output_feeds_the_decision_layer(reg):
    facts = extract_facts(FULL, reg, T).facts
    emi = decide("MonthlyEMIKES", facts)
    assert isinstance(emi, Answer)
    assert emi.value == pytest.approx(calculate_emi(500000.0, 14.0, 36))
    # gamma = product of L's match confidences and the formula's 0.97
    conf = {f.concept: f.confidence for f in facts}
    assert emi.confidence == pytest.approx(
        conf["LoanPrincipalKES"] * conf["AnnualRatePct"] * conf["LoanTermMonths"] * 0.97)

    net = decide("NetPayKES", facts)
    assert isinstance(net, Answer)
    assert net.value == pytest.approx(round(100000.0 - calculate_paye_ke(100000.0), 2))


def test_discarded_number_means_missing_input_downstream(reg):
    # The rate was stated without saying what it is; L drops it, D then says what is missing.
    facts = extract_facts("loan of 500,000 at 14% for 36 months", reg, T).facts
    got = decide("MonthlyEMIKES", facts)
    assert got.code.value == "missing_inputs" and got.details == ("AnnualRatePct",)
