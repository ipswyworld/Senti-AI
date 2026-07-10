# knowledge/ingestion/websites.py
#
# Real HTML-to-text extraction via BeautifulSoup (already a dependency -
# models/senti_ml/markets/sources/news_source.py's ecosystem already
# implies bs4 availability, confirmed installed in this environment).
# Strips script/style/nav/footer noise rather than dumping raw
# boilerplate-laden HTML text, and extracts a title separately from body
# text so a caller isn't left re-parsing structure out of a flat blob.

import logging
from bs4 import BeautifulSoup
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.websites")

# Tags whose content is never real page content - navigation chrome,
# scripts, styles, and ads, not something a knowledge substrate should
# retrieve as if it were the article/page's actual information.
_NOISE_TAGS = ["script", "style", "nav", "footer", "header", "aside", "noscript", "iframe", "form"]


class WebsiteIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "websites"

    async def ingest(self, raw: bytes | str, source_url: str = None, **kwargs) -> list[IngestedDocument]:
        html = raw.decode("utf-8", errors="replace") if isinstance(raw, bytes) else raw
        try:
            soup = BeautifulSoup(html, "html.parser")
        except Exception as e:
            raise IngestionError(f"HTML parse failed: {e}") from e

        for tag_name in _NOISE_TAGS:
            for tag in soup.find_all(tag_name):
                tag.decompose()

        title_tag = soup.find("title")
        title = title_tag.get_text(strip=True) if title_tag else ""

        # Prefer <main>/<article> content when present - real semantic
        # HTML signals the actual content region far more reliably than
        # extracting text from <body> wholesale, which still picks up
        # sidebar/related-links noise even after stripping the tags above.
        main_content = soup.find("main") or soup.find("article") or soup.body or soup
        body_text = main_content.get_text(separator="\n", strip=True) if main_content else ""

        # Collapse runs of blank lines left over from stripped tags,
        # without collapsing genuine paragraph breaks entirely.
        lines = [line for line in body_text.split("\n") if line.strip()]
        clean_text = "\n".join(lines)

        full_text = f"{title}\n\n{clean_text}" if title else clean_text

        doc = IngestedDocument(
            text=full_text, source="websites", source_url=source_url,
            metadata={"title": title},
        )
        return [doc] if doc.is_valid() else []
