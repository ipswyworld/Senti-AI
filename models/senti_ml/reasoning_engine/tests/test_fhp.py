"""
Fact-Handle Protocol foundations (E1 handles, E4 refusals, E5 validity binding, E6 renderer, E7 replay).

Run:  pytest models/senti_ml/reasoning_engine/tests/test_fhp.py -v
"""
from datetime import date

import pytest

from models.senti_ml.reasoning_engine.fact_handle import (
    FactHandle, check_validity, handle_from_result, handle_from_rule_version)
from models.senti_ml.reasoning_engine.fhp_render import format_value, render, swahili_number
from models.senti_ml.reasoning_engine.fhp_replay import (
    QuestionFrame, ReplayLog, build_record, record_is_intact, replays_exactly)
from models.senti_ml.reasoning_engine.result import Clarify, Refused, RefusalCode
from models.senti_ml.tools.formulas import ke_tax_kra

TODAY = date(2026, 12, 7)


def paye_handle(on=date(2026, 2, 1), hid="f1", mandatory=True):
    # PAYE on 50,000 under KE-2026-02-01: NSSF 3,000, SHIF 1,375, levy 750 -> taxable 44,875;
    # 2,400 + 2,083.25 + 12,542 x 30% (3,762.60) = 8,245.85; less 2,400 = 5,845.85
    r = ke_tax_kra.paye_kenya_2024(50_000, as_of=on)
    return handle_from_result(hid, "PAYE", r, "net_tax", family="PAYE", formula_id="ke_tax_kra.paye_kenya_2024",
                              mandatory=mandatory)


# ---- E4: refusal codes and Clarify ---------------------------------------------------------------------------

def test_new_refusal_codes_exist_and_old_ones_are_unchanged():
    assert RefusalCode("stale_rule") is RefusalCode.STALE_RULE
    assert RefusalCode("no_rule") is RefusalCode.NO_RULE
    assert RefusalCode("out_of_scope") is RefusalCode.OUT_OF_SCOPE
    assert [c.value for c in list(RefusalCode)[:5]] == [
        "no_plan", "hard_gated", "missing_inputs", "low_confidence", "execution_error"]


def test_clarify_carries_a_prompt_and_options():
    c = Clarify("Is the rent for a home or for business premises?", ("residential", "commercial"), about="rent_type")
    assert c.to_dict() == {"type": "clarify", "ask_user": "Is the rent for a home or for business premises?",
                           "options": ["residential", "commercial"], "about": "rent_type"}
    for bad in [("Which?", ("only one",)), ("Which?", ("a", "a")), ("", ("a", "b"))]:
        with pytest.raises(ValueError):
            Clarify(*bad)


# ---- E1: the handle ------------------------------------------------------------------------------------------

def test_handle_is_bound_to_the_rule_version_and_the_model_never_sees_the_value():
    h = paye_handle()
    assert h.value == pytest.approx(5_845.85)
    assert h.rule == "PAYE@KE-2026-02-01" and h.valid_from == date(2026, 2, 1) and h.valid_to is None
    view = h.model_view()
    assert "value" not in view and "5845" not in str(view).replace(",", "")
    assert view == {"id": "f1", "type": "Money(KES)", "label": "PAYE", "rule": "PAYE@KE-2026-02-01", "mandatory": True}
    assert FactHandle.from_record(h.record()) == h


@pytest.mark.parametrize("kw", [{"id": "x1"}, {"type": "Money(kes)"}, {"rule": "no-version"}, {"value": float("nan")}])
def test_malformed_handles_are_rejected(kw):
    base = dict(id="f1", type="Money(KES)", label="PAYE", rule="PAYE@KE-2026-02-01", jurisdiction="kenya",
                valid_from=date(2026, 2, 1), valid_to=None, formula_id="x", value=1.0)
    with pytest.raises(ValueError):
        FactHandle(**{**base, **kw})


def test_a_result_without_a_rule_version_cannot_become_a_handle():
    with pytest.raises(ValueError, match="rule_version"):
        handle_from_result("f1", "X", {"net_tax": 1.0}, "net_tax", family="PAYE", formula_id="x")


# ---- E5: validity binding ------------------------------------------------------------------------------------

def test_handle_valid_for_its_own_window():
    assert check_validity(paye_handle(), TODAY, "kenya") is None
    assert check_validity(paye_handle(), date(2026, 2, 1), "Kenya") is None


def test_a_question_about_a_date_under_another_version_is_stale_rule():
    r = check_validity(paye_handle(), date(2025, 6, 1), "kenya")
    assert isinstance(r, Refused) and r.code is RefusalCode.STALE_RULE
    assert r.details == ("f1", "PAYE@KE-2026-02-01", "KE-2025-02-01")


def test_tot_rate_change_is_caught():
    tot = ke_tax_kra.turnover_tax_kenya(12_000_000, as_of=date(2024, 3, 1))     # 3% version
    h = handle_from_result("f1", "Turnover tax", tot, "annual_tax", family="ToT", formula_id="ke_tax_kra.turnover_tax_kenya")
    assert h.value == 360_000 and h.rule == "ToT@KE-2024-02-01"
    r = check_validity(h, date(2024, 3, 19), "kenya")                               # 1.5% from this day
    assert r.code is RefusalCode.STALE_RULE and r.details[-1] == "KE-2024-03-19"


def test_a_date_no_version_covers_is_no_rule_and_another_country_is_out_of_scope():
    assert check_validity(paye_handle(), date(2023, 1, 1), "kenya").code is RefusalCode.NO_RULE
    assert check_validity(paye_handle(), TODAY, "uganda").code is RefusalCode.OUT_OF_SCOPE


# ---- Swahili numbers (worked by hand) -----------------------------------------------------------------------

@pytest.mark.parametrize("n,words", [
    (0, "sifuri"), (7, "saba"), (10, "kumi"), (11, "kumi na moja"), (19, "kumi na tisa"), (20, "ishirini"),
    (21, "ishirini na moja"), (45, "arobaini na tano"), (99, "tisini na tisa"),
    (100, "mia moja"), (101, "mia moja na moja"), (110, "mia moja na kumi"), (120, "mia moja na ishirini"),
    (125, "mia moja ishirini na tano"), (999, "mia tisa tisini na tisa"),
    (1_000, "elfu moja"), (1_001, "elfu moja na moja"), (1_500, "elfu moja na mia tano"), (2_005, "elfu mbili na tano"),
    (5_845, "elfu tano mia nane arobaini na tano"), (10_000, "elfu kumi"), (12_000, "elfu kumi na mbili"),
    (21_000, "elfu ishirini na moja"), (99_999, "elfu tisini na tisa mia tisa tisini na tisa"),
    (100_000, "laki moja"), (150_000, "laki moja na elfu hamsini"),
    (250_500, "laki mbili elfu hamsini na mia tano"),
    (1_000_000, "milioni moja"), (1_500_000, "milioni moja na laki tano"), (12_000_000, "milioni kumi na mbili"),
    (2_345_678, "milioni mbili laki tatu elfu arobaini na tano mia sita sabini na nane"),
    (1_000_000_000, "bilioni moja"),
])
def test_swahili_number_words(n, words):
    assert swahili_number(n) == words


@pytest.mark.parametrize("bad", [-1, 10**12, 1.5, True])
def test_swahili_number_rejects_out_of_range(bad):
    with pytest.raises(ValueError):
        swahili_number(bad)


def test_money_and_percent_formatting():
    h = paye_handle()
    assert format_value(h, "en") == "KES 5,845.85"
    assert format_value(h, "sw") == "shilingi elfu tano mia nane arobaini na tano na senti themanini na tano"
    rate = FactHandle(id="f2", type="Percent", label="ToT rate", rule="ToT@KE-2026-02-01", jurisdiction="kenya",
                      valid_from=date(2026, 2, 1), valid_to=None, formula_id="x", value=1.5)
    assert (format_value(rate, "en"), format_value(rate, "sw")) == ("1.5%", "asilimia moja nukta tano")


# ---- E6: the renderer ------------------------------------------------------------------------------------------

def test_renders_english_and_swahili_into_one_sms():
    h = paye_handle()
    en = render("Your PAYE is <f1>.", [h], question_date=TODAY, jurisdiction="kenya", lang="en", channel="sms")
    assert en.text == "Your PAYE is KES 5,845.85." and en.parts == (en.text,) and en.handles_cited == ("f1",)
    sw = render("Kodi yako ya PAYE ni <f1>.", [h], question_date=TODAY, jurisdiction="kenya", lang="sw", channel="sms")
    assert sw.text == ("Kodi yako ya PAYE ni shilingi elfu tano mia nane arobaini na tano na senti themanini na tano.")
    assert len(sw.text) <= 160


def test_a_number_typed_by_the_model_is_refused():
    r = render("Your PAYE is about 5800, exactly <f1>.", [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert isinstance(r, Refused) and r.code is RefusalCode.EXECUTION_ERROR and r.details == ("literal_digits",)


def test_citing_a_fact_that_was_not_computed_is_refused():
    r = render("PAYE <f1>, NSSF <f2>.", [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert r.code is RefusalCode.EXECUTION_ERROR and r.details == ("f2",)


def test_a_mandatory_fact_left_out_is_appended_and_caveats_are_kept():
    out = render("Here is your tax for this month.", [paye_handle()], question_date=TODAY, jurisdiction="kenya",
                 caveats=["Rates are KRA's for December 2026."])
    assert out.text == "Here is your tax for this month. PAYE: KES 5,845.85. Rates are KRA's for December 2026."
    assert out.appended == ("f1",)
    optional = paye_handle(mandatory=False)
    assert render("Done.", [optional], question_date=TODAY, jurisdiction="kenya").text == "Done."


def test_a_stale_handle_is_never_rendered():
    r = render("Your PAYE is <f1>.", [paye_handle()], question_date=date(2025, 6, 1), jurisdiction="kenya")
    assert isinstance(r, Refused) and r.code is RefusalCode.STALE_RULE


def test_sms_splits_when_allowed_and_refuses_when_not():
    long_caveat = "This is an estimate from the published rates and does not include any reliefs you may claim " \
                  "separately; check your payslip and the KRA iTax portal before filing your return."
    one = render("Your PAYE is <f1>.", [paye_handle()], question_date=TODAY, jurisdiction="kenya", channel="sms",
                 caveats=[long_caveat], max_sms_parts=1)
    assert isinstance(one, Refused) and one.code is RefusalCode.OUT_OF_SCOPE and one.details[:2] == ("channel_limit", "sms")
    two = render("Your PAYE is <f1>.", [paye_handle()], question_date=TODAY, jurisdiction="kenya", channel="sms",
                 caveats=[long_caveat], max_sms_parts=2)
    assert len(two.parts) == 2 and two.parts[0].endswith("(1/2)") and all(len(p) <= 153 for p in two.parts)


def test_ussd_is_one_screen_of_182():
    out = render("PAYE: <f1>", [paye_handle()], question_date=TODAY, jurisdiction="kenya", channel="ussd")
    assert out.parts == ("PAYE: KES 5,845.85",)
    r = render("PAYE: <f1>", [paye_handle()], question_date=TODAY, jurisdiction="kenya", channel="ussd",
               caveats=["x" * 170])
    assert r.code is RefusalCode.OUT_OF_SCOPE and r.details[1] == "ussd"


# ---- E7: replay -------------------------------------------------------------------------------------------------

def test_a_record_replays_exactly_and_tampering_is_detected(tmp_path):
    frame = QuestionFrame("Nitalipa PAYE kiasi gani kwa mshahara wa elfu hamsini?", TODAY, "kenya", "sw", "sms")
    h = paye_handle()
    tpl = "Kodi yako ya PAYE ni <f1>."
    out = render(tpl, [h], question_date=frame.question_date, jurisdiction=frame.jurisdiction, lang=frame.lang,
                 channel=frame.channel)
    rec = build_record(frame, [h], tpl, out)
    assert rec["rule_versions"] == ["PAYE@KE-2026-02-01"] and rec["handles"][0]["value"] == pytest.approx(5_845.85)
    assert record_is_intact(rec) and replays_exactly(rec)

    log = ReplayLog(tmp_path / "fhp" / "replay.jsonl")
    log.append(rec)
    [back] = log.read_all()
    assert back == rec and replays_exactly(back)

    tampered = {**rec, "handles": [{**rec["handles"][0], "value": 1.0}]}
    assert not record_is_intact(tampered) and not replays_exactly(tampered)


def test_a_refusal_is_recorded_and_replays_too():
    frame = QuestionFrame("PAYE for June 2025?", date(2025, 6, 1), "kenya")
    h = paye_handle()
    out = render("Your PAYE is <f1>.", [h], question_date=frame.question_date, jurisdiction="kenya")
    rec = build_record(frame, [h], "Your PAYE is <f1>.", out)
    assert rec["output"]["type"] == "refused" and rec["output"]["code"] == "stale_rule"
    assert replays_exactly(rec)


def test_handle_from_rule_version_rejects_an_unknown_version():
    with pytest.raises(ValueError, match="no kenya rule version"):
        handle_from_rule_version("f1", "X", 1.0, family="PAYE", version="KE-1999-01-01", jurisdiction="kenya",
                                 formula_id="x")


# ---- known values from the KRA tests, in Swahili (worked by hand) --------------------------------------------------

def _money(value):
    return FactHandle(id="f1", type="Money(KES)", label="x", rule="PAYE@KE-2026-02-01", jurisdiction="kenya",
                      valid_from=date(2026, 2, 1), valid_to=None, formula_id="x", value=value)


@pytest.mark.parametrize("value,words", [
    # PAYE on 100,000 (test_kra_known_values): 27 Dec 2024 / 26 Dec 2024 / NSSF Year 4
    (20_460.35, "shilingi elfu ishirini mia nne na sitini na senti thelathini na tano"),
    (21_510.35, "shilingi elfu ishirini na moja mia tano na kumi na senti thelathini na tano"),
    (19_308.35, "shilingi elfu kumi na tisa mia tatu na nane na senti thelathini na tano"),
    # ToT on 12,000,000 at 1.5% and 3%; on 25,000,000 at 1.5%; monthly 15,000
    (180_000, "shilingi laki moja na elfu themanini"),
    (360_000, "shilingi laki tatu na elfu sitini"),
    (375_000, "shilingi laki tatu na elfu sabini na tano"),
    (15_000, "shilingi elfu kumi na tano"),
    # NSSF Year 4 cap
    (6_480, "shilingi elfu sita mia nne na themanini"),
])
def test_swahili_on_known_tax_values(value, words):
    assert format_value(_money(value), "sw") == words


def test_scale_words_after_another_scale_take_na():
    assert swahili_number(1_012_000) == "milioni moja na elfu kumi na mbili"
    assert swahili_number(375_000) == "laki tatu na elfu sabini na tano"


def test_handle_made_under_tot_1_5_percent_used_for_an_earlier_date_is_stale_not_no_rule():
    tot = ke_tax_kra.turnover_tax_kenya(12_000_000, as_of=date(2024, 3, 19))
    h = handle_from_result("f1", "Turnover tax", tot, "annual_tax", family="ToT", formula_id="ke_tax_kra.turnover_tax_kenya")
    assert h.rule_version == "KE-2024-03-19" and h.value == 180_000
    # 1 Mar 2024 is under the 3% version: a different version is in force -> STALE_RULE
    r = check_validity(h, date(2024, 3, 1), "kenya")
    assert r.code is RefusalCode.STALE_RULE and r.details[-1] == "KE-2024-02-01"
    # 15 Jan 2024 is before the earliest version held (2024-02-01): nothing is in force -> NO_RULE, kept distinct
    assert check_validity(h, date(2024, 1, 15), "kenya").code is RefusalCode.NO_RULE


def test_unverified_figures_travel_from_the_pack_to_the_replay_record():
    h = paye_handle()
    assert any("NSSF" in u or "nssf" in u for u in h.unverified)
    frame = QuestionFrame("PAYE?", TODAY, "kenya")
    out = render("PAYE <f1>.", [h], question_date=TODAY, jurisdiction="kenya")
    rec = build_record(frame, [h], "PAYE <f1>.", out)
    assert rec["unverified"] == sorted(set(h.unverified))
    assert rec["handles"][0]["rule_version"] == "KE-2026-02-01" and rec["handles"][0]["formula_id"]


# ---- number words typed by the model (leakage type TRD) ------------------------------------------------------------

@pytest.mark.parametrize("template,words", [
    ("Your PAYE is about twenty thousand shillings, exactly <f1>.", ("thousand", "twenty")),
    ("Roughly twenty-five percent goes to tax: <f1>.", ("five", "percent", "twenty")),
    ("You pay half of it, <f1>.", ("half",)),
    ("Kodi ni elfu ishirini, yaani <f1>.", ("elfu", "ishirini")),
    ("Kodi yako ni karibu laki moja: <f1>.", ("laki", "moja")),
    ("Unalipa nusu ya <f1>.", ("nusu",)),
    ("Kiwango ni asilimia kumi na sita.", ("asilimia", "kumi", "sita")),
])
def test_number_words_typed_by_the_model_are_refused(template, words):
    r = render(template, [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert isinstance(r, Refused) and r.code is RefusalCode.EXECUTION_ERROR
    assert r.details[0] == "literal_number_words"
    assert set(words) <= set(r.details[1:])


@pytest.mark.parametrize("template", [
    "One of your deductions is <f1>.",                # "one of"
    "No one else pays this: <f1>.",                   # "no one"
    "Someone on behalf of the employer pays <f1>.",   # "one" inside "someone", "half" inside "behalf"
    "Mfanyakazi mmoja analipa <f1>.",                 # "moja" inside "mmoja"
    "Kodi hii inalipwa moja kwa moja kwa KRA: <f1>.", # "moja kwa moja" = directly
    "Lipa mara moja: <f1>.",                          # "mara moja" = at once
    "Kodi pamoja na michango ni <f1>.",               # "pamoja" = together
    "Kodi yako ya PAYE ni <f1>.",
])
def test_ordinary_words_are_not_number_words(template):
    out = render(template, [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert not isinstance(out, Refused), out


def test_digits_and_words_get_different_tags_so_they_can_be_counted_apart():
    digits = render("About 20,460 <f1>", [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    words = render("About twenty thousand <f1>", [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert digits.details == ("literal_digits",) and words.details[0] == "literal_number_words"


def test_caveats_are_system_text_and_may_contain_numbers():
    out = render("Your PAYE is <f1>.", [paye_handle()], question_date=TODAY, jurisdiction="kenya",
                 caveats=["Based on NSSF Year 4 limits."])
    assert out.text.endswith("Based on NSSF Year 4 limits.")


# ---- regression (fhp-render-3): the product name and personal names are not number words ----------------------------

@pytest.mark.parametrize("template", [
    "Senti AI inakadiria kodi yako ni <f1>.",
    "Your PAYE from Senti is <f1>.",
    "Mia, kodi yako ni <f1>.",            # Mia as a name
    "Asante Saba, kodi yako ni <f1>.",    # Saba as a name
    "Jibu hili ni la nukta hii: <f1>.",   # nukta = moment
])
def test_names_and_the_brand_pass(template):
    out = render(template, [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert not isinstance(out, Refused), out


@pytest.mark.parametrize("template,must_include", [
    ("Kodi ni elfu ishirini na senti tano, yaani <f1>.", {"elfu", "ishirini", "tano"}),
    ("Mia moja ya kodi ni <f1>.", {"mia", "moja"}),        # capitalised but followed by a number word
    ("Ni karibu mia, yaani <f1>.", {"mia"}),               # lowercase mia is a number
])
def test_amounts_in_words_are_still_refused(template, must_include):
    r = render(template, [paye_handle()], question_date=TODAY, jurisdiction="kenya")
    assert isinstance(r, Refused) and r.details[0] == "literal_number_words"
    assert must_include <= set(r.details[1:])


def test_renderer_version_is_3():
    from models.senti_ml.reasoning_engine.fhp_render import RENDERER_VERSION
    assert RENDERER_VERSION == "fhp-render-3"
