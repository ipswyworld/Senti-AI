"""Pure unit tests (no database) for the strict CSV parsing helpers."""
from datetime import date
from decimal import Decimal

import pytest

from connectors.accounting.csv_parse import (
    FileFormatError, decode_bytes, parse_amount, parse_date, read_table,
)
from connectors.accounting.specs import SPECS, dialect_specs


@pytest.mark.parametrize("raw,expected", [
    ("1234.5", "1234.5"),
    ("1,234.50", "1234.50"),
    ("KES 1,234,567.89", "1234567.89"),
    ("Ksh1,000", "1000"),
    ("KSh. 2,500.00", "2500.00"),
    ("1,000 KES", "1000"),
    ("-1,234.50", "-1234.50"),
    ("(1,234.50)", "-1234.50"),
    ("  0.00 ", "0.00"),
    (" 750.25", "750.25"),
])
def test_parse_amount_ok(raw, expected):
    assert parse_amount(raw) == Decimal(expected)


@pytest.mark.parametrize("raw", [
    "", "   ", None, "abc", "12abc", "1.234,50", "12,34.50", "1,23", "1,2345.00", "--5",
    "(-5.00)", "(5.00", "KES KES 5", "KES 5 USD", "5.0.0", "1 234.50",
])
def test_parse_amount_rejects(raw):
    with pytest.raises(ValueError):
        parse_amount(raw)


@pytest.mark.parametrize("raw,expected", [
    ("2026-06-05", date(2026, 6, 5)),
    ("2026-6-5", date(2026, 6, 5)),
    ("05/06/2026", date(2026, 6, 5)),      # day-first: 5 June, not 6 May
    ("5/6/2026", date(2026, 6, 5)),
    ("31/12/2025", date(2025, 12, 31)),
    ("05-06-2026", date(2026, 6, 5)),
    ("05.06.2026", date(2026, 6, 5)),
    ("5 Jun 2026", date(2026, 6, 5)),
    ("2026-06-05T10:30:00Z", date(2026, 6, 5)),
])
def test_parse_date_ok(raw, expected):
    assert parse_date(raw) == expected


@pytest.mark.parametrize("raw", [
    "", None, "31/02/2026", "03/25/2026", "2026-13-01", "05/06/26", "yesterday", "5 Foo 2026", "2026/06/05",
])
def test_parse_date_rejects(raw):
    with pytest.raises(ValueError):
        parse_date(raw)


def test_decode_bom_and_cp1252_fallback():
    text, warn = decode_bytes(b"\xef\xbb\xbfName\r\nKamau\r\n")
    assert text.startswith("Name") and not warn
    text, warn = decode_bytes("Café Ltd".encode("cp1252"))
    assert text == "Café Ltd" and warn and "cp1252" in warn[0]


def test_read_table_title_rows_bom_quotes_and_total_footer():
    csv_text = (
        '"Fixture Co"\r\n"Invoice List"\r\n\r\n'
        "Date,Transaction Type,Num,Customer,Due Date,Amount,Open Balance\r\n"
        '05/06/2026,Invoice,INV-1,"Doe, Jane & Sons",05/07/2026,"KES 1,000.00",0\r\n'
        "TOTAL,,,,,1000,0\r\n\r\n"
    )
    t = read_table(csv_text, dialect_specs("invoices"), SPECS["invoices"]["required"])
    assert t.dialect == "quickbooks"
    assert t.header_line == 4
    assert len(t.rows) == 1 and t.skipped_summary_rows == 1
    assert t.rows[0].cells["customer"] == "Doe, Jane & Sons"       # quoted comma preserved
    assert t.rows[0].cells["total"] == "KES 1,000.00"


def test_read_table_autodetects_sage_and_missing_columns_error():
    sage = "Invoice Number,Customer Ref,Date,Gross Amount\nSI-1,C1,2026-01-01,100\n"
    assert read_table(sage, dialect_specs("invoices"), SPECS["invoices"]["required"]).dialect == "sage"
    with pytest.raises(FileFormatError, match="required column"):
        read_table("Date,Foo\n2026-01-01,1\n", dialect_specs("invoices"), SPECS["invoices"]["required"])
    with pytest.raises(FileFormatError, match="empty"):
        read_table("\n\n", dialect_specs("invoices"), SPECS["invoices"]["required"])
    with pytest.raises(FileFormatError, match="unknown dialect"):
        read_table(sage, dialect_specs("invoices"), SPECS["invoices"]["required"], dialect="xero")


def test_forced_dialect_is_respected():
    sage = "Invoice Number,Customer Ref,Date,Gross Amount\nSI-1,C1,2026-01-01,100\n"
    with pytest.raises(FileFormatError):
        read_table(sage, dialect_specs("invoices"), SPECS["invoices"]["required"], dialect="quickbooks")
