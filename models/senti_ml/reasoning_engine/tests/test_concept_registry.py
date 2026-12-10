"""R-9: Concept Registry."""
import copy
import json
from datetime import date, datetime, timezone

import pytest

from models.senti_ml.reasoning_engine.concept_registry import (
    Concept, ConceptRegistry, ConceptRegistryError, UnknownConceptError,
    DEFAULT_CONCEPTS_PATH, default_registry, normalize_tokens,
)
from models.senti_ml.reasoning_engine.financial_state import Period
from models.senti_ml.reasoning_engine.financial_state.types import FinancialSnapshot
from models.senti_ml.tools.formula_chain_planner.full_registry import build_full_metas


@pytest.fixture(scope="module")
def reg():
    return default_registry()


@pytest.fixture(scope="module")
def raw():
    with open(DEFAULT_CONCEPTS_PATH, encoding="utf-8") as fh:
        return json.load(fh)


def c(cid="X", **over):
    d = dict(id=cid, gloss="g", synonyms=["alpha beta"], cue_words=["alpha"], unit="KES", category="Tax")
    d.update(over)
    return d


def registry_of(*concepts):
    return ConceptRegistry.from_dict({"schema_version": 1, "concepts": list(concepts)})


# --- seed data covers what the planner actually uses ----------------------

def test_seed_covers_every_concept_the_planner_uses(reg):
    metas = build_full_metas()
    used = set()
    for m in metas.values():
        used.update(m.inputs.values())
        used.update(m.outputs.values())
    assert len(used) > 100                       # 4 shared pilot + Tax/Loan formula-scoped
    missing = sorted(used - set(reg.ids()))
    assert missing == [], f"planner concepts missing from concepts.json: {missing}"


def test_seed_covers_financial_state_concepts(reg):
    snap = FinancialSnapshot("e", 1, Period("FY", date(2026, 1, 1), date(2026, 12, 31)),
                             datetime(2026, 12, 31, tzinfo=timezone.utc), 1.0, 2.0, 3.0, 4.0)
    for concept in snap.as_concepts():
        assert concept in reg


def test_no_hard_gated_formula_has_concepts(reg):
    # Hard-gated formulas never become plannable, so they must not be
    # resolvable from natural language either.
    for cid in reg.ids():
        assert cid.split(".")[0] not in {"vat_input_deduction", "extra_payment_calculator", "prepayment_penalty"}


def test_every_seed_concept_is_complete(reg):
    for concept in reg:
        assert concept.gloss.strip()
        assert concept.synonyms and concept.cue_words
        assert concept.unit and concept.category
    assert reg.require("AnnualRatePct").unit == "pct"
    assert reg.require("GrossSalaryKES").unit == "KES"
    assert reg.require("LoanTermMonths").unit == "months"


def test_tax_and_loan_categories_present(reg):
    cats = {c.category for c in reg}
    assert {"Tax", "Loan", "Payroll", "FinancialState"} <= cats
    assert reg.require("excise_duty.price").category == "Tax"
    assert reg.require("loan_to_value_ratio.ltv").category == "Loan"


def test_seed_file_round_trips(reg, raw):
    assert ConceptRegistry.from_dict(reg.to_dict()).to_dict() == reg.to_dict()
    assert reg.to_dict()["concepts"] == raw["concepts"]      # file is already canonical (sorted by id)


# --- lookups: exact, deterministic, never a guess -------------------------

def test_get_require_and_unknown(reg):
    assert reg.get("NetPayKES").id == "NetPayKES"
    assert reg.get("NoSuchConcept") is None
    assert reg.get("netpaykes") is None              # ids are case-sensitive; no fuzzy id match
    with pytest.raises(UnknownConceptError):
        reg.require("NoSuchConcept")
    assert "NetPayKES" in reg and "nope" not in reg


def test_by_synonym_exact_and_normalized(reg):
    assert reg.by_synonym("take home pay").id == "NetPayKES"
    assert reg.by_synonym("  Take-Home   PAY ").id == "NetPayKES"     # case / punctuation / spacing
    assert reg.by_synonym("gross salary").id == "GrossSalaryKES"
    assert reg.by_synonym("Loan Terms").id == "LoanTermMonths"          # plural stem


def test_unknown_phrase_is_none_never_nearest(reg):
    for phrase in ["gros salary", "take home", "salary gross", "quantum flux", "", "   ", "!!!"]:
        got = reg.by_synonym(phrase)
        # "take home" is a real synonym; the rest must all be None
        assert (got is not None) == (phrase == "take home"), phrase
    assert reg.by_synonym(None) is None
    assert reg.by_synonym(42) is None


def test_by_cue_sorted_and_empty_for_unknown(reg):
    hits = reg.by_cue("salary")
    assert "GrossSalaryKES" in {h.id for h in hits}
    assert [h.id for h in hits] == sorted(h.id for h in hits)
    assert reg.by_cue("zzzz") == ()
    assert reg.by_cue("two words") == ()
    assert reg.by_cue("") == ()
    assert len(reg.by_cue("loan")) > 3          # shared cues are legitimate


def test_determinism(reg):
    a = ConceptRegistry.from_json_file(DEFAULT_CONCEPTS_PATH)
    b = ConceptRegistry.from_json_file(DEFAULT_CONCEPTS_PATH)
    assert a.ids() == b.ids() == tuple(sorted(a.ids()))
    assert [x.to_dict() for x in a] == [x.to_dict() for x in b]
    assert default_registry() is default_registry()


def test_input_order_does_not_change_registry():
    x, y = c("A", synonyms=["one two"]), c("B", synonyms=["three four"])
    assert registry_of(x, y).ids() == registry_of(y, x).ids() == ("A", "B")
    assert registry_of(x, y).to_dict() == registry_of(y, x).to_dict()


def test_normalize_tokens():
    assert normalize_tokens("Take-Home Pay, KES 100,000!") == ("take", "home", "pay", "kes", "100", "000")
    assert normalize_tokens("Litres of GAINS") == ("litre", "of", "gain")
    assert normalize_tokens("class") == ("class",)       # "ss" is not a plural
    assert normalize_tokens("") == ()


# --- load-time validation --------------------------------------------------

def test_duplicate_id_rejected():
    with pytest.raises(ConceptRegistryError, match="duplicate concept id"):
        registry_of(c("A"), c("A", synonyms=["other thing"]))


def test_synonym_claimed_by_two_concepts_rejected():
    with pytest.raises(ConceptRegistryError, match="claimed by both"):
        registry_of(c("A", synonyms=["shared phrase"]), c("B", synonyms=["Shared  Phrase"]))


def test_shared_cue_words_are_allowed_and_visible():
    r = registry_of(c("A", synonyms=["a one"], cue_words=["loan"]), c("B", synonyms=["b two"], cue_words=["loan"]))
    assert [x.id for x in r.by_cue("loan")] == ["A", "B"]


@pytest.mark.parametrize("override, match", [
    (dict(gloss=""), "gloss"),
    (dict(gloss=None), "gloss"),
    (dict(synonyms=[]), "synonyms must not be empty"),
    (dict(synonyms="alpha"), "list of strings"),
    (dict(synonyms=["ok", "!!!"]), "non-empty text"),
    (dict(synonyms=["a b", "A  B"]), "duplicate"),
    (dict(cue_words=[]), "cue_words must not be empty"),
    (dict(cue_words=["two words"]), "single word"),
    (dict(unit=""), "unit"),
    (dict(id=""), "id"),
])
def test_bad_concepts_rejected(override, match):
    with pytest.raises(ConceptRegistryError, match=match):
        registry_of(c(**override))


def test_bad_files_rejected(raw, tmp_path):
    with pytest.raises(ConceptRegistryError, match="schema_version"):
        ConceptRegistry.from_dict({"schema_version": 99, "concepts": []})
    with pytest.raises(ConceptRegistryError):
        ConceptRegistry.from_dict({"concepts": []})
    with pytest.raises(ConceptRegistryError, match="unknown keys"):
        registry_of({**c(), "embedding": [0.1]})
    with pytest.raises(ConceptRegistryError, match="missing keys"):
        registry_of({"id": "A", "gloss": "g"})
    bad = tmp_path / "bad.json"
    bad.write_text("{nope", encoding="utf-8")
    with pytest.raises(ConceptRegistryError, match="invalid JSON"):
        ConceptRegistry.from_json_file(bad)
    good = tmp_path / "good.json"
    good.write_text(json.dumps(raw), encoding="utf-8")
    assert len(ConceptRegistry.from_json_file(good)) == len(raw["concepts"])


def test_seed_synonyms_are_globally_unique(raw):
    # Same guarantee ConceptRegistry enforces at load, asserted on the raw file
    # so a failure names the offending phrase directly.
    seen = {}
    for row in raw["concepts"]:
        for s in row["synonyms"]:
            key = normalize_tokens(s)
            assert key not in seen, f"{s!r} in both {seen.get(key)} and {row['id']}"
            seen[key] = row["id"]
