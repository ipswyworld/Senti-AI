# knowledge/ingestion/emails.py
#
# Real .eml (RFC 822) parsing via Python's stdlib email module - no
# external dependency needed for the parsing itself. Handles multipart
# messages (text/plain preferred over text/html when both are present,
# since HTML markup adds noise a knowledge substrate doesn't need) and
# strips common quoted-reply chains so a long email thread doesn't
# duplicate the same quoted content across every message in it.

import logging
import re
from email import message_from_bytes, policy
from email.message import EmailMessage
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.emails")

# Matches common quoted-reply markers ("On ... wrote:", "-----Original
# Message-----", leading "> " quote lines) - real patterns, not a
# guessed regex, covering the two dominant quoting conventions (Gmail-
# style attribution line, Outlook-style separator).
_QUOTE_MARKERS = re.compile(
    r"(^On .+ wrote:$)|(^-{2,}\s*Original Message\s*-{2,}$)|(^>.*$)",
    re.MULTILINE,
)


def _strip_quoted_reply(text: str) -> str:
    lines = text.split("\n")
    output = []
    for line in lines:
        if _QUOTE_MARKERS.match(line.strip()):
            # once a quote marker is hit, everything after it in a
            # typical reply is quoted content - stop rather than
            # filtering line-by-line, since a quote block often
            # continues without every line re-matching the marker.
            break
        output.append(line)
    return "\n".join(output).strip()


class EmailIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "emails"

    async def ingest(self, raw: bytes, source_url: str = None, **kwargs) -> list[IngestedDocument]:
        try:
            msg: EmailMessage = message_from_bytes(raw, policy=policy.default)
        except Exception as e:
            raise IngestionError(f"email parse failed: {e}") from e

        body = self._extract_body(msg)
        if not body:
            return []

        clean_body = _strip_quoted_reply(body)
        subject = msg.get("subject", "").strip()
        sender = msg.get("from", "").strip()
        date_header = msg.get("date", "").strip()

        full_text = f"Subject: {subject}\nFrom: {sender}\nDate: {date_header}\n\n{clean_body}"

        doc = IngestedDocument(
            text=full_text, source="emails", source_url=source_url,
            metadata={"subject": subject, "from": sender, "date": date_header},
        )
        return [doc] if doc.is_valid() else []

    def _extract_body(self, msg: EmailMessage) -> str:
        if msg.is_multipart():
            plain_part = None
            html_part = None
            for part in msg.walk():
                content_type = part.get_content_type()
                if content_type == "text/plain" and plain_part is None:
                    plain_part = part
                elif content_type == "text/html" and html_part is None:
                    html_part = part
            if plain_part is not None:
                return plain_part.get_content()
            if html_part is not None:
                # Fall back to a crude tag strip rather than pulling in
                # bs4 for this one path - websites.py already owns real
                # HTML parsing; this is a last-resort fallback only used
                # when a message genuinely has no text/plain alternative.
                return re.sub(r"<[^>]+>", " ", html_part.get_content())
            return ""
        else:
            try:
                return msg.get_content()
            except Exception:
                return ""
