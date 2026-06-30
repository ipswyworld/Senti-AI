# senti_ml/business/ocr_engine.py
# Document OCR -> Auto-bookkeeping pipeline

import os, uuid, logging, re, base64
from datetime import datetime, timezone, date
from typing import Optional
import asyncpg

logger = logging.getLogger("business.ocr")

# Optional imports - graceful degradation if not installed
try:
    import pytesseract
    from PIL import Image
    import io
    HAS_TESSERACT = True
except ImportError:
    HAS_TESSERACT = False
    logger.warning("pytesseract not installed - OCR will use extraction heuristics only")

try:
    import anthropic
    HAS_CLAUDE = True
except ImportError:
    HAS_CLAUDE = False


class OCREngine:
    """
    Document OCR and auto-bookkeeping pipeline.
    Process: Upload -> OCR -> Extract structured data -> Map to GL -> Post journal entry.
    Supports: invoices, receipts, bank statements, purchase orders, bills.
    Uses Claude vision for high-accuracy extraction when available.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db       = db
        self.claude   = anthropic.Anthropic(api_key=os.getenv("ANTHROPIC_API_KEY")) if HAS_CLAUDE else None

    async def process_document(
        self,
        tenant_id:     str,
        document_type: str,
        file_content:  bytes,
        filename:      str,
        mime_type:     str = "application/pdf",
        storage_path:  str = None,
    ) -> dict:
        ocr_id = str(uuid.uuid4())

        async with self.db.acquire() as conn:
            await conn.execute(
                """INSERT INTO ocr_documents
                   (ocr_id, tenant_id, document_type, original_filename, storage_path,
                    file_size_kb, mime_type, ocr_status)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'processing')""",
                uuid.UUID(ocr_id), tenant_id, document_type, filename,
                storage_path or f"ocr/{tenant_id}/{ocr_id}/{filename}",
                len(file_content) // 1024, mime_type,
            )

        # Extract text
        raw_text, confidence = await self._extract_text(file_content, mime_type)

        # Extract structured data
        extracted = await self._extract_structured_data(
            raw_text, document_type, file_content if self.claude else None, mime_type,
        )

        async with self.db.acquire() as conn:
            await conn.execute(
                """UPDATE ocr_documents
                   SET raw_text = $1, confidence_score = $2, extracted_data = $3,
                       ocr_status = $4, updated_at = NOW()
                   WHERE ocr_id = $5""",
                raw_text, confidence,
                __import__("json").dumps(extracted),
                "completed" if extracted.get("amount") else "review_required",
                uuid.UUID(ocr_id),
            )

        # Attempt auto-booking if confidence is high enough
        booking_result = None
        if confidence >= 70 and extracted.get("amount") and extracted.get("vendor"):
            async with self.db.acquire() as conn:
                booking_result = await self._auto_book(conn, ocr_id, tenant_id, document_type, extracted)

        return {
            "ocr_id":       ocr_id,
            "status":       "completed" if extracted.get("amount") else "review_required",
            "confidence":   confidence,
            "extracted":    extracted,
            "auto_booked":  booking_result is not None,
            "journal_id":   booking_result,
        }

    async def _extract_text(self, content: bytes, mime_type: str) -> tuple[str, float]:
        """Extract raw text from document."""
        if HAS_TESSERACT and "image" in mime_type:
            try:
                img      = Image.open(io.BytesIO(content))
                raw_text = pytesseract.image_to_string(img)
                data     = pytesseract.image_to_data(img, output_type=pytesseract.Output.DICT)
                confs    = [c for c in data["conf"] if c != -1]
                confidence = sum(confs) / len(confs) if confs else 70.0
                return raw_text, min(confidence, 100.0)
            except Exception as e:
                logger.error(f"Tesseract failed: {e}")

        # Fallback: if it's a text-based PDF, try to extract ASCII
        try:
            text = content.decode("utf-8", errors="ignore")
            if len(text.strip()) > 50:
                return text, 75.0
        except Exception:
            pass

        return "", 40.0

    async def _extract_structured_data(
        self,
        raw_text:      str,
        document_type: str,
        file_content:  Optional[bytes],
        mime_type:     str,
    ) -> dict:
        """Extract structured data using Claude vision or regex heuristics."""

        # Try Claude vision first (highest accuracy)
        if self.claude and file_content and len(file_content) < 5_000_000:
            try:
                media_type = mime_type if mime_type in ("image/png","image/jpeg","image/gif","image/webp") else "image/jpeg"
                encoded    = base64.standard_b64encode(file_content).decode("utf-8")

                prompt = f"""Extract structured financial data from this {document_type}.
Return ONLY valid JSON with these fields (use null if not found):
{{
  "vendor": "company name",
  "vendor_kra_pin": "PIN if shown",
  "invoice_number": "invoice/receipt number",
  "date": "YYYY-MM-DD",
  "due_date": "YYYY-MM-DD or null",
  "currency": "KES or USD etc",
  "subtotal": number,
  "vat_amount": number,
  "total_amount": number,
  "payment_terms": "e.g. Net 30",
  "line_items": [{{"description": "...", "qty": 1, "unit_price": 0, "amount": 0}}],
  "notes": "any important notes",
  "document_type": "{document_type}"
}}"""

                resp = self.claude.messages.create(
                    model="claude-sonnet-4-6",
                    max_tokens=1000,
                    messages=[{
                        "role": "user",
                        "content": [
                            {"type":"image", "source":{"type":"base64","media_type":media_type,"data":encoded}},
                            {"type":"text", "text":prompt},
                        ],
                    }],
                )
                text = resp.content[0].text.strip()
                # Clean JSON markers
                text = re.sub(r"```json|```", "", text).strip()
                return __import__("json").loads(text)
            except Exception as e:
                logger.error(f"Claude OCR extraction failed: {e}")

        # Fallback: regex heuristics on raw text
        return self._regex_extract(raw_text, document_type)

    def _regex_extract(self, text: str, document_type: str) -> dict:
        """Regex-based extraction as fallback."""
        result: dict = {"document_type": document_type}

        # Vendor name extraction
        lines = [l.strip() for l in text.split("\n") if l.strip()]
        if lines:
            for line in lines:
                if not re.match(r"^\d", line) and not any(k in line.lower() for k in ("total", "vat", "invoice", "date")) and len(line) > 2:
                    result["vendor"] = line
                    break

        # Amount patterns (handles KES, USD, commas)
        amount_patterns = [
            r"(?:total|amount due|total amount|grand total)[:\s]+(?:KES|USD|Ksh)?[\s]*([\d,]+\.?\d*)",
            r"(?:KES|Ksh)[\s]*([\d,]+\.?\d*)",
            r"([\d,]+\.?\d*)\s*(?:KES|Ksh)",
        ]
        for pat in amount_patterns:
            m = re.search(pat, text, re.IGNORECASE)
            if m:
                try:
                    result["total_amount"] = float(m.group(1).replace(",", ""))
                    break
                except Exception:
                    pass

        # VAT
        vat_m = re.search(r"(?:vat|tax)[:\s]+(?:KES)?[\s]*([\d,]+\.?\d*)", text, re.IGNORECASE)
        if vat_m:
            try: result["vat_amount"] = float(vat_m.group(1).replace(",", ""))
            except Exception: pass

        # Invoice number
        inv_m = re.search(r"(?:invoice|inv|receipt)[#\s:]+([A-Z0-9\-/]+)", text, re.IGNORECASE)
        if inv_m:
            result["invoice_number"] = inv_m.group(1).strip()

        # Date
        date_m = re.search(r"(?:date|dated)[:\s]+(\d{1,2}[/\-]\d{1,2}[/\-]\d{2,4})", text, re.IGNORECASE)
        if date_m:
            result["date"] = date_m.group(1)

        # KRA PIN
        kra_m = re.search(r"\b([A-Z]\d{9}[A-Z])\b", text)
        if kra_m:
            result["vendor_kra_pin"] = kra_m.group(1)

        # Currency
        if "USD" in text:     result["currency"] = "USD"
        elif "EUR" in text:   result["currency"] = "EUR"
        else:                 result["currency"] = "KES"

        # Map flat fields if amount / total_amount is found
        if "total_amount" in result:
            result["amount"] = result["total_amount"]
        return result

    async def _auto_book(
        self,
        conn,
        ocr_id:       str,
        tenant_id:    str,
        document_type:str,
        extracted:    dict,
    ) -> Optional[str]:
        """Auto-post extracted document to GL using mapping rules."""
        try:
            # Find matching mapping rule
            vendor = extracted.get("vendor", "")
            rule   = await conn.fetchrow(
                """SELECT * FROM ocr_mapping_rules
                   WHERE tenant_id = $1 AND document_type = $2
                   AND (vendor_pattern IS NULL OR $3 ~* vendor_pattern)
                   AND is_active = TRUE
                   ORDER BY vendor_pattern NULLS LAST LIMIT 1""",
                tenant_id, document_type, vendor,
            )

            if not rule:
                # No mapping rule - mark for review
                await conn.execute(
                    "UPDATE ocr_documents SET booking_status = 'review_required', booking_notes = $1 WHERE ocr_id = $2",
                    "No GL mapping rule found for this document type/vendor", uuid.UUID(ocr_id),
                )
                return None

            amount    = float(extracted.get("total_amount", 0))
            vat       = float(extracted.get("vat_amount",   0))
            net       = amount - vat

            journal_id = str(uuid.uuid4())
            ref_num    = extracted.get("invoice_number", f"OCR-{ocr_id[:8]}")
            desc       = f"{vendor} - {document_type.title()} {ref_num}"

            count = await conn.fetchval(
                "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1",
                tenant_id,
            )
            entry_number = f"OCR-{(count or 0) + 1:06d}"
            date_val = date.today()
            period = date_val.strftime("%Y-%m")

            # Create journal entry
            await conn.execute(
                """INSERT INTO gl_journal_entries
                   (journal_id, tenant_id, entry_number, date, period, narration, reference, source, source_id, total_debit, total_credit, status, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'ocr_auto', $8, $9, $9, 'posted', 'system')""",
                uuid.UUID(journal_id), tenant_id, entry_number, date_val, period, desc, ref_num, ocr_id, amount,
            )

            # Debit expense account (net of VAT)
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, $4, 0, $5, 1)""",
                uuid.uuid4(), uuid.UUID(journal_id),
                rule["debit_account"], net, desc,
            )
            
            # Update debit account balances
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, $4, 0, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                       closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                       updated_at      = NOW()""",
                tenant_id, rule["debit_account"], period, net, net,
            )

            # Debit VAT input tax if applicable
            line_order = 2
            if vat > 0 and rule.get("tax_account"):
                await conn.execute(
                    """INSERT INTO gl_journal_lines
                       (line_id, journal_id, account_id, debit, credit, description, line_order)
                       VALUES ($1, $2, $3, $4, 0, $5, $6)""",
                    uuid.uuid4(), uuid.UUID(journal_id),
                    rule["tax_account"], vat, f"Input VAT - {ref_num}", line_order,
                )
                
                # Update tax account balances
                await conn.execute(
                    """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                       VALUES ($1, $2, $3, $4, 0, $5)
                       ON CONFLICT (account_id, period) DO UPDATE SET
                           total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                           closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                           updated_at      = NOW()""",
                    tenant_id, rule["tax_account"], period, vat, vat,
                )
                line_order += 1

            # Credit payable / bank account
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, 0, $4, $5, $6)""",
                uuid.uuid4(), uuid.UUID(journal_id),
                rule["credit_account"], amount, desc, line_order,
            )
            
            # Update credit account balances
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, 0, $4, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance - EXCLUDED.total_credit,
                       updated_at      = NOW()""",
                   tenant_id, rule["credit_account"], period, amount, -amount,
            )

            # Update OCR document
            await conn.execute(
                """UPDATE ocr_documents
                   SET booking_status = 'booked', gl_journal_id = $1, updated_at = NOW()
                   WHERE ocr_id = $2""",
                uuid.UUID(journal_id), uuid.UUID(ocr_id),
            )

            return journal_id

        except Exception as e:
            logger.error(f"OCR auto-booking failed: {e}")
            await conn.execute(
                "UPDATE ocr_documents SET booking_status = 'review_required', booking_notes = $1 WHERE ocr_id = $2",
                str(e), uuid.UUID(ocr_id),
            )
            return None
