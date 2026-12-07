"""
A-45 business features: sales invoice arithmetic, receipt text and phone handling, KRA VAT register export.

Expected figures are worked by hand in the comments (Kenyan VAT standard rate 16%). The engines' database paths
are covered by tests/e2e against a live stack; here only the pure parts, plus ReceiptEngine with fakes.

Run:  pytest models/senti_ml/tests/test_business_invoicing.py -v
"""
import asyncio
import importlib.util
import uuid
from datetime import date
from decimal import Decimal
from pathlib import Path

import pytest

BUSINESS = Path(__file__).resolve().parents[1] / "business"


def _load(name):
    spec = importlib.util.spec_from_file_location(f"a45_{name}", BUSINESS / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


inv = _load("invoice_engine")
rcp = _load("receipt_engine")
kra = _load("kra_export")


# ---- invoice arithmetic ---------------------------------------------------------------------------------------------

def test_standard_line_adds_16_percent_vat_on_the_discounted_net():
    # 3 x 1,000 = 3,000; less 500 discount = 2,500 net; VAT 400; total 2,900
    line = inv.compute_line({"description": "Cement 50kg", "quantity": 3, "unit_price": "1000", "discount": "500"})
    assert (line["net_amount"], line["vat_amount"], line["line_total"]) == (
        Decimal("2500.00"), Decimal("400.00"), Decimal("2900.00"))


def test_zero_rated_and_exempt_lines_carry_no_vat():
    for code in ("zero_rated", "exempt"):
        line = inv.compute_line({"description": "Maize flour", "quantity": 2, "unit_price": 150, "vat_code": code})
        assert line["vat_amount"] == Decimal("0.00") and line["line_total"] == Decimal("300.00")


def test_vat_rounds_half_up_to_the_cent():
    # 1 x 33.33 -> VAT 5.3328 -> 5.33
    assert inv.compute_line({"description": "x", "unit_price": "33.33"})["vat_amount"] == Decimal("5.33")
    # 2.5 x 10.10 = 25.25 -> VAT 4.04
    assert inv.compute_line({"description": "x", "quantity": "2.5", "unit_price": "10.10"})["vat_amount"] == Decimal("4.04")


def test_invoice_totals_sum_the_lines():
    # standard 2,500 + 400 VAT ; zero-rated 300 ; total net 2,800, VAT 400, total 3,200
    t = inv.compute_totals([
        {"description": "Cement", "quantity": 3, "unit_price": 1000, "discount": 500},
        {"description": "Flour", "quantity": 2, "unit_price": 150, "vat_code": "zero_rated"},
    ])
    assert (t["subtotal"], t["vat_amount"], t["total_amount"]) == (
        Decimal("2800.00"), Decimal("400.00"), Decimal("3200.00"))


@pytest.mark.parametrize("bad", [
    [],
    [{"description": "", "unit_price": 1}],
    [{"description": "x", "quantity": 0, "unit_price": 1}],
    [{"description": "x", "unit_price": -1}],
    [{"description": "x", "unit_price": 10, "discount": 11}],
    [{"description": "x", "unit_price": 10, "vat_code": "reduced"}],
    [{"description": "x", "unit_price": "ten"}],
])
def test_bad_lines_are_refused(bad):
    with pytest.raises(inv.InvoiceError):
        inv.compute_totals(bad)


def test_numbers_status_and_aging():
    assert inv.format_invoice_number(2026, 42) == "INV-2026-000042"
    assert inv.status_after_payment(Decimal("100"), Decimal("40")) == "partially_paid"
    assert inv.status_after_payment(Decimal("100"), Decimal("100")) == "paid"
    today = date(2026, 12, 6)
    assert inv.aging_bucket(date(2026, 12, 6), today) == "current"
    assert inv.aging_bucket(None, today) == "current"
    assert inv.aging_bucket(date(2026, 11, 6), today) == "1_30"      # 30 days
    assert inv.aging_bucket(date(2026, 11, 5), today) == "31_60"     # 31 days
    assert inv.aging_bucket(date(2026, 9, 7), today) == "61_90"      # 90 days
    assert inv.aging_bucket(date(2026, 9, 6), today) == "over_90"    # 91 days


# ---- receipts --------------------------------------------------------------------------------------------------------

@pytest.mark.parametrize("raw", ["0712345678", "+254712345678", "254712345678", "712345678", "0712 345 678",
                                 "(0712)-345-678"])
def test_kenyan_mobile_numbers_normalise(raw):
    assert rcp.normalise_ke_phone(raw) == "254712345678"


def test_safaricom_01_prefix_is_accepted_and_landlines_are_not():
    assert rcp.normalise_ke_phone("0110123456") == "254110123456"
    for bad in ("020123456", "0812345678", "12345", "", "07123456789", "abc"):
        with pytest.raises(rcp.ReceiptError):
            rcp.normalise_ke_phone(bad)


SALE = {"receipt_number": "RCP-000981", "total": Decimal("2900.00"), "tax_amount": Decimal("400.00"),
        "payment_method": "mpesa", "mpesa_receipt": "SLK4H7Q2XZ", "created_at": "2026-12-06T10:15:00",
        "items": [{"name": "Cement 50kg", "qty": 3, "unit_price": 833.33}]}


def test_sms_receipt_fits_the_dispatcher_limit_even_with_a_long_business_name():
    text = rcp.render_receipt("pos_sale", SALE, "Mama Njeri Hardware and General Supplies Limited Nakuru", "sms")
    assert len(text) <= rcp.SMS_LIMIT
    assert "KES 2,900.00" in text and "M-Pesa" in text and "RCP-000981" in text


def test_whatsapp_receipt_lists_items_and_totals():
    text = rcp.render_receipt("pos_sale", SALE, "Mama Njeri Hardware", "whatsapp")
    assert "Cement 50kg x3" in text and "*Total: KES 2,900.00*" in text and "SLK4H7Q2XZ" in text


def test_payment_receipt_says_whether_anything_is_left_to_pay():
    pay = {"amount": Decimal("1000"), "method": "mpesa", "reference": "SLK1", "paid_on": date(2026, 12, 6),
           "invoice_number": "INV-2026-000042", "balance_due": Decimal("2200")}
    assert "Balance KES 2,200.00" in rcp.render_receipt("invoice_payment", pay, "Shop", "sms")
    assert "Paid in full" in rcp.render_receipt("invoice_payment", {**pay, "balance_due": 0}, "Shop", "whatsapp")


class FakeDB:
    def __init__(self):
        self.inserted = None

    async def fetchrow(self, sql, *args):
        if "FROM pos_transactions" in sql:
            return dict(SALE)
        if "INSERT INTO receipt_deliveries" in sql:
            self.inserted = args
            return {"delivery_id": uuid.uuid4(), "status": args[6], "created_at": "now"}
        return None

    async def fetchval(self, sql, *args):
        return "Mama Njeri Hardware"


class FakePublisher:
    def __init__(self, fail=False):
        self.fail, self.events = fail, []

    def publish(self, topic, event):
        if self.fail:
            raise RuntimeError("broker unreachable")
        self.events.append((topic, event))


def test_receipt_is_published_to_the_notification_topic_and_logged():
    db, pub = FakeDB(), FakePublisher()
    engine = rcp.ReceiptEngine(db, invoices=None, publisher=pub)
    out = asyncio.run(engine.send_receipt("t1", {"source_type": "pos_sale", "source_id": str(uuid.uuid4()),
                                                "channel": "sms", "phone": "0712345678"}))
    assert out["status"] == "queued" and out["phone"] == "254712345678"
    topic, event = pub.events[0]
    assert topic == "senti.notifications" and event["channel"] == "SMS"
    assert event["metadata"]["phone"] == "254712345678"


def test_a_broker_failure_is_recorded_not_raised():
    db = FakeDB()
    engine = rcp.ReceiptEngine(db, invoices=None, publisher=FakePublisher(fail=True))
    out = asyncio.run(engine.send_receipt("t1", {"source_type": "pos_sale", "source_id": str(uuid.uuid4()),
                                                "channel": "whatsapp", "phone": "0712345678"}))
    assert out["status"] == "failed" and "broker unreachable" in out["error"]
    assert db.inserted[6] == "failed"


# ---- KRA VAT export --------------------------------------------------------------------------------------------------

def test_period_parsing_is_a_half_open_month():
    assert kra.parse_period("2026-11") == (date(2026, 11, 1), date(2026, 12, 1))
    assert kra.parse_period("2026-12") == (date(2026, 12, 1), date(2027, 1, 1))
    for bad in ("2026", "2026-13", "nov", None):
        with pytest.raises(kra.ExportError):
            kra.parse_period(bad)


INVOICES = [
    {"customer_pin": "p051234567x", "customer_name": "Acme Ltd", "etr_serial": "KRAMW0123", "invoice_date": date(2026, 11, 3),
     "invoice_number": "INV-2026-000001", "standard_net": Decimal("2500"), "standard_vat": Decimal("400"),
     "descriptions": ["Cement", "Flour"]},
    {"customer_pin": None, "customer_name": "Walk-in", "etr_serial": None, "invoice_date": date(2026, 11, 4),
     "invoice_number": "INV-2026-000002", "standard_net": Decimal("1000"), "standard_vat": Decimal("160"),
     "descriptions": ["Nails"]},
    # entirely zero-rated: not in the VAT-at-16% registers at all
    {"customer_pin": "P000000001A", "customer_name": "Farm Co", "invoice_date": date(2026, 11, 5),
     "invoice_number": "INV-2026-000003", "standard_net": Decimal("0"), "standard_vat": Decimal("0"),
     "descriptions": ["Seed"]},
]


def test_sales_register_splits_buyers_with_and_without_a_pin():
    reg = kra.sales_rows(INVOICES, registered=True)
    unreg = kra.sales_rows(INVOICES, registered=False)
    assert reg == [["P051234567X", "Acme Ltd", "KRAMW0123", "03/11/2026", "INV-2026-000001", "Cement; Flour",
                    "2500.00", "400.00", "", ""]]
    assert [r[4] for r in unreg] == ["INV-2026-000002"] and unreg[0][0] == ""


def test_pos_days_and_purchases_and_the_summary():
    pos = kra.pos_rows([{"day": date(2026, 11, 7), "net": Decimal("5000"), "vat": Decimal("800")}])
    assert pos[0][3:8] == ["07/11/2026", "POS-20261107", "Point of sale takings", "5000.00", "800.00"]
    purchases = kra.purchase_rows([
        {"kra_pin": "p099", "supplier_name": "Bamburi", "invoice_date": date(2026, 11, 2), "invoice_number": "B-1",
         "description": "Cement stock", "subtotal": Decimal("10000"), "vat_amount": Decimal("1600")},
        {"kra_pin": "p100", "supplier_name": "Exempt supplier", "invoice_date": date(2026, 11, 2),
         "invoice_number": "E-1", "subtotal": Decimal("500"), "vat_amount": Decimal("0")},
    ])
    assert len(purchases) == 1 and purchases[0][1] == "P099" and purchases[0][9] == "1600.00"
    # output VAT 400 + 160 + 800 = 1,360 ; input VAT 1,600 -> nothing payable, 240 carried forward
    s = kra.summarise(kra.sales_rows(INVOICES, True), kra.sales_rows(INVOICES, False) + pos, purchases)
    assert (s["output_vat"], s["input_vat"], s["vat_payable"], s["credit_carried_forward"]) == (
        "1360.00", "1600.00", "0.00", "240.00")


def test_csv_has_the_header_row_and_crlf_lines():
    text = kra.to_csv(kra.SALES_HEADERS, kra.sales_rows(INVOICES, True))
    lines = text.split("\r\n")
    assert lines[0].startswith("PIN of Purchaser,Name of Purchaser") and lines[1].startswith("P051234567X,Acme Ltd")
