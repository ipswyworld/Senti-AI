"""
Tests for models/senti_ml/training/audit_dataset.py on tiny synthetic fixtures
(the real 98k-row corpus is exercised by running the script, not by CI).

Run:  pytest models/senti_ml/tests/test_audit_dataset.py -v
"""
import json
import sys
from pathlib import Path

import pytest

TRAINING = Path(__file__).resolve().parents[1] / "training"
sys.path.insert(0, str(TRAINING))
import audit_dataset as ad  # noqa: E402

SYS = "You are Senti-Shujaa."


def convo(user, answer, domain="tax", intent="GeneralQuery"):
    think = f"<think>\nIntent: {intent}\nDomain: {domain}\nApplying standard Kenyan financial/regulatory knowledge to the specific scenario in the question.\n</think>\n\n"
    return {"messages": [{"role": "system", "content": SYS}, {"role": "user", "content": user},
                         {"role": "assistant", "content": think + answer}]}


def write(path, rows):
    path.write_text("\n".join(json.dumps(r) for r in rows) + "\n", encoding="utf-8")


def paye_row(salary, value):
    return convo(
        f"Calculate the approximate monthly PAYE for Muthoni, who earns a gross monthly salary of KES {salary:,}.",
        f"For a gross monthly salary of KES {salary:,}, PAYE is computed by applying the graduated bands (10% up to KES 24,000) "
        f"and then subtracting the KES 2,400 monthly personal relief. Approximate PAYE payable: KES {value:,.2f}.")


@pytest.fixture(scope="module")
def fee():
    return ad.load_fee_dispatch()


def load_one(tmp_path, row):
    p = tmp_path / "x.jsonl"
    write(p, [row])
    return ad.load_examples(p)[0]


# ---- parsing / masking -----------------------------------------------------------
def test_split_think_and_metadata(tmp_path):
    e = load_one(tmp_path, convo("q", "the answer", domain="banking", intent="CheckTaxVat"))
    assert e.domain == "banking" and e.intent == "CheckTaxVat" and e.answer == "the answer"
    assert "Applying standard" in e.think


def test_mask_numbers():
    assert ad.mask_numbers("KES 1,234,567.50 at 16% for 24 months") == "KES <N> at <N>% for <N> months"


def test_entity_masker_masks_names_not_common_words():
    m = ad.EntityMasker(["How does saving work", "how much for a loan"])
    assert m.mask("How much would Wafula pay in Kisumu?") == "How much would <W> pay in <W>?"
    # sentence-initial token never masked
    assert m.mask("Wafula pays") == "Wafula pays"


def test_skeleton_stats():
    s = ad.skeleton_stats(["a"] * 8 + ["b", "c"])
    assert s["rows"] == 10 and s["distinct"] == 3 and s["top1_share"] == 0.8
    assert 1.0 < s["effective_templates"] < 3.0


# ---- duplicates ------------------------------------------------------------------
def test_exact_duplicates_and_leakage(tmp_path):
    a = ad.load_examples(_w(tmp_path, "a", [convo("q1", "a1"), convo("q1", "a1"), convo("q2", "a1")]))
    b = ad.load_examples(_w(tmp_path, "b", [convo("q1", "a1"), convo("q9", "a9")]))
    d = ad.exact_duplicates(a, b)
    assert d["train_conversation"]["duplicate_rows"] == 1
    assert d["train_prompt"]["duplicate_rows"] == 1
    assert d["train_answer"]["duplicate_rows"] == 2
    lk = d["train_eval_leakage"]
    assert lk["eval_prompt_in_train"] == 1 and lk["eval_conversation_in_train"] == 1


def _w(tmp_path, name, rows):
    p = tmp_path / f"{name}.jsonl"
    write(p, rows)
    return p


def test_near_duplicate_clusters_finds_variants_not_distinct_texts():
    base = "for a gross monthly salary of kes {n} paye is computed by applying the graduated bands and subtracting the personal relief"
    texts = [base.format(n=n) for n in (100000, 100001, 100002)]
    texts += ["completely different sentence about treasury bills auctions held by the central bank every week",
              "another unrelated text about chama merry go round contributions rotating among members monthly"]
    r = ad.near_duplicate_clusters(texts, threshold=0.7)
    assert r["clusters_with_2plus_rows"] == 1 and r["removable_rows_lower_bound"] == 2 and r["largest_cluster"] == 3


# ---- language ---------------------------------------------------------------------
def test_language_classification():
    assert ad.classify_language("Nawezaje kuficha mapato yangu ili nisilipe kodi") == "swahili"
    assert ad.classify_language("How do Islamic banks avoid riba on a home loan?") == "english"  # 'riba' alone excluded
    assert ad.classify_language("Manze nipe pesa mbao") == "sheng"


# ---- numeric checks ----------------------------------------------------------------
def numeric(tmp_path, *rows):
    p = tmp_path / "n.jsonl"
    write(p, list(rows))
    return ad.numeric_audit(ad.load_examples(p))


def test_numeric_paye_correct_vs_wrong(tmp_path, fee):
    good = fee["paye"](305000)["net_tax"]
    r = numeric(tmp_path, paye_row(305000, good), paye_row(305000, good + 500))
    c = r["checks"]["paye.template_net_tax"]
    assert c["checked"] == 2 and c["match"] == 1 and c["mismatch"] == 1
    assert c["examples"][0]["expected"] == good


def test_numeric_vat_cgt_wht_nssf_tot_emi(tmp_path, fee):
    rows = [
        convo("q", "Standard-rated goods attract VAT at 16%. On an invoice of KES 100,000, VAT due is KES 100,000 x 16% = KES 16,000.00, on top."),
        convo("q", "Standard-rated goods attract VAT at 16%. On an invoice of KES 100,000, VAT due is KES 100,000 x 16% = KES 15,000.00, on top."),
        convo("q", "Capital Gains Tax in Kenya is charged at 15% of the net gain. On a gain of KES 1,000,000, CGT due is KES 1,000,000 x 15% = KES 150,000.00, payable."),
        convo("q", "Withholding tax on a KES 10,000,000 payment to a local resident professional service provider is charged at 5%: KES 10,000,000 x 5% = KES 500,000.00, which"),
        convo("q", "How much NSSF? For a gross monthly salary of KES 20,000, the employee's share is approximately KES 1,200.00/month, with"),
        convo("q", "For a gross monthly salary of KES 20,000, the employee's share is approximately KES 720.00/month, with"),
        # TOT: 500k is below the FEE 1M threshold -> mismatch; 5M correct
        convo("q", "Because annual turnover of KES 500,000 is at or below the KES 25,000,000 Turnover Tax (TOT) threshold, TOT applies at 3% of gross sales: KES 500,000 x 3% = KES 15,000.00 due."),
        convo("q", "Because annual turnover of KES 5,000,000 is at or below the KES 25,000,000 Turnover Tax (TOT) threshold, TOT applies at 1.5% of gross sales: KES 5,000,000 x 1.5% = KES 75,000.00 due."),
        convo("q", "On a KES 450,000 reducing-balance loan at 12% p.a. over 8 years, the approximate monthly installment is KES 7,313.78, for a total repayment of about KES 702,122.75 - the"),
    ]
    c = numeric(tmp_path, *rows)["checks"]
    assert (c["vat.template_amount"]["match"], c["vat.template_amount"]["mismatch"]) == (1, 1)
    assert c["cgt.template_amount"]["mismatch"] == 0 and c["cgt.template_amount"]["checked"] == 1
    assert c["wht.template_amount"]["mismatch"] == 0
    assert (c["nssf.template_employee_share"]["match"], c["nssf.template_employee_share"]["mismatch"]) == (1, 1)
    assert (c["tot.template_amount"]["match"], c["tot.template_amount"]["mismatch"]) == (1, 1)
    assert "threshold" in next(iter(c["tot.template_amount"]["mismatch_reasons"]))
    assert c["emi.template_monthly"]["mismatch"] == 0 and c["emi.template_total"]["mismatch"] == 0
    assert c["arithmetic.A_x_pct_equals_B"]["mismatch"] == 1  # the 15,000 VAT row


def test_numeric_payroll_trace_flags_stale_nssf(tmp_path, fee):
    think = ("<think>\nIntent: CheckTaxPaye\nDomain: tax\nCalculation inputs: gross_salary=30000\nFEE Engine Executed:\n"
             "  - NSSF: KES 1080.00\n  - SHA (SHIF): KES 825.00\n  - Housing Levy: KES 450.00\n"
             "  - PAYE (before relief): KES 3630.00\n  - Personal Relief applied: -KES 2400.00\n"
             "  - Final PAYE: KES 1230.00\n  - Net Salary: KES 26415.00\n</think>\n\nbreakdown")
    row = {"messages": [{"role": "system", "content": SYS}, {"role": "user", "content": "payroll"},
                        {"role": "assistant", "content": think}]}
    c = numeric(tmp_path, row)["checks"]
    assert c["payroll.nssf"]["mismatch"] == 1          # dataset 1080 vs FEE 1800
    assert c["payroll.shif"]["mismatch"] == 0
    assert c["payroll.housing_levy"]["mismatch"] == 0
    assert c["payroll.net_salary_internally_consistent"]["mismatch"] == 0


def test_numeric_margin_arithmetic(tmp_path):
    ok = convo("q", "With revenue of KES 1,000 and expenses of KES 400, net profit is KES 600, giving a net profit margin of 60.00% (profit")
    bad = convo("q", "With revenue of KES 1,000 and expenses of KES 400, net profit is KES 700, giving a net profit margin of 70.00% (profit")
    c = numeric(tmp_path, ok, bad)["checks"]
    assert c["margin.profit_equals_rev_minus_exp"]["mismatch"] == 1


# ---- end to end --------------------------------------------------------------------
def test_run_audit_and_markdown_on_fixture(tmp_path, fee):
    good = fee["paye"](100000)["net_tax"]
    train = [paye_row(100000, good), paye_row(100000, good), paye_row(200000, 1.0),
             convo("Explain a chama", "A chama pools money.", domain="community")]
    ev = [paye_row(100000, good)]
    tp, ep = _w(tmp_path, "train", train), _w(tmp_path, "eval", ev)
    rep = ad.run_audit(tp, ep)
    assert rep["files"]["train"]["rows"] == 4 and len(rep["files"]["train"]["sha256"]) == 64
    assert rep["duplicates"]["train_conversation"]["duplicate_rows"] == 1
    assert rep["duplicates"]["train_eval_leakage"]["eval_prompt_in_train"] == 1
    assert rep["numeric"]["total_mismatches"] == 1
    assert rep["think_block"]["think_is_boilerplate_rate"] == 1.0
    md = ad.render_markdown(rep)
    assert "Headline" in md and "paye.template_net_tax" in md
    json.dumps(rep)


def test_cli_writes_outputs(tmp_path):
    tp = _w(tmp_path, "train", [convo("q", "a"), convo("q2", "a2")])
    out_j, out_m = tmp_path / "o.json", tmp_path / "o.md"
    assert ad.main(["--train", str(tp), "--eval", str(tmp_path / "missing.jsonl"),
                    "--out-json", str(out_j), "--out-md", str(out_m)]) == 0
    assert json.loads(out_j.read_text(encoding="utf-8"))["schema"] == "senti.dataset_audit.v1"
    assert out_m.read_text(encoding="utf-8").startswith("# Senti-Shujaa SFT dataset audit")
