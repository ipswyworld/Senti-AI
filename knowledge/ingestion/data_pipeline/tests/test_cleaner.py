"""A-39 / #163: regression tests for the extraction bugs that fragmented the training corpus."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # data_pipeline/, as the scrapers import it

from pipeline.cleaner import _bs4_extract, clean_pdf_text, clean_text, to_clean_text  # noqa: E402

LONG = " ".join(["The Finance Act requires every registered person to file returns on time."] * 4)


def test_inline_tags_no_longer_break_sentences():
    html = (f"<html><body><main><p>{LONG}</p><p>Under the <a href='/act'>Income Tax Act</a>, a resident "
            "<strong>individual</strong> pays tax <em>of</em> 10% on the first band.</p></main></body></html>")
    text = _bs4_extract(html)
    assert "Under the Income Tax Act, a resident individual pays tax of 10% on the first band." in text
    # the short word "of" used to be split onto its own line and then dropped by clean_text
    assert "\nof\n" not in text


def test_block_elements_still_start_new_lines():
    html = f"<html><body><main><h2>Rates</h2><ul><li>First band 10%</li><li>Second band 25%</li></ul><p>{LONG}</p></main></body></html>"
    lines = _bs4_extract(html).split("\n")
    assert "Rates" in lines and "First band 10%" in lines and "Second band 25%" in lines


def test_legal_citations_survive_cleaning():
    text = clean_text("See Republic v Kenya Revenue Authority [2019] eKLR at section [s. 12(3)].\n[image: logo]")
    assert "[2019] eKLR" in text and "[s. 12(3)]" in text
    assert "[image" not in text


def test_pdf_line_wraps_are_joined_and_paragraphs_kept():
    raw = ("Every employer shall deduct tax from the\nemoluments of an employee and remit it by the\n"
           "ninth day of the following month.\n\nPenalties apply for late remittance.")
    text = clean_pdf_text(raw)
    assert "deduct tax from the emoluments of an employee and remit it by the ninth day" in text
    assert "\n\nPenalties apply" in text, "the paragraph break must survive"


def test_pdf_hyphenation_and_list_items():
    raw = "The commis-\nsioner may waive penalties where:\n(a) the delay was reasonable;\n(b) tax was paid."
    text = clean_pdf_text(raw)
    assert "commissioner may waive" in text
    assert "\n(a) the delay was reasonable;" in text and "\n(b) tax was paid." in text


def test_scrapers_route_pdfs_through_cleaning():
    raw = "Section 5 applies to every\ntaxable supply made in Kenya."
    assert to_clean_text(raw, "pdf") == "Section 5 applies to every taxable supply made in Kenya."
    assert to_clean_text("", "pdf") is None
