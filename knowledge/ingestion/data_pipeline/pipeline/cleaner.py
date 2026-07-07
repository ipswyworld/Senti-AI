"""
HTML → clean text. Remove noise. Normalize.
Runs inline as content downloads.
"""
import re
import unicodedata
from typing import Optional
import trafilatura
from bs4 import BeautifulSoup


# ── NOISE PATTERNS ────────────────────────────────────────────
NOISE_PATTERNS = [
    re.compile(r'<script[^>]*>.*?</script>', re.DOTALL | re.IGNORECASE),
    re.compile(r'<style[^>]*>.*?</style>',  re.DOTALL | re.IGNORECASE),
    re.compile(r'<nav[^>]*>.*?</nav>',      re.DOTALL | re.IGNORECASE),
    re.compile(r'<footer[^>]*>.*?</footer>',re.DOTALL | re.IGNORECASE),
    re.compile(r'<!--.*?-->',               re.DOTALL),
    re.compile(r'\s+',                      re.UNICODE),
    re.compile(r'\n{3,}'),
]

# Patterns to remove from clean text
TEXT_NOISE = [
    re.compile(r'Cookie.*?(?:policy|settings)', re.IGNORECASE),
    re.compile(r'Subscribe to.*?newsletter', re.IGNORECASE),
    re.compile(r'Share this article', re.IGNORECASE),
    re.compile(r'Follow us on', re.IGNORECASE),
    re.compile(r'Advertisement', re.IGNORECASE),
    re.compile(r'\[.*?\]'),   # [image] [table] type markers
    re.compile(r'https?://\S+'),   # Remove raw URLs
    re.compile(r'\*\*+'),    # Remove excessive asterisks
    re.compile(r'_{3,}'),    # Remove horizontal rules
]


def html_to_text(html: str, url: str = "") -> Optional[str]:
    """
    Extract clean text from HTML.
    Uses trafilatura first (best for news/articles),
    falls back to BeautifulSoup for structured documents.
    """
    if not html or len(html) < 100:
        return None

    # Try trafilatura first (handles news articles best)
    text = trafilatura.extract(
        html,
        include_comments=False,
        include_tables=True,
        no_fallback=False,
        favor_recall=True,
    )

    if not text or len(text) < 200:
        # Fallback: BeautifulSoup
        text = _bs4_extract(html)

    if not text:
        return None

    return clean_text(text)


def _bs4_extract(html: str) -> Optional[str]:
    """BeautifulSoup fallback for structured docs (PDFs, gov sites)."""
    try:
        soup = BeautifulSoup(html, "lxml")

        # Remove noise elements
        for tag in soup(["script", "style", "nav", "footer",
                          "header", "aside", "form", "button",
                          "iframe", "img", "svg"]):
            tag.decompose()

        # Try content selectors in priority order
        content_selectors = [
            "article", "main", ".content", "#content",
            ".article-body", ".post-content", ".entry-content",
            ".main-content", "section", "div.body",
        ]

        for sel in content_selectors:
            elem = soup.select_one(sel)
            if elem:
                text = elem.get_text(separator="\n", strip=True)
                if len(text) > 200:
                    return text

        # Last resort: full body
        body = soup.find("body")
        if body:
            return body.get_text(separator="\n", strip=True)
        return soup.get_text(separator="\n", strip=True)

    except Exception:
        return None


def clean_text(text: str) -> str:
    """Normalize and clean extracted text."""
    if not text:
        return ""

    # Unicode normalize
    text = unicodedata.normalize("NFKC", text)

    # Remove text noise patterns
    for pattern in TEXT_NOISE:
        text = pattern.sub(" ", text)

    # Fix whitespace
    lines = [line.strip() for line in text.split("\n")]
    lines = [l for l in lines if len(l) > 2]  # Remove very short lines
    text  = "\n".join(lines)

    # Normalize multiple spaces/newlines
    text = re.sub(r' {2,}',  ' ',  text)
    text = re.sub(r'\n{3,}', '\n\n', text)

    return text.strip()


def clean_pdf_text(raw: str) -> str:
    """Clean text extracted from PDFs."""
    # PDFs often have hyphenation and weird spacing
    text = re.sub(r'(\w)-\n(\w)',   r'\1\2',    raw)  # de-hyphenate
    text = re.sub(r'([a-z])\n([a-z])', r'\1 \2', text)  # join broken lines
    text = re.sub(r'\s{2,}',        ' ',         text)
    text = re.sub(r'\n{3,}',        '\n\n',      text)
    return text.strip()


def extract_tables_as_text(html: str) -> list[str]:
    """Extract HTML tables as structured text."""
    soup    = BeautifulSoup(html, "lxml")
    tables  = []

    for table in soup.find_all("table"):
        rows = []
        for tr in table.find_all("tr"):
            cells = [td.get_text(strip=True) for td in tr.find_all(["td", "th"])]
            if any(cells):
                rows.append(" | ".join(cells))
        if rows:
            tables.append("\n".join(rows))

    return tables
