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
    # [image] / [table] style markers only. This used to be r'\[.*?\]', which also deleted every bracketed span in
    # legal and regulatory text: case citations ("[2019] eKLR"), section references ("[s. 12(3)]"), editorial
    # insertions. A-39 / #163.
    re.compile(r'\[(?:image|img|photo|picture|figure|fig|table|chart|video|audio|ad|advert\w*|caption|embed)[^\]]{0,40}\]',
               re.IGNORECASE),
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


# Elements that start a new line of text. Everything else (a, strong, em, span, abbr, sup, ...) is inline and must
# NOT break a sentence.
_BLOCK_TAGS = ["p", "div", "section", "article", "main", "li", "ul", "ol", "dl", "dt", "dd", "tr", "table",
               "thead", "tbody", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "pre", "figure", "figcaption",
               "address", "hr"]


def _text_of(elem) -> str:
    """Text of an element with line breaks only between block elements.

    A-39 / #163, the fragmentation bug: this used to call get_text(separator="\\n"), which put a newline at EVERY
    tag boundary, so a sentence with a link or a bold word came out as three lines; clean_text() then dropped the
    short ones ("of", "a", "Act"), deleting words from the middle of sentences in the training corpus.
    """
    for br in elem.find_all("br"):
        br.replace_with("\n")
    for block in elem.find_all(_BLOCK_TAGS):
        block.insert_before("\n")
        block.insert_after("\n")
    text = elem.get_text(separator="")  # the page's own whitespace; block breaks were inserted above
    lines = (re.sub(r"[ \t\u00a0]+", " ", line).strip() for line in text.split("\n"))
    return "\n".join(line for line in lines if line)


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
                text = _text_of(elem)
                if len(text) > 200:
                    return text

        # Last resort: full body
        body = soup.find("body")
        if body:
            return _text_of(body)
        return _text_of(soup)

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
    """Clean text extracted from PDFs: re-join lines a PDF broke mid-sentence, keep paragraph breaks.

    A-39 / #163: this used to collapse \\s{2,} (which includes newlines) to one space, so every paragraph break
    in a PDF became a space; it only re-joined a break between two lower-case letters; and no scraper called it at
    all (PDF text went into the corpus raw). to_clean_text() now routes PDFs here.
    """
    if not raw:
        return ""
    text = unicodedata.normalize("NFKC", raw).replace("\r\n", "\n").replace("\r", "\n")
    text = re.sub(r'(\w)-\n(\w)', r'\1\2', text)                      # de-hyphenate a word split over lines
    text = re.sub(r'[ \t\u00a0]{2,}', ' ', text)                         # collapse spaces, NOT newlines
    text = re.sub(r'[ \t]*\n[ \t]*', '\n', text)
    # A single newline inside a sentence is a line wrap: join it unless the line ends a sentence or the next line
    # starts a list item / heading number. A blank line (paragraph break) is kept.
    text = re.sub(r'(?<![.:;!?\n])\n(?!\n|\s*(?:[-\u2022*]|\(?[0-9ivxIVX]+[.)]|[A-Z]{2,}\b))', ' ', text)
    text = re.sub(r'\n{3,}', '\n\n', text)
    return clean_text(text)


def to_clean_text(content: str, doc_type: str, url: str = "") -> Optional[str]:
    """The one entry point scrapers use: HTML through html_to_text, PDF through clean_pdf_text."""
    if not content:
        return None
    if doc_type == "html":
        return html_to_text(content, url)
    cleaned = clean_pdf_text(content)
    return cleaned or None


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
